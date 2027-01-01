mod drawing;
mod glide;
mod rules;
mod steering;

use std::error::Error;

use engine::{Context, Game, KeyCode, ObjectId, Scene, WindowConfig};
use fastrand::Rng;

use crate::{
    glide::Glide,
    rules::{Direction, Round},
    steering::Steering,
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
    round: Round,
    steering: Steering,
    glide: Glide,
    /// Identifies each part of the snake, from head to tail, so that the engine smooths it.
    part_ids: Vec<ObjectId>,
}

impl Game for Snake {
    fn new() -> Self {
        let round = Round::new(Rng::new());
        Self {
            steering: Steering::new(Direction::Right),
            glide: Glide::new(&round),
            part_ids: round.snake().iter().map(|_| ObjectId::unique()).collect(),
            round,
        }
    }

    fn update(&mut self, context: &Context) {
        for key in context.pressed_keys() {
            if *key == KeyCode::Escape {
                context.quit();
            }
            if let Some(direction) = direction_of(*key) {
                self.glide
                    .turn(direction, &mut self.round, &mut self.steering);
            }
        }

        self.glide.update(&mut self.round, &mut self.steering);
        // The snake changes length from its tail: the other parts keep their identifier.
        self.part_ids
            .resize_with(self.round.snake().len(), ObjectId::unique);
    }

    fn draw(&self, scene: &mut Scene) {
        scene.camera = drawing::camera();
        scene.background = drawing::BACKGROUND_COLOR;
        drawing::add_board(scene);
        drawing::add_border(scene);
        if let Some(food) = self.glide.food(&self.round) {
            drawing::add_food(scene, food);
        }
        let places = self.glide.snake(&self.round);
        drawing::add_snake(scene, self.part_ids.iter().copied().zip(places));
        drawing::add_score(scene, self.glide.score(&self.round));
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
