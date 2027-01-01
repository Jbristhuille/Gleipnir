//! Makes the snake glide from cell to cell, while the rules move it one whole cell at a time.

use engine::UPDATE_SECONDS;
use glam::{Vec2, vec2};

use crate::{
    rules::{Cell, Direction, Round, Status},
    steering::Steering,
};

/// A turn asked this soon after leaving a cell still applies to that cell. The player pressed
/// slightly late, and should not have to wait for the next one. At low speed, a longer time would
/// make the head visibly cut corners.
const LATE_TURN_SECONDS: f32 = 0.035;

/// Spreads each step of a round over the time needed to cross a cell. The snake is shown leaving
/// its previous cells, and reaches the current ones just before the next step.
pub struct Glide {
    /// How far the snake is between its previous and its current cells, from 0 to 1.
    progress: f32,
    /// The round before its last step.
    previous: Round,
    /// Whether the last step followed the same direction as the one before.
    went_straight: bool,
    /// After a late turn, how far the head is from its new path.
    detour: Option<Detour>,
}

/// Brings the head smoothly to its new path after a late turn.
struct Detour {
    offset: Vec2,
    /// Progress at the time of the turn.
    start: f32,
}

impl Glide {
    /// Starts with the snake in place, ready for its first step.
    pub fn new(round: &Round) -> Self {
        Self {
            progress: 1.0,
            previous: round.clone(),
            went_straight: false,
            detour: None,
        }
    }

    /// Asks for a turn. If it comes slightly late, the last step is taken again in the right
    /// direction, which can even save the snake. Otherwise, the turn waits for the next cell.
    pub fn turn(&mut self, direction: Direction, round: &mut Round, steering: &mut Steering) {
        let seconds_since_step = self.progress / round.speed();
        let is_late = seconds_since_step < LATE_TURN_SECONDS && self.went_straight;
        if is_late && steering.can_turn_now(direction) {
            let mut corrected = self.previous.clone();
            corrected.step(direction);
            if corrected.status() != Status::Lost {
                self.correct(corrected, round);
                steering.turn(direction);
                steering.advance();
                return;
            }
        }
        steering.turn(direction);
    }

    /// Replaces the last step, while the head stays where it is shown.
    fn correct(&mut self, corrected: Round, round: &mut Round) {
        let shown = self.head(round);
        *round = corrected;
        self.went_straight = false;
        self.detour = Some(Detour {
            offset: shown - self.head(round),
            start: self.progress,
        });
    }

    /// Moves forward by one update. Each time the snake reaches its cells, the round takes a step
    /// in the direction chosen by the player.
    pub fn update(&mut self, round: &mut Round, steering: &mut Steering) {
        self.progress += round.speed() * UPDATE_SECONDS;
        if self.progress < 1.0 {
            return;
        }
        if round.status() != Status::Playing {
            self.progress = 1.0;
            return;
        }

        self.progress -= 1.0;
        self.detour = None;
        self.previous.clone_from(round);
        let direction = steering.direction();
        self.went_straight = steering.advance() == direction;
        round.step(steering.direction());
    }

    /// Returns where to show each part of the snake, from head to tail, as columns and rows.
    pub fn snake(&self, round: &Round) -> impl Iterator<Item = Vec2> {
        // Each part goes where the one before it was. When the snake grows, it has one more part
        // than before: it stays still, under the tail that is leaving.
        let previous = self.previous.snake();
        let last = previous.len() - 1;

        let parts = round.snake().iter().enumerate();
        parts.map(move |(part, cell)| {
            let origin = center(previous[part.min(last)]);
            let place = origin.lerp(center(*cell), self.progress);
            if part == 0 {
                place + self.head_offset()
            } else {
                place
            }
        })
    }

    fn head(&self, round: &Round) -> Vec2 {
        let head = self.snake(round).next();
        head.expect("the snake should have a head")
    }

    /// Returns how far the head still is from its path. It decreases until the end of the cell.
    fn head_offset(&self) -> Vec2 {
        self.detour.as_ref().map_or(Vec2::ZERO, |detour| {
            detour.offset * (1.0 - self.progress) / (1.0 - detour.start)
        })
    }

    /// Returns where to show the food. Once eaten, it remains until the head covers it.
    pub fn food(&self, round: &Round) -> Option<Cell> {
        self.reached(round).food()
    }

    /// Returns the score to show. It increases when the head covers the food, not before: a late
    /// turn can still avoid it until then.
    pub fn score(&self, round: &Round) -> usize {
        self.reached(round).score()
    }

    /// Whether the snake has reached its cells. During a round, it then leaves for the next ones in
    /// the same update, so this only lasts once the round is over.
    pub fn is_finished(&self) -> bool {
        self.progress >= 1.0
    }

    /// Returns the round as of the last cells the snake has fully reached on the screen.
    fn reached<'a>(&'a self, round: &'a Round) -> &'a Round {
        if self.is_finished() {
            round
        } else {
            &self.previous
        }
    }
}

fn center(cell: Cell) -> Vec2 {
    vec2(cell.column as f32, cell.row as f32)
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use fastrand::Rng;

    use super::*;
    use crate::rules::{
        BOARD_SIZE,
        Direction::{Left, Right, Up},
        full_circuit,
    };

    struct Play {
        round: Round,
        steering: Steering,
        glide: Glide,
    }

    impl Play {
        fn new(round: Round) -> Self {
            Self {
                steering: Steering::new(Right),
                glide: Glide::new(&round),
                round,
            }
        }

        fn update(&mut self) {
            self.glide.update(&mut self.round, &mut self.steering);
        }

        fn update_times(&mut self, count: usize) {
            for _ in 0..count {
                self.update();
            }
        }

        /// Presses a key, at the current time.
        fn turn(&mut self, direction: Direction) {
            self.glide
                .turn(direction, &mut self.round, &mut self.steering);
        }

        /// Returns the cell the head is going to.
        fn head_cell(&self) -> (usize, usize) {
            let head = self.round.snake()[0];
            (head.column, head.row)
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
        // Three quarters of a second.
        play.update_times(45);
        assert_eq!(play.round.speed(), 8.0);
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

    /// Starts a round going right with the snake on the given cells, from head to tail.
    fn start_with(snake: &[(usize, usize)]) -> Play {
        let cells = snake.iter().map(|&(column, row)| Cell { column, row });
        Play::new(Round::with_snake(cells.collect(), Rng::with_seed(0)))
    }

    // The first update starts the move from (8, 8) to (9, 8). At the initial speed, a cell takes
    // between seven and eight updates.

    #[test]
    fn slightly_late_turn_applies_to_the_cell_just_left() {
        let mut play = start();
        play.update_times(2);
        assert_eq!(play.head_cell(), (9, 8));
        play.turn(Up);
        assert_eq!(play.head_cell(), (8, 7));
    }

    #[test]
    fn too_late_turn_waits_for_the_next_cell() {
        let mut play = start();
        play.update_times(3);
        play.turn(Up);
        assert_eq!(play.head_cell(), (9, 8));
        play.update_times(10);
        assert_eq!(play.head_cell(), (9, 7));
    }

    #[test]
    fn late_turns_have_the_same_time_at_full_speed() {
        // A long snake folded on three rows, with its head going right along row 5.
        let first_row = (0..10).rev().map(|column| (column, 5));
        let second_row = (0..16).map(|column| (column, 6));
        let third_row = (0..16).rev().map(|column| (column, 7));
        let cells: Vec<_> = first_row.chain(second_row).chain(third_row).collect();

        for (updates, is_accepted) in [(2, true), (3, false)] {
            let mut play = start_with(&cells);
            assert_eq!(play.round.speed(), 12.0);
            play.update_times(updates);
            play.turn(Up);
            let expected = if is_accepted { (9, 4) } else { (10, 5) };
            assert_eq!(play.head_cell(), expected, "after {updates} updates");
        }
    }

    #[test]
    fn head_joins_its_new_path_without_jumping() {
        let mut play = start();
        play.update_times(2);
        let before = play.snake();
        play.turn(Up);
        let after = play.snake();
        for (from, to) in before.iter().zip(&after) {
            assert!(distance(*from, *to) < 1e-4, "{from} to {to}");
        }

        let mut head = after[0];
        for _ in 0..5 {
            play.update();
            assert!(distance(head, play.snake()[0]) < 0.25);
            head = play.snake()[0];
        }
        assert!(distance(head, vec2(8.0, 7.0)) < 0.15);
    }

    /// Starts a round with food right in front of the snake.
    fn start_with_food_ahead() -> (Play, Cell) {
        let ahead = Cell { column: 9, row: 8 };
        let round = (0..)
            .map(|seed| Round::new(Rng::with_seed(seed)))
            .find(|round| round.food() == Some(ahead))
            .expect("some round should start with food there");
        (Play::new(round), ahead)
    }

    #[test]
    fn score_and_food_change_when_the_head_reaches_the_food() {
        let (mut play, ahead) = start_with_food_ahead();
        play.update();
        while play.glide.food(&play.round) == Some(ahead) {
            assert_eq!(play.glide.score(&play.round), 0);
            play.update();
        }
        assert_eq!(play.glide.score(&play.round), 1);
        assert!(distance(play.snake()[0], center(ahead)) < 0.15);
    }

    #[test]
    fn late_turn_gives_back_the_food_eaten_by_mistake() {
        let (mut play, ahead) = start_with_food_ahead();
        play.update_times(2);
        assert_eq!(play.round.score(), 1);
        // The player has not seen it increase.
        assert_eq!(play.glide.score(&play.round), 0);

        play.turn(Up);
        assert_eq!(play.round.score(), 0);
        assert_eq!(play.glide.score(&play.round), 0);
        assert_eq!(play.round.food(), Some(ahead));
        assert_eq!(play.round.snake().len(), 3);
    }

    #[test]
    fn late_turn_saves_the_snake_from_a_wall() {
        let mut play = start_with(&[(15, 8), (14, 8), (13, 8)]);
        play.update_times(2);
        assert_eq!(play.round.status(), Status::Lost);
        play.turn(Up);
        assert_eq!(play.round.status(), Status::Playing);
        assert_eq!(play.head_cell(), (15, 7));
    }

    #[test]
    fn late_turn_saves_the_snake_from_its_body() {
        let mut play = start_with(&[(5, 5), (4, 5), (4, 6), (5, 6), (6, 6), (6, 5), (7, 5)]);
        play.update();
        assert_eq!(play.round.status(), Status::Lost);
        play.turn(Up);
        assert_eq!(play.round.status(), Status::Playing);
        assert_eq!(play.head_cell(), (5, 4));
    }

    #[test]
    fn snake_cannot_be_saved_too_late() {
        let mut play = start_with(&[(15, 8), (14, 8), (13, 8)]);
        play.update_times(60);
        play.turn(Up);
        play.update_times(60);
        assert_eq!(play.round.status(), Status::Lost);
        assert_eq!(play.head_cell(), (15, 8));
    }

    #[test]
    fn late_turn_that_would_lose_waits_for_the_next_cell() {
        // Turning up from (5, 5) would hit the body, but not from the next cell.
        let mut play = start_with(&[(5, 5), (4, 5), (4, 4), (5, 4), (5, 3)]);
        play.update();
        play.turn(Up);
        assert_eq!(play.head_cell(), (6, 5));
        play.update_times(10);
        assert_eq!(play.head_cell(), (6, 4));
        assert_eq!(play.round.status(), Status::Playing);
    }

    #[test]
    fn tight_turn_back_works_even_late() {
        let mut play = start();
        play.update_times(2);
        play.turn(Up);
        play.turn(Left);
        assert_eq!(play.head_cell(), (8, 7));
        play.update_times(10);
        assert_eq!(play.head_cell(), (7, 7));
    }

    #[test]
    fn turn_already_taken_is_not_replaced() {
        let mut play = start();
        play.turn(Up);
        play.update();
        play.turn(Left);
        assert_eq!(play.head_cell(), (8, 7));
        play.update_times(10);
        assert_eq!(play.head_cell(), (7, 7));
    }
}
