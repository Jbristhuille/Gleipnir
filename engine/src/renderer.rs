//! Drawing on the graphics card. This is the only module that knows about wgpu.

use std::error::Error;

use pollster::block_on;
use wgpu::{
    Adapter, Color, CommandEncoderDescriptor, CurrentSurfaceTexture, Device, DeviceDescriptor,
    DisplayAndWindowHandle, Instance, InstanceDescriptor, LoadOp, Operations, PresentMode, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, RequestAdapterOptions, StoreOp, Surface,
    SurfaceConfiguration, SurfaceTarget, SurfaceTexture, TextureViewDescriptor,
};

/// Very dark blue-gray, in linear color space. Fixed here until the visual style (T-025).
const BACKGROUND: Color = Color {
    r: 0.008,
    g: 0.010,
    b: 0.016,
    a: 1.0,
};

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
        self.configure_surface();
    }

    /// Draws one image and sends it to the screen.
    pub fn draw(&self) -> Result<(), Box<dyn Error>> {
        if self.is_minimized() {
            return Ok(());
        }

        if let Some(frame) = self.next_frame()? {
            self.clear(&frame);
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

    /// Fills the image with the background color.
    fn clear(&self, frame: &SurfaceTexture) {
        let view = frame.texture.create_view(&TextureViewDescriptor::default());
        let background = RenderPassColorAttachment {
            view: &view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(BACKGROUND),
                store: StoreOp::Store,
            },
        };
        let pass = RenderPassDescriptor {
            color_attachments: &[Some(background)],
            ..Default::default()
        };

        let descriptor = CommandEncoderDescriptor::default();
        let mut encoder = self.device.create_command_encoder(&descriptor);
        // Starting the pass is enough to clear the image, and dropping it ends it.
        drop(encoder.begin_render_pass(&pass));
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
