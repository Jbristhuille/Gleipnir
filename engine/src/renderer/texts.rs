//! Drawing of the texts of a scene, above its objects.

use std::{error::Error, mem::size_of};

use bytemuck::{Pod, Zeroable, bytes_of, cast_slice};
use glam::{UVec2, Vec2, Vec3};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindingResource, BlendState, Buffer,
    BufferDescriptor, BufferUsages, ColorTargetState, ColorWrites, CompareFunction,
    DepthStencilState, Device, Extent3d, FragmentState, MultisampleState, PrimitiveState,
    PrimitiveTopology, Queue, RenderPass, RenderPipeline, RenderPipelineDescriptor,
    TexelCopyBufferLayout, Texture, TextureDescriptor, TextureDimension, TextureFormat,
    TextureUsages, TextureViewDescriptor, VertexBufferLayout, VertexState, VertexStepMode,
    include_wgsl, vertex_attr_array,
};

use super::{DEPTH_FORMAT, glyph_atlas::GlyphAtlas};
use crate::{scene::Text, text::Font};

/// Room for this many letters is reserved at first. It grows when a scene has more.
const INITIAL_CAPACITY: usize = 256;
/// Width and height of the atlas at first, in pixels. It grows when an image needs more.
const INITIAL_ATLAS_SIDE: u32 = 512;

/// A letter to draw, laid out as the shader expects it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    position: Vec2,
    size: Vec2,
    atlas_position: Vec2,
    /// Linear red, green and blue.
    color: Vec3,
}

/// What the graphics card needs to draw the texts.
pub struct Texts {
    font: Font,
    pipeline: RenderPipeline,
    /// Holds the size of the window, updated before each image.
    window_size: Buffer,
    /// The images of the letters, and their copy on the graphics card.
    atlas: GlyphAtlas,
    atlas_texture: Texture,
    /// Gives the shader access to the window size and to the atlas.
    bindings: BindGroup,
    /// The letters of the current image, and their copy on the graphics card.
    letters: Vec<Instance>,
    letter_buffer: Buffer,
}

impl Texts {
    pub fn new(device: &Device, color_format: TextureFormat) -> Result<Self, Box<dyn Error>> {
        let pipeline = create_pipeline(device, color_format);
        let window_size = device.create_buffer(&BufferDescriptor {
            label: Some("window size"),
            size: size_of::<Vec2>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let atlas_texture = create_atlas_texture(device, INITIAL_ATLAS_SIDE);

        Ok(Self {
            font: Font::load()?,
            bindings: create_bindings(device, &pipeline, &window_size, &atlas_texture),
            pipeline,
            window_size,
            atlas: GlyphAtlas::new(INITIAL_ATLAS_SIDE),
            atlas_texture,
            letters: Vec::with_capacity(INITIAL_CAPACITY),
            letter_buffer: create_letter_buffer(device, INITIAL_CAPACITY),
        })
    }

    /// Sends the texts of the next image. The window size is in pixels.
    pub fn prepare(&mut self, device: &Device, queue: &Queue, window_size: UVec2, texts: &[Text]) {
        let max_side = device.limits().max_texture_dimension_2d;
        if self.update_letters(window_size, texts, max_side) {
            self.send_atlas(device, queue);
        }

        queue.write_buffer(&self.window_size, 0, bytes_of(&window_size.as_vec2()));
        let data: &[u8] = cast_slice(&self.letters);
        if data.len() as u64 > self.letter_buffer.size() {
            self.letter_buffer =
                create_letter_buffer(device, self.letters.len().next_power_of_two());
        }
        queue.write_buffer(&self.letter_buffer, 0, data);
    }

    pub fn draw(&self, pass: &mut RenderPass) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_vertex_buffer(0, self.letter_buffer.slice(..));
        pass.draw(0..4, 0..self.letters.len() as u32);
    }

    /// Places all the letters, adding the missing ones to the atlas. Returns whether it changed.
    fn update_letters(&mut self, window_size: UVec2, texts: &[Text], max_side: u32) -> bool {
        let mut atlas_changed = false;
        loop {
            let was_empty = self.atlas.is_empty();
            let side = self.atlas.side();
            let is_complete = self.try_update_letters(window_size, texts, &mut atlas_changed);

            // When the atlas is full, first forget the letters that are no longer used, such as
            // those of a previous window size. Only grow if that is not enough.
            let new_side = if is_complete {
                return atlas_changed;
            } else if !was_empty {
                side
            } else if side * 2 <= max_side {
                side * 2
            } else {
                // The card cannot hold more: the last letters are not shown.
                return atlas_changed;
            };
            self.atlas = GlyphAtlas::new(new_side);
        }
    }

    /// Stops and returns false if the atlas is full.
    fn try_update_letters(
        &mut self,
        window_size: UVec2,
        texts: &[Text],
        atlas_changed: &mut bool,
    ) -> bool {
        self.letters.clear();
        for text in texts {
            let color = text.color.to_linear();
            for placed in self.font.place(text, window_size) {
                let region = self.atlas.get(placed.glyph).or_else(|| {
                    *atlas_changed = true;
                    let (size, coverage) = self.font.rasterize(placed.glyph);
                    self.atlas.insert(placed.glyph, size, &coverage)
                });
                let Some(region) = region else {
                    return false;
                };
                self.letters.push(Instance {
                    position: placed.position.as_vec2(),
                    size: region.size.as_vec2(),
                    atlas_position: region.position.as_vec2(),
                    color,
                });
            }
        }
        true
    }

    /// Copies the atlas to the graphics card, in a new texture if its size changed.
    fn send_atlas(&mut self, device: &Device, queue: &Queue) {
        let side = self.atlas.side();
        if self.atlas_texture.width() != side {
            self.atlas_texture = create_atlas_texture(device, side);
            self.bindings = create_bindings(
                device,
                &self.pipeline,
                &self.window_size,
                &self.atlas_texture,
            );
        }
        let layout = TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(side),
            rows_per_image: None,
        };
        queue.write_texture(
            self.atlas_texture.as_image_copy(),
            self.atlas.pixels(),
            layout,
            self.atlas_texture.size(),
        );
    }
}

fn create_letter_buffer(device: &Device, capacity: usize) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("letter instances"),
        size: (capacity * size_of::<Instance>()) as u64,
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn create_atlas_texture(device: &Device, side: u32) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some("glyph atlas"),
        size: Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        // A single component, read by the shader as a value from 0 to 1.
        format: TextureFormat::R8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn create_bindings(
    device: &Device,
    pipeline: &RenderPipeline,
    window_size: &Buffer,
    atlas: &Texture,
) -> BindGroup {
    let atlas = atlas.create_view(&TextureViewDescriptor::default());
    device.create_bind_group(&BindGroupDescriptor {
        label: Some("text bindings"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: window_size.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: BindingResource::TextureView(&atlas),
            },
        ],
    })
}

/// Describes how letters become pixels: shader, data layout, transparency and depth.
fn create_pipeline(device: &Device, color_format: TextureFormat) -> RenderPipeline {
    let shader = device.create_shader_module(include_wgsl!("texts.wgsl"));

    let letter_layout = VertexBufferLayout {
        array_stride: size_of::<Instance>() as u64,
        step_mode: VertexStepMode::Instance,
        attributes: &vertex_attr_array![
            0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x3
        ],
    };
    let vertex = VertexState {
        module: &shader,
        entry_point: Some("vertex_main"),
        compilation_options: Default::default(),
        buffers: &[Some(letter_layout)],
    };
    // Partly covered pixels let the background through, which smooths the edges.
    let target = ColorTargetState {
        format: color_format,
        blend: Some(BlendState::ALPHA_BLENDING),
        write_mask: ColorWrites::ALL,
    };
    let fragment = FragmentState {
        module: &shader,
        entry_point: Some("fragment_main"),
        compilation_options: Default::default(),
        targets: &[Some(target)],
    };

    let primitive = PrimitiveState {
        topology: PrimitiveTopology::TriangleStrip,
        ..Default::default()
    };
    // Texts ignore depth: they are always above what is already drawn.
    let depth_stencil = DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(false),
        depth_compare: Some(CompareFunction::Always),
        stencil: Default::default(),
        bias: Default::default(),
    };

    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("texts"),
        layout: None,
        vertex,
        primitive,
        depth_stencil: Some(depth_stencil),
        multisample: MultisampleState::default(),
        fragment: Some(fragment),
        multiview_mask: None,
        cache: None,
    })
}
