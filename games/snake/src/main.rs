mod drawing;
mod glide;
mod rules;
mod session;
mod steering;

use std::error::Error;

use engine::{Context, Game, KeyCode, Scene, WindowConfig};
use fastrand::Rng;

use crate::{
    rules::Direction,
    session::{Moment, Session},
};

fn main() -> Result<(), Box<dyn Error>> {
    let config = WindowConfig {
        title: "Snake".into(),
        width: 1280,
        height: 720,
    };
    engine::run::<Snake>(config)
}

struct Snake {
    session: Session,
}

impl Game for Snake {
    fn new() -> Self {
        Self {
            session: Session::new(Rng::new()),
        }
    }

    fn update(&mut self, context: &Context) {
        for key in context.pressed_keys() {
            match key {
                KeyCode::Escape => context.quit(),
                KeyCode::Enter => self.session.play(),
                KeyCode::Space => self.session.toggle_pause(),
                _ => {
                    if let Some(direction) = direction_of(*key) {
                        self.session.turn(direction);
                    }
                }
            }
        }
        if context.has_lost_focus() {
            self.session.pause();
        }
        self.session.update();
    }

    fn draw(&self, scene: &mut Scene) {
        let Session {
            round,
            glide,
            part_ids,
            ..
        } = &self.session;

        let palette = match self.session.moment() {
            Moment::Playing => &drawing::PALETTE,
            // A message covers the board.
            Moment::Start | Moment::Paused | Moment::Lost | Moment::Won => &drawing::DARK_PALETTE,
        };

        scene.camera = drawing::camera();
        scene.background = palette.background;
        drawing::add_board(scene, palette);
        drawing::add_border(scene, palette);
        if let Some(food) = glide.food(round) {
            drawing::add_food(scene, palette, food);
        }
        drawing::add_snake(
            scene,
            palette,
            part_ids.iter().copied().zip(glide.snake(round)),
        );

        let score = glide.score(round);
        match self.session.moment() {
            Moment::Start => drawing::add_message(scene, "SNAKE"),
            Moment::Playing => drawing::add_score(scene, score),
            Moment::Paused => {
                drawing::add_message(scene, "PAUSE");
                drawing::add_message_score(scene, score);
            }
            Moment::Lost => {
                drawing::add_message(scene, "PERDU");
                drawing::add_message_score(scene, score);
            }
            Moment::Won => {
                drawing::add_message(scene, "GAGNÉ");
                drawing::add_message_score(scene, score);
            }
        }
        drawing::add_controls(scene);
    }
}

/// Returns where a key leads, if it is a direction.
fn direction_of(key: KeyCode) -> Option<Direction> {
    match key {
        KeyCode::ArrowUp | KeyCode::KeyW => Some(Direction::Up),
        KeyCode::ArrowDown | KeyCode::KeyS => Some(Direction::Down),
        KeyCode::ArrowLeft | KeyCode::KeyA => Some(Direction::Left),
        KeyCode::ArrowRight | KeyCode::KeyD => Some(Direction::Right),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_and_letters_give_the_same_directions() {
        for (arrow, letter, direction) in [
            (KeyCode::ArrowUp, KeyCode::KeyW, Direction::Up),
            (KeyCode::ArrowDown, KeyCode::KeyS, Direction::Down),
            (KeyCode::ArrowLeft, KeyCode::KeyA, Direction::Left),
            (KeyCode::ArrowRight, KeyCode::KeyD, Direction::Right),
        ] {
            assert_eq!(direction_of(arrow), Some(direction));
            assert_eq!(direction_of(letter), Some(direction));
        }
        assert_eq!(direction_of(KeyCode::Space), None);
    }

    #[test]
    fn everything_is_in_the_visible_area() {
        let mut scene = Scene::default();
        Snake::new().draw(&mut scene);

        let limit = scene.camera.visible_area / 2.0;
        for object in scene.objects() {
            let offset = object.position - scene.camera.target;
            let extent = offset.abs() + object.size / 2.0;
            assert!(extent.cmple(limit).all(), "out of view: {object:?}");
        }
    }
}
