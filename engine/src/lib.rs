//! The Gleipnir game engine.

mod camera;
// Used by the main loop in the next step.
#[allow(dead_code)]
mod clock;
mod cube;
mod game;
mod renderer;
mod scene;
mod window;

pub use camera::Camera;
pub use game::Game;
pub use scene::{Color, Object, Scene, Shape};
pub use window::{WindowConfig, run};
