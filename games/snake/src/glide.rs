//! Makes the snake glide from cell to cell, while the rules move it one whole cell at a time.

use std::collections::VecDeque;

use engine::UPDATE_SECONDS;
use glam::{Vec2, vec2};

use crate::{
    rules::{Cell, Round, Status},
    steering::Steering,
};

/// Spreads each step of a round over the time needed to cross a cell. The snake is shown leaving
/// its previous cells, and reaches the current ones just before the next step.
pub struct Glide {
    /// How far the snake is between its previous and its current cells, from 0 to 1.
    progress: f32,
    /// The snake and the food before the last step.
    previous_snake: VecDeque<Cell>,
    previous_food: Option<Cell>,
}

impl Glide {
    /// Starts with the snake in place, ready for its first step.
    pub fn new(round: &Round) -> Self {
        Self {
            progress: 1.0,
            previous_snake: round.snake().clone(),
            previous_food: round.food(),
        }
    }

    /// Moves forward by one update. Each time the snake reaches its cells, the round takes a step
    /// in the direction chosen by the player.
    pub fn update(&mut self, round: &mut Round, steering: &mut Steering) {
        self.progress += round.speed() * UPDATE_SECONDS;
        if self.progress < 1.0 {
            return;
        }

        if round.status() == Status::Playing {
            self.previous_snake.clone_from(round.snake());
            self.previous_food = round.food();
            round.step(steering.advance());
            if round.status() != Status::Lost {
                self.progress -= 1.0;
                return;
            }
        }
        // The round is over: the snake stays where it arrived.
        self.progress = 1.0;
    }

    /// Returns where to show each part of the snake, from head to tail, as columns and rows.
    pub fn snake(&self, round: &Round) -> impl Iterator<Item = Vec2> {
        // Each part goes where the one before it was. When the snake grows, it has one more part
        // than before: it stays still, under the tail that is leaving.
        let last = self.previous_snake.len() - 1;
        let previous = move |part: usize| self.previous_snake[part.min(last)];

        let parts = round.snake().iter().enumerate();
        parts.map(move |(part, cell)| center(previous(part)).lerp(center(*cell), self.progress))
    }

    /// Returns where to show the food. Once eaten, it remains until the head covers it.
    pub fn food(&self, round: &Round) -> Option<Cell> {
        if self.progress < 1.0 {
            self.previous_food
        } else {
            round.food()
        }
    }
}

fn center(cell: Cell) -> Vec2 {
    vec2(cell.column as f32, cell.row as f32)
}

#[cfg(test)]
mod tests {
    use fastrand::Rng;

    use super::*;
    use crate::rules::{BOARD_SIZE, Direction, full_circuit};

    struct Play {
        round: Round,
        steering: Steering,
        glide: Glide,
    }

    impl Play {
        fn new(round: Round) -> Self {
            Self {
                steering: Steering::new(Direction::Right),
                glide: Glide::new(&round),
                round,
            }
        }

        fn update(&mut self) {
            self.glide.update(&mut self.round, &mut self.steering);
        }

        fn snake(&self) -> Vec<Vec2> {
            self.glide.snake(&self.round).collect()
        }
    }

    fn start() -> Play {
        Play::new(Round::new(Rng::with_seed(0)))
    }

    /// Distance along columns and rows, which stays right when a move goes around a corner.
    fn distance(from: Vec2, to: Vec2) -> f32 {
        (to - from).abs().element_sum()
    }

    #[test]
    fn snake_starts_in_place() {
        assert_eq!(
            start().snake(),
            [vec2(8.0, 8.0), vec2(7.0, 8.0), vec2(6.0, 8.0)]
        );
    }

    #[test]
    fn snake_crosses_as_many_cells_per_second_as_its_speed() {
        let mut play = start();
        for _ in 0..60 {
            play.update();
        }
        assert_eq!(play.round.speed(), 6.0);
        assert!(distance(play.snake()[0], vec2(14.0, 8.0)) < 1e-3);
    }

    /// Covers corners, growth and every speed: the snake follows a circuit and eats 40 times.
    #[test]
    fn every_part_moves_smoothly() {
        let mut play = start();
        while play.round.score() < 40 {
            let before = play.snake();
            let expected = play.round.speed() * UPDATE_SECONDS;
            play.steering.turn(full_circuit(play.round.snake()[0]));
            play.update();
            let after = play.snake();

            assert_ne!(play.round.status(), Status::Lost);
            assert!((distance(before[0], after[0]) - expected).abs() < 1e-3);
            for (from, to) in before.iter().zip(&after) {
                assert!(distance(*from, *to) < expected + 1e-3, "{from} to {to}");
            }
            // A new part appears exactly where the tail was.
            if after.len() > before.len() {
                let tail = before[before.len() - 1];
                assert!(distance(after[after.len() - 1], tail) < expected + 1e-3);
            }
        }
        assert_eq!(play.round.speed(), 12.0);
    }

    #[test]
    fn eaten_food_remains_until_the_head_covers_it() {
        let mut play = start();
        let mut meals = 0;
        while meals < 10 {
            let shown = play.glide.food(&play.round);
            play.steering.turn(full_circuit(play.round.snake()[0]));
            play.update();

            if play.glide.food(&play.round) != shown {
                let food = center(shown.expect("there should be food"));
                assert!(distance(play.snake()[0], food) < 0.25);
                meals += 1;
            }
        }
    }

    #[test]
    fn snake_stops_against_the_wall_when_the_round_is_lost() {
        let mut play = start();
        for _ in 0..300 {
            play.update();
        }
        assert_eq!(play.round.status(), Status::Lost);
        let last = BOARD_SIZE as f32 - 1.0;
        assert_eq!(play.snake()[0], vec2(last, 8.0));
        assert_eq!(play.snake()[1], vec2(last - 1.0, 8.0));
    }

    #[test]
    fn snake_finishes_its_last_move_when_the_round_is_won() {
        // The snake fills the circuit except for one cell, just ahead of its head.
        let missing = Cell { column: 0, row: 0 };
        let mut cells = VecDeque::new();
        let mut cell = missing;
        for _ in 1..BOARD_SIZE * BOARD_SIZE {
            cell = cell
                .neighbor(full_circuit(cell))
                .expect("the circuit should stay on the board");
            cells.push_front(cell);
        }
        let mut play = Play::new(Round::with_snake(cells, Rng::with_seed(0)));
        play.steering = Steering::new(full_circuit(play.round.snake()[0]));
        for _ in 0..60 {
            play.update();
        }
        assert_eq!(play.round.status(), Status::Won);
        assert_eq!(play.snake()[0], center(missing));
        assert_eq!(play.glide.food(&play.round), None);
    }
}
