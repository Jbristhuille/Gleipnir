//! What the engine expects from a game.

use crate::scene::Scene;

pub trait Game {
    /// Prepares the game. Called once, when the window is open.
    fn new() -> Self;

    /// Moves the game forward by one step, which always lasts `UPDATE_SECONDS`.
    fn update(&mut self);

    /// Describes what to show, in a scene that starts empty. Called after each update: the engine
    /// smooths the movement between them.
    fn draw(&self, scene: &mut Scene);
}
