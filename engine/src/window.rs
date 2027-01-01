//! Window and main loop. This is the only module that knows about winit.

use std::{error::Error, sync::Arc, time::Instant};

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

use crate::{
    clock::Clock, game::Game, interpolation::SceneHistory, renderer::Renderer, scene::Scene,
};

/// What a game chooses about its window.
pub struct WindowConfig {
    pub title: String,
    /// Initial width, in logical pixels (scaled by the system on high-density screens).
    pub width: u32,
    /// Initial height, in logical pixels.
    pub height: u32,
}

/// Opens the window and runs the game until the window is closed.
pub fn run<G: Game>(config: WindowConfig) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = App::<G> {
        config,
        session: None,
        error: None,
    };
    event_loop.run_app(&mut app)?;

    match app.error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// Receives events from winit.
struct App<G> {
    config: WindowConfig,
    /// Created once the loop is running, as winit requires.
    session: Option<Session<G>>,
    /// winit callbacks cannot return errors, so `run` reports this one after the loop ends.
    error: Option<Box<dyn Error>>,
}

/// A game running in its window.
struct Session<G> {
    window: Arc<Window>,
    renderer: Renderer,
    game: G,
    history: SceneHistory,
    clock: Clock,
    last_image: Instant,
}

impl<G: Game> Session<G> {
    fn start(event_loop: &ActiveEventLoop, config: &WindowConfig) -> Result<Self, Box<dyn Error>> {
        let attributes = Window::default_attributes()
            .with_title(&config.title)
            .with_inner_size(LogicalSize::new(config.width, config.height));
        let window = Arc::new(event_loop.create_window(attributes)?);
        let size = window.inner_size();
        let renderer = Renderer::new(window.clone(), size.width, size.height)?;

        let game = G::new();
        let mut first_scene = Scene::default();
        game.draw(&mut first_scene);

        Ok(Self {
            window,
            renderer,
            game,
            history: SceneHistory::new(first_scene),
            clock: Clock::default(),
            last_image: Instant::now(),
        })
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.renderer.resize(width, height);
        // Resumes the loop when the window is restored.
        self.window.request_redraw();
    }

    /// Updates the game, shows it, then asks for the next image. This is the main loop.
    fn next_image(&mut self) -> Result<(), Box<dyn Error>> {
        // Without an image to show, nothing would slow the loop down: pause it instead.
        if self.renderer.is_minimized() {
            return Ok(());
        }

        let now = Instant::now();
        let elapsed = now - self.last_image;
        self.last_image = now;
        for _ in 0..self.clock.advance(elapsed) {
            self.game.update();
            self.history.record(|scene| self.game.draw(scene));
        }

        let scene = self.history.at(self.clock.interpolation());
        // Waits for the screen when it is not ready, which sets the pace of the loop.
        self.renderer.draw(scene)?;

        self.window.request_redraw();
        Ok(())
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
        if self.session.is_some() {
            return;
        }

        match Session::start(event_loop, &self.config) {
            Ok(session) => self.session = Some(session),
            Err(error) => self.stop_with(event_loop, error),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(session) = &mut self.session else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => session.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                if let Err(error) = session.next_image() {
                    self.stop_with(event_loop, error);
                }
            }
            _ => {}
        }
    }
}
