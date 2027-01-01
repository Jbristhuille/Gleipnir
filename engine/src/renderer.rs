//! Drawing on the graphics card. Only this module and its submodules know about wgpu.

mod glyph_atlas;
mod gpu_timer;
mod objects;
mod texts;

use std::{
    error::Error,
    time::{Duration, Instant},
};

use glam::uvec2;
use pollster::block_on;
use wgpu::{
    Adapter, Color, CommandEncoderDescriptor, CurrentSurfaceTexture, Device, DeviceDescriptor,
    DisplayAndWindowHandle, Extent3d, Features, Instance, InstanceDescriptor, LoadOp, Operations,
    PresentMode, Queue, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RequestAdapterOptions, StoreOp, Surface, SurfaceConfiguration,
    SurfaceTarget, SurfaceTexture, TextureDescriptor, TextureDimension, TextureFormat,
    TextureUsages, TextureView, TextureViewDescriptor,
};

use self::{gpu_timer::GpuTimer, objects::Objects, texts::Texts};
use crate::scene::Scene;

const DEPTH_FORMAT: TextureFormat = TextureFormat::Depth32Float;

/// Draws into a window, which it keeps alive for as long as it exists.
pub struct Renderer {
    /// The part of the window the graphics card draws into.
    surface: Surface<'static>,
    /// A width or height of zero means the window is minimized: there is nothing to draw.
    config: SurfaceConfiguration,
    /// Creates resources on the graphics card.
    device: Device,
    /// Sends work to the graphics card.
    queue: Queue,
    /// For each pixel, the depth of the closest point drawn so far.
    depth: TextureView,
    objects: Objects,
    texts: Texts,
    /// Only present when the graphics card is measured.
    gpu_timer: Option<GpuTimer>,
}

impl Renderer {
    /// Connects to the graphics card. Sizes are in physical pixels. The time spent by the card on
    /// each image is measured on request, if the card is able to.
    pub fn new(
        window: impl DisplayAndWindowHandle + 'static,
        width: u32,
        height: u32,
        measure: bool,
    ) -> Result<Self, Box<dyn Error>> {
        let (surface, adapter) = find_graphics_card(window)?;
        let config = choose_config(&surface, &adapter, width, height)?;
        let measure = measure && adapter.features().contains(Features::TIMESTAMP_QUERY);
        let mut descriptor = DeviceDescriptor::default();
        if measure {
            descriptor.required_features |= Features::TIMESTAMP_QUERY;
        }
        let (device, queue) = block_on(adapter.request_device(&descriptor))
            .map_err(|error| format!("the graphics card could not be initialized ({error})"))?;

        let renderer = Self {
            depth: create_depth(&device, &config),
            objects: Objects::new(&device, config.format),
            texts: Texts::new(&device, config.format)?,
            gpu_timer: measure.then(|| GpuTimer::new(&device, &queue)),
            surface,
            config,
            device,
            queue,
        };
        renderer.configure_surface();
        Ok(renderer)
    }

    /// Adapts to a new window size, in physical pixels.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width;
        self.config.height = height;
        self.depth = create_depth(&self.device, &self.config);
        self.configure_surface();
    }

    /// Draws one image and sends it to the screen. Returns the time spent waiting for the screen,
    /// or nothing if the image was skipped.
    pub fn draw(&mut self, scene: &Scene) -> Result<Option<Duration>, Box<dyn Error>> {
        if self.is_minimized() {
            return Ok(None);
        }

        let start = Instant::now();
        let Some(frame) = self.next_frame()? else {
            return Ok(None);
        };
        let mut waiting = start.elapsed();

        self.draw_scene(&frame, scene);

        // Depending on the driver, the wait can also take place here.
        let start = Instant::now();
        self.queue.present(frame);
        waiting += start.elapsed();
        Ok(Some(waiting))
    }

    /// Returns the times measured by the graphics card since the last call, each with the number
    /// of its image. Images are counted from 0, without the skipped ones.
    pub fn take_gpu_times(&mut self) -> Vec<(usize, Duration)> {
        match &mut self.gpu_timer {
            Some(timer) => timer.collect(&self.device),
            None => Vec::new(),
        }
    }

    /// Returns the image to draw into, or nothing if this one should be skipped.
    fn next_frame(&self) -> Result<Option<SurfaceTexture>, Box<dyn Error>> {
        use CurrentSurfaceTexture::*;

        let mut result = self.surface.get_current_texture();
        if let Outdated = result {
            self.configure_surface();
            result = self.surface.get_current_texture();
        }

        match result {
            Success(frame) | Suboptimal(frame) => Ok(Some(frame)),
            // Temporary: a later image will work.
            Timeout | Occluded | Outdated => Ok(None),
            Lost | Validation => Err("the connection to the graphics card was lost".into()),
        }
    }

    /// Fills the image with the background color, then draws the scene.
    fn draw_scene(&mut self, frame: &SurfaceTexture, scene: &Scene) {
        let aspect_ratio = self.config.width as f32 / self.config.height as f32;
        let view_projection = scene.camera.view_projection(aspect_ratio);
        self.objects
            .prepare(&self.device, &self.queue, view_projection, scene.objects());
        let window_size = uvec2(self.config.width, self.config.height);
        self.texts
            .prepare(&self.device, &self.queue, window_size, scene.texts());

        let view = frame.texture.create_view(&TextureViewDescriptor::default());
        let background = scene.background.to_linear().as_dvec3();
        let color = RenderPassColorAttachment {
            view: &view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(Color {
                    r: background.x,
                    g: background.y,
                    b: background.z,
                    a: 1.0,
                }),
                store: StoreOp::Store,
            },
        };
        let depth = RenderPassDepthStencilAttachment {
            view: &self.depth,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(1.0),
                store: StoreOp::Discard,
            }),
            stencil_ops: None,
        };
        let measure = self.gpu_timer.as_mut().and_then(GpuTimer::start_image);
        // Both are present, or neither.
        let measure = self.gpu_timer.as_ref().zip(measure);
        let descriptor = RenderPassDescriptor {
            timestamp_writes: measure.as_ref().map(|(timer, _)| timer.timestamp_writes()),
            color_attachments: &[Some(color)],
            depth_stencil_attachment: Some(depth),
            ..Default::default()
        };

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor::default());
        let mut pass = encoder.begin_render_pass(&descriptor);
        self.objects.draw(&mut pass);
        self.texts.draw(&mut pass);
        // Dropping the pass ends it.
        drop(pass);
        if let Some((timer, measure)) = &measure {
            timer.resolve(&mut encoder, measure);
        }
        self.queue.submit([encoder.finish()]);
        if let Some((timer, measure)) = measure {
            timer.request(measure);
        }
    }

    /// Applies the configuration, except when minimized: wgpu rejects empty surfaces.
    fn configure_surface(&self) {
        if !self.is_minimized() {
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Whether the window is minimized, in which case nothing can be drawn.
    pub fn is_minimized(&self) -> bool {
        self.config.width == 0 || self.config.height == 0
    }
}

/// Creates the depth buffer, which must have the same size as the image.
fn create_depth(device: &Device, config: &SurfaceConfiguration) -> TextureView {
    let texture = device.create_texture(&TextureDescriptor {
        label: Some("depth"),
        // A minimized window has no size, but wgpu rejects empty textures.
        size: Extent3d {
            width: config.width.max(1),
            height: config.height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    texture.create_view(&TextureViewDescriptor::default())
}

/// Finds a graphics card able to draw into the window.
fn find_graphics_card(
    window: impl DisplayAndWindowHandle + 'static,
) -> Result<(Surface<'static>, Adapter), Box<dyn Error>> {
    // Reading the environment allows forcing a graphics API, with WGPU_BACKEND=vulkan for example.
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle_from_env());

    let target = SurfaceTarget::DisplayAndWindow(Box::new(window));
    let surface = instance
        .create_surface(target)
        .map_err(|error| format!("no compatible graphics card found ({error})"))?;

    let options = RequestAdapterOptions {
        compatible_surface: Some(&surface),
        ..Default::default()
    };
    let adapter = block_on(instance.request_adapter(&options))
        .map_err(|error| format!("no compatible graphics card found ({error})"))?;

    Ok((surface, adapter))
}

/// Chooses how images are stored and sent to the screen.
fn choose_config(
    surface: &Surface,
    adapter: &Adapter,
    width: u32,
    height: u32,
) -> Result<SurfaceConfiguration, Box<dyn Error>> {
    let mut config = surface
        .get_default_config(adapter, width, height)
        .ok_or("the graphics card cannot draw into this window")?;

    // Wait for the screen refresh. This mode is supported everywhere.
    config.present_mode = PresentMode::Fifo;
    // Prepare a single image ahead: more would delay the effect of the pressed keys.
    config.desired_maximum_frame_latency = 1;

    // With an sRGB format, the card converts our linear colors for the screen.
    let formats = surface.get_capabilities(adapter).formats;
    if let Some(format) = formats.into_iter().find(|format| format.has_srgb_suffix()) {
        config.format = format;
    }

    Ok(config)
}
