//! Window and main loop. This is the only module that knows about winit.

use std::{
    env,
    error::Error,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode as WinitKeyCode, PhysicalKey},
    window::{Icon, Window, WindowId},
};

use crate::{
    alert,
    clock::Clock,
    frame_rate::FrameRateMeter,
    game::Game,
    input::{Context, KeyCode},
    interpolation::SceneHistory,
    profile::Profile,
    renderer::Renderer,
    scene::Scene,
};

/// Set this environment variable to 1 to show the frame rate in the window title.
const SHOW_FPS_VARIABLE: &str = "GLEIPNIR_FPS";

/// Set this environment variable to the path of a file to record the time spent on each image.
/// Nothing is measured without it.
const PROFILE_VARIABLE: &str = "GLEIPNIR_PROFILE";

/// What a game chooses about its window.
pub struct WindowConfig {
    pub title: String,
    /// Initial width, in logical pixels (scaled by the system on high-density screens).
    pub width: u32,
    /// Initial height, in logical pixels.
    pub height: u32,
}

/// Opens the window and runs the game until the window is closed. An error is also shown to the
/// player if the game has no terminal.
pub fn run<G: Game>(config: WindowConfig) -> Result<(), Box<dyn Error>> {
    let title = config.title.clone();
    alert::show_panics(&title);
    run_until_closed::<G>(config).inspect_err(|error| alert::show_error(&title, &error.to_string()))
}

fn run_until_closed<G: Game>(config: WindowConfig) -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = App::<G> {
        config,
        session: None,
        error: None,
    };
    event_loop.run_app(&mut app)?;

    if let Some(error) = app.error {
        return Err(error);
    }
    if let Some(profile) = app.session.and_then(|session| session.profile) {
        let summary = profile
            .finish()
            .map_err(|error| format!("the measures could not be saved ({error})"))?;
        println!("{summary}");
    }
    Ok(())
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
    title: String,
    renderer: Renderer,
    game: G,
    context: Context,
    history: SceneHistory,
    clock: Clock,
    last_image: Instant,
    /// Only present when the frame rate is shown.
    frame_rate: Option<FrameRateMeter>,
    /// Only present when the time spent on each image is recorded.
    profile: Option<Profile>,
    started_at: Instant,
}

impl<G: Game> Session<G> {
    fn start(event_loop: &ActiveEventLoop, config: &WindowConfig) -> Result<Self, Box<dyn Error>> {
        let profile = create_profile()?;

        let attributes = Window::default_attributes()
            .with_title(&config.title)
            .with_inner_size(LogicalSize::new(config.width, config.height))
            .with_window_icon(program_icon());
        let window = Arc::new(event_loop.create_window(attributes)?);
        let size = window.inner_size();
        let renderer = Renderer::new(window.clone(), size.width, size.height, profile.is_some())?;

        let game = G::new();
        let mut first_scene = Scene::default();
        game.draw(&mut first_scene);

        let show_fps = env::var(SHOW_FPS_VARIABLE).is_ok_and(|value| value == "1");

        Ok(Self {
            window,
            title: config.title.clone(),
            renderer,
            game,
            context: Context::default(),
            history: SceneHistory::new(first_scene),
            clock: Clock::default(),
            last_image: Instant::now(),
            frame_rate: show_fps.then(FrameRateMeter::default),
            profile,
            started_at: Instant::now(),
        })
    }

    fn resize(&mut self, width: u32, height: u32) {
        if self.renderer.is_minimized() {
            // The game was paused: that time must be neither simulated nor measured.
            self.last_image = Instant::now();
        }
        self.renderer.resize(width, height);
        // Resumes the loop when the window is restored.
        self.window.request_redraw();
    }

    /// Keeps a pressed key for the next update. Ignores what the player did not just press.
    fn key_event(&mut self, event: &KeyEvent) {
        if event.state == ElementState::Pressed
            && !event.repeat
            && let Some(key) = to_key_code(event.physical_key)
        {
            self.context.press(key);
        }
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
        self.show_frame_rate(elapsed);

        for _ in 0..self.clock.advance(elapsed) {
            self.context.run_update(|context| self.game.update(context));
            if self.context.is_quit_requested() {
                return Ok(());
            }
            self.history.record(|scene| self.game.draw(scene));
        }

        let scene = self.history.at(self.clock.interpolation());
        // Waits for the screen when it is not ready, which sets the pace of the loop.
        let waiting = self.renderer.draw(scene)?;
        if let Some(waiting) = waiting {
            self.record_times(now, now.elapsed().saturating_sub(waiting));
        }

        self.window.request_redraw();
        Ok(())
    }

    /// Records the time spent on an image, and the answers of the graphics card for earlier ones.
    fn record_times(&mut self, image_start: Instant, cpu: Duration) {
        let Some(profile) = &mut self.profile else {
            return;
        };
        profile.add_image(image_start - self.started_at, cpu);
        for (image, gpu) in self.renderer.take_gpu_times() {
            profile.set_gpu_time(image, gpu);
        }
    }

    /// Counts an image, and updates the title from time to time.
    fn show_frame_rate(&mut self, elapsed: Duration) {
        let Some(meter) = &mut self.frame_rate else {
            return;
        };
        if let Some(result) = meter.add_image(elapsed) {
            self.window.set_title(&format!(
                "{} — {:.0} FPS (pire image : {:.1} ms)",
                self.title,
                result.images_per_second,
                result.slowest_image.as_secs_f32() * 1000.0
            ));
        }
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
                } else if session.context.is_quit_requested() {
                    event_loop.exit();
                }
            }
            WindowEvent::Focused(false) => session.context.lose_focus(),
            // When the window gains focus, winit also reports keys that were already down, as
            // synthetic events: they were not meant for the game.
            WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } => session.key_event(&event),
            _ => {}
        }
    }
}

/// Returns the icon of the program, if it has one. Windows does not use it for the window by
/// itself.
#[cfg(windows)]
fn program_icon() -> Option<Icon> {
    use winit::platform::windows::IconExtWindows;
    Icon::from_resource(1, None).ok()
}

#[cfg(not(windows))]
fn program_icon() -> Option<Icon> {
    None
}

/// Prepares to record the time spent on each image, if asked to.
fn create_profile() -> Result<Option<Profile>, Box<dyn Error>> {
    let Some(path) = env::var_os(PROFILE_VARIABLE).filter(|path| !path.is_empty()) else {
        return Ok(None);
    };
    let path = Path::new(&path);
    let profile = Profile::create(path)
        .map_err(|error| format!("{} could not be created ({error})", path.display()))?;
    Ok(Some(profile))
}

/// Translates a key from winit, if games can use it.
fn to_key_code(key: PhysicalKey) -> Option<KeyCode> {
    let PhysicalKey::Code(code) = key else {
        return None;
    };
    let key = match code {
        WinitKeyCode::ArrowUp => KeyCode::ArrowUp,
        WinitKeyCode::ArrowDown => KeyCode::ArrowDown,
        WinitKeyCode::ArrowLeft => KeyCode::ArrowLeft,
        WinitKeyCode::ArrowRight => KeyCode::ArrowRight,
        WinitKeyCode::KeyW => KeyCode::KeyW,
        WinitKeyCode::KeyA => KeyCode::KeyA,
        WinitKeyCode::KeyS => KeyCode::KeyS,
        WinitKeyCode::KeyD => KeyCode::KeyD,
        WinitKeyCode::Enter => KeyCode::Enter,
        WinitKeyCode::Space => KeyCode::Space,
        WinitKeyCode::Escape => KeyCode::Escape,
        _ => return None,
    };
    Some(key)
}
