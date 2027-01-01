//! What the engine expects from a game.

use crate::scene::Scene;

pub trait Game {
    /// Describes what to show, in a scene that starts empty.
    fn draw(&self, scene: &mut Scene);
}
