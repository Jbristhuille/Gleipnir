//! Window and main loop. This is the only module that knows about winit.

use std::error::Error;

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    error::OsError,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

/// What a game chooses about its window.
pub struct WindowConfig {
    pub title: String,
    /// Initial width, in logical pixels (scaled by the system on high-density screens).
    pub width: u32,
    /// Initial height, in logical pixels.
    pub height: u32,
}

/// Opens the window and runs the main loop until the window is closed.
pub fn run(config: WindowConfig) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = App {
        config,
        window: None,
        creation_error: None,
    };
    event_loop.run_app(&mut app)?;

    match app.creation_error {
        Some(error) => Err(error.into()),
        None => Ok(()),
    }
}

struct App {
    config: WindowConfig,
    /// Created once the loop is running, as winit requires. Dropping it closes the window.
    window: Option<Window>,
    /// winit callbacks cannot return errors, so `run` reports this one after the loop ends.
    creation_error: Option<OsError>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(&self.config.title)
            .with_inner_size(LogicalSize::new(self.config.width, self.config.height));

        match event_loop.create_window(attributes) {
            Ok(window) => self.window = Some(window),
            Err(error) => {
                self.creation_error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
        }
    }
}
