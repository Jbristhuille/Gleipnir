//! Asks the graphics card how long it takes to draw each image.

use std::{
    mem::size_of,
    sync::mpsc::{Receiver, Sender, channel},
    time::Duration,
};

use bytemuck::pod_read_unaligned;
use wgpu::{
    Buffer, BufferDescriptor, BufferUsages, CommandEncoder, Device, MapMode, PollType, QuerySet,
    QuerySetDescriptor, QueryType, Queue, RenderPassTimestampWrites,
};

/// How many images can wait for their answer. The card is usually one or two images late.
const PENDING_IMAGES: usize = 4;

/// Start and end of the drawing, in ticks of the clock of the card.
type Timestamps = [u64; 2];
const TIMESTAMPS_SIZE: u64 = size_of::<Timestamps>() as u64;

pub struct GpuTimer {
    queries: QuerySet,
    /// The card writes the times here, then copies them to a buffer the processor can read.
    resolved: Buffer,
    /// The buffers that are not waiting for an answer.
    free_buffers: Vec<Buffer>,
    /// Receives each buffer once it can be read, with the number of its image.
    answers: Receiver<(usize, Buffer)>,
    answer_sender: Sender<(usize, Buffer)>,
    /// Number of the next image, from 0.
    next_image: usize,
    nanoseconds_per_tick: f32,
}

/// The measure of a single image.
pub struct Measure {
    image: usize,
    buffer: Buffer,
}

impl GpuTimer {
    /// The device must have the `TIMESTAMP_QUERY` feature.
    pub fn new(device: &Device, queue: &Queue) -> Self {
        let create_buffer = |label, usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some(label),
                size: TIMESTAMPS_SIZE,
                usage,
                mapped_at_creation: false,
            })
        };
        let readable = BufferUsages::MAP_READ | BufferUsages::COPY_DST;
        let (answer_sender, answers) = channel();

        Self {
            queries: device.create_query_set(&QuerySetDescriptor {
                label: Some("image times"),
                ty: QueryType::Timestamp,
                count: 2,
            }),
            resolved: create_buffer(
                "resolved image times",
                BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC,
            ),
            free_buffers: (0..PENDING_IMAGES)
                .map(|_| create_buffer("readable image times", readable))
                .collect(),
            answers,
            answer_sender,
            next_image: 0,
            nanoseconds_per_tick: queue.get_timestamp_period(),
        }
    }

    /// Counts an image, and measures it unless too many answers are pending.
    pub fn start_image(&mut self) -> Option<Measure> {
        let image = self.next_image;
        self.next_image += 1;
        let buffer = self.free_buffers.pop()?;
        Some(Measure { image, buffer })
    }

    /// To be given to the render pass of a measured image.
    pub fn timestamp_writes(&self) -> RenderPassTimestampWrites<'_> {
        RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        }
    }

    /// Makes the times readable. To be called after the render pass.
    pub fn resolve(&self, encoder: &mut CommandEncoder, measure: &Measure) {
        encoder.resolve_query_set(&self.queries, 0..2, &self.resolved, 0);
        encoder.copy_buffer_to_buffer(&self.resolved, 0, &measure.buffer, 0, TIMESTAMPS_SIZE);
    }

    /// Asks for the answer. To be called once the commands are submitted.
    pub fn request(&self, measure: Measure) {
        let Measure { image, buffer } = measure;
        let sender = self.answer_sender.clone();
        let readable = buffer.clone();
        buffer.map_async(MapMode::Read, .., move |result| {
            if result.is_ok() {
                // Fails only when the timer no longer exists: nobody needs the answer.
                let _ = sender.send((image, readable));
            }
        });
    }

    /// Returns the answers received since the last call, without waiting for the others.
    pub fn collect(&mut self, device: &Device) -> Vec<(usize, Duration)> {
        // An error means the card is lost, which drawing the next image will report.
        let _ = device.poll(PollType::Poll);

        let mut times = Vec::new();
        while let Ok((image, buffer)) = self.answers.try_recv() {
            if let Ok(bytes) = buffer.get_mapped_range(..) {
                let [start, end]: Timestamps = pod_read_unaligned(&bytes);
                let ticks = end.saturating_sub(start) as f64;
                let nanoseconds = ticks * f64::from(self.nanoseconds_per_tick);
                times.push((image, Duration::from_nanos(nanoseconds as u64)));
            }
            buffer.unmap();
            self.free_buffers.push(buffer);
        }
        times
    }
}
