//! Drawing on the graphics card. This is the only module that knows about wgpu.

use std::{error::Error, mem::size_of};

use bytemuck::{bytes_of, cast_slice};
use glam::{Mat4, Vec3};
use pollster::block_on;
use wgpu::{
    Adapter, BindGroup, BindGroupDescriptor, BindGroupEntry, Buffer, BufferDescriptor,
    BufferUsages, Color, CommandEncoderDescriptor, CompareFunction, CurrentSurfaceTexture,
    DepthStencilState, Device, DeviceDescriptor, DisplayAndWindowHandle, Extent3d, Face,
    FragmentState, Instance, InstanceDescriptor, LoadOp, MultisampleState, Operations, PresentMode,
    PrimitiveState, Queue, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, RequestAdapterOptions, StoreOp,
    Surface, SurfaceConfiguration, SurfaceTarget, SurfaceTexture, TextureDescriptor,
    TextureDimension, TextureFormat, TextureUsages, TextureView, TextureViewDescriptor,
    VertexBufferLayout, VertexState, VertexStepMode, include_wgsl,
    util::{BufferInitDescriptor, DeviceExt},
    vertex_attr_array,
};

use crate::{
    camera::Camera,
    cube::{self, Vertex},
};

/// Very dark blue-gray, in linear color space. Fixed here until the visual style (T-025).
const BACKGROUND: Color = Color {
    r: 0.008,
    g: 0.010,
    b: 0.016,
    a: 1.0,
};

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
    cube: Cube,
    camera: Camera,
}

/// What the graphics card needs to draw the cube.
struct Cube {
    pipeline: RenderPipeline,
    vertices: Buffer,
    vertex_count: u32,
    /// Holds the camera matrix, updated before each image.
    view_projection: Buffer,
    /// Gives the shader access to the camera matrix.
    bindings: BindGroup,
}

impl Renderer {
    /// Connects to the graphics card. Sizes are in physical pixels.
    pub fn new(
        window: impl DisplayAndWindowHandle + 'static,
        width: u32,
        height: u32,
    ) -> Result<Self, Box<dyn Error>> {
        let (surface, adapter) = find_graphics_card(window)?;
        let config = choose_config(&surface, &adapter, width, height)?;
        let (device, queue) = block_on(adapter.request_device(&DeviceDescriptor::default()))
            .map_err(|error| format!("the graphics card could not be initialized ({error})"))?;

        let renderer = Self {
            depth: create_depth(&device, &config),
            cube: Cube::new(&device, config.format),
            // Fixed here until the game describes what to show (T-015).
            camera: Camera {
                target: Vec3::ZERO,
                pitch: 60_f32.to_radians(),
                visible_height: 3.0,
            },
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

    /// Draws one image and sends it to the screen.
    pub fn draw(&self) -> Result<(), Box<dyn Error>> {
        if self.is_minimized() {
            return Ok(());
        }

        if let Some(frame) = self.next_frame()? {
            self.draw_scene(&frame);
            self.queue.present(frame);
        }
        Ok(())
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

    /// Fills the image with the background color, then draws the cube.
    fn draw_scene(&self, frame: &SurfaceTexture) {
        let aspect_ratio = self.config.width as f32 / self.config.height as f32;
        let view_projection = self.camera.view_projection(aspect_ratio);
        self.queue
            .write_buffer(&self.cube.view_projection, 0, bytes_of(&view_projection));

        let view = frame.texture.create_view(&TextureViewDescriptor::default());
        let color = RenderPassColorAttachment {
            view: &view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(BACKGROUND),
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
        let descriptor = RenderPassDescriptor {
            color_attachments: &[Some(color)],
            depth_stencil_attachment: Some(depth),
            ..Default::default()
        };

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor::default());
        let mut pass = encoder.begin_render_pass(&descriptor);
        pass.set_pipeline(&self.cube.pipeline);
        pass.set_bind_group(0, &self.cube.bindings, &[]);
        pass.set_vertex_buffer(0, self.cube.vertices.slice(..));
        pass.draw(0..self.cube.vertex_count, 0..1);
        // Dropping the pass ends it.
        drop(pass);
        self.queue.submit([encoder.finish()]);
    }

    /// Applies the configuration, except when minimized: wgpu rejects empty surfaces.
    fn configure_surface(&self) {
        if !self.is_minimized() {
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn is_minimized(&self) -> bool {
        self.config.width == 0 || self.config.height == 0
    }
}

impl Cube {
    /// Sends the cube to the graphics card, and prepares how to draw it.
    fn new(device: &Device, color_format: TextureFormat) -> Self {
        let pipeline = create_pipeline(device, color_format);

        let vertices = cube::vertices();
        let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("cube vertices"),
            contents: cast_slice(&vertices),
            usage: BufferUsages::VERTEX,
        });

        let view_projection = device.create_buffer(&BufferDescriptor {
            label: Some("view projection"),
            size: size_of::<Mat4>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bindings = device.create_bind_group(&BindGroupDescriptor {
            label: Some("cube bindings"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: view_projection.as_entire_binding(),
            }],
        });

        Self {
            pipeline,
            vertices: vertex_buffer,
            vertex_count: vertices.len() as u32,
            view_projection,
            bindings,
        }
    }
}

/// Describes how triangles become pixels: shader, data layout, hidden faces and depth.
fn create_pipeline(device: &Device, color_format: TextureFormat) -> RenderPipeline {
    let shader = device.create_shader_module(include_wgsl!("cube.wgsl"));

    let vertex_layout = VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: VertexStepMode::Vertex,
        attributes: &vertex_attr_array![0 => Float32x3, 1 => Float32x3],
    };
    let vertex = VertexState {
        module: &shader,
        entry_point: Some("vertex_main"),
        compilation_options: Default::default(),
        buffers: &[Some(vertex_layout)],
    };
    let fragment = FragmentState {
        module: &shader,
        entry_point: Some("fragment_main"),
        compilation_options: Default::default(),
        targets: &[Some(color_format.into())],
    };

    // Faces turned away from the camera are never visible on a closed shape.
    let primitive = PrimitiveState {
        cull_mode: Some(Face::Back),
        ..Default::default()
    };
    // Only keep a point if nothing closer has been drawn.
    let depth_stencil = DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: Some(true),
        depth_compare: Some(CompareFunction::Less),
        stencil: Default::default(),
        bias: Default::default(),
    };

    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("cube"),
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

    // With an sRGB format, the card converts our linear colors for the screen.
    let formats = surface.get_capabilities(adapter).formats;
    if let Some(format) = formats.into_iter().find(|format| format.has_srgb_suffix()) {
        config.format = format;
    }

    Ok(config)
}
