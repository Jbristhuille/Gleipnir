//! Window and main loop. This is the only module that knows about winit.

use std::{error::Error, sync::Arc};

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

use crate::{game::Game, renderer::Renderer, scene::Scene};

/// What a game chooses about its window.
pub struct WindowConfig {
    pub title: String,
    /// Initial width, in logical pixels (scaled by the system on high-density screens).
    pub width: u32,
    /// Initial height, in logical pixels.
    pub height: u32,
}

/// Opens the window and runs the main loop until the window is closed.
pub fn run(config: WindowConfig, game: impl Game) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = App {
        config,
        game,
        scene: Scene::default(),
        view: None,
        error: None,
    };
    event_loop.run_app(&mut app)?;

    match app.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

struct App<G> {
    config: WindowConfig,
    game: G,
    /// Kept from one image to the next to reuse its memory.
    scene: Scene,
    /// Created once the loop is running, as winit requires.
    view: Option<View>,
    /// winit callbacks cannot return errors, so `run` reports this one after the loop ends.
    error: Option<Box<dyn Error>>,
}

/// The window and what draws into it. The window closes once both have been dropped.
struct View {
    window: Arc<Window>,
    renderer: Renderer,
}

impl View {
    fn open(event_loop: &ActiveEventLoop, config: &WindowConfig) -> Result<Self, Box<dyn Error>> {
        let attributes = Window::default_attributes()
            .with_title(&config.title)
            .with_inner_size(LogicalSize::new(config.width, config.height));
        let window = Arc::new(event_loop.create_window(attributes)?);
        let size = window.inner_size();
        let renderer = Renderer::new(window.clone(), size.width, size.height)?;
        Ok(Self { window, renderer })
    }
}

impl<G: Game> App<G> {
    fn stop_with(&mut self, event_loop: &ActiveEventLoop, error: Box<dyn Error>) {
        self.error = Some(error);
        event_loop.exit();
    }
}

impl<G: Game> ApplicationHandler for App<G> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }

        match View::open(event_loop, &self.config) {
            Ok(view) => self.view = Some(view),
            Err(error) => self.stop_with(event_loop, error),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.view else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                view.renderer.resize(size.width, size.height);
                view.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                self.scene.clear();
                self.game.draw(&mut self.scene);
                if let Err(error) = view.renderer.draw(&self.scene) {
                    self.stop_with(event_loop, error);
                }
            }
            _ => {}
        }
    }
}
