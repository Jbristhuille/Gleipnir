//! The Gleipnir game engine.

mod alert;
mod camera;
mod clock;
mod cube;
mod frame_rate;
mod game;
mod input;
mod interpolation;
mod profile;
mod renderer;
mod scene;
mod text;
mod window;

pub use camera::Camera;
pub use clock::UPDATE_SECONDS;
pub use game::Game;
pub use input::{Context, KeyCode};
pub use scene::{Anchor, Color, Object, ObjectId, Scene, Shape, Text};
pub use window::{WindowConfig, run};
