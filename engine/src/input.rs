//! What the game receives from the player, and can ask the engine.

use std::cell::Cell;

/// A key, recognized by its position on the keyboard whatever the language.
///
/// Names follow the W3C standard "UI Events code", which takes the US keyboard as a reference:
/// <https://www.w3.org/TR/uievents-code/>
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyCode {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    /// Z on an AZERTY keyboard.
    KeyW,
    /// Q on an AZERTY keyboard.
    KeyA,
    KeyS,
    KeyD,
    Enter,
    Space,
    Escape,
}

/// Lets a game communicate with the engine during an update.
#[derive(Default)]
pub struct Context {
    pressed_keys: Vec<KeyCode>,
    focus_lost: bool,
    /// A cell, so that a game can quit while it goes through the pressed keys.
    quit_requested: Cell<bool>,
}

impl Context {
    /// Returns the keys pressed since the previous update, in order. Holding a key down counts
    /// only once.
    pub fn pressed_keys(&self) -> &[KeyCode] {
        &self.pressed_keys
    }

    /// Whether the player left the window for another one since the previous update, even if they
    /// are already back.
    pub fn has_lost_focus(&self) -> bool {
        self.focus_lost
    }

    /// Closes the game after this update.
    pub fn quit(&self) {
        self.quit_requested.set(true);
    }

    pub(crate) fn is_quit_requested(&self) -> bool {
        self.quit_requested.get()
    }

    /// Keeps a pressed key for the next update.
    pub(crate) fn press(&mut self, key: KeyCode) {
        self.pressed_keys.push(key);
    }

    /// Keeps the loss of focus for the next update.
    pub(crate) fn lose_focus(&mut self) {
        self.focus_lost = true;
    }

    /// Runs an update, then forgets what happened before it: each event is received only once.
    pub(crate) fn run_update(&mut self, update: impl FnOnce(&Context)) {
        update(self);
        self.pressed_keys.clear();
        self.focus_lost = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs an update and returns the keys it received.
    fn keys_received(context: &mut Context) -> Vec<KeyCode> {
        let mut keys = Vec::new();
        context.run_update(|context| keys.extend(context.pressed_keys()));
        keys
    }

    #[test]
    fn keys_are_received_in_order() {
        let mut context = Context::default();
        context.press(KeyCode::ArrowUp);
        context.press(KeyCode::KeyA);
        context.press(KeyCode::ArrowUp);

        let expected = [KeyCode::ArrowUp, KeyCode::KeyA, KeyCode::ArrowUp];
        assert_eq!(keys_received(&mut context), expected);
    }

    #[test]
    fn only_the_first_of_several_updates_receives_a_key() {
        let mut context = Context::default();
        context.press(KeyCode::Space);

        assert_eq!(keys_received(&mut context), [KeyCode::Space]);
        assert_eq!(keys_received(&mut context), []);
        assert_eq!(keys_received(&mut context), []);
    }

    #[test]
    fn keys_wait_for_the_next_update() {
        let mut context = Context::default();
        // Two images without any update in between.
        context.press(KeyCode::KeyW);
        context.press(KeyCode::KeyD);
        assert_eq!(keys_received(&mut context), [KeyCode::KeyW, KeyCode::KeyD]);
    }

    #[test]
    fn loss_of_focus_is_received_once_by_the_next_update() {
        let mut context = Context::default();
        let mut received = Vec::new();
        context.run_update(|context| received.push(context.has_lost_focus()));
        context.lose_focus();
        for _ in 0..2 {
            context.run_update(|context| received.push(context.has_lost_focus()));
        }
        assert_eq!(received, [false, true, false]);
    }

    #[test]
    fn game_can_quit_while_reading_keys() {
        let mut context = Context::default();
        context.press(KeyCode::Escape);
        assert!(!context.is_quit_requested());

        context.run_update(|context| {
            for key in context.pressed_keys() {
                if *key == KeyCode::Escape {
                    context.quit();
                }
            }
        });
        assert!(context.is_quit_requested());
    }
}
