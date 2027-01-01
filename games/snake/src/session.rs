//! Goes from the start screen to a round, then to its end and to a new round.

use engine::ObjectId;
use fastrand::Rng;

use crate::{
    glide::Glide,
    rules::{Direction, Round, Status},
    steering::Steering,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// The first round is ready, and waits for the player.
    Start,
    Playing,
    Paused,
    Lost,
    Won,
}

/// What happens from the opening of the game until the player quits.
pub struct Session {
    moment: Moment,
    pub round: Round,
    pub glide: Glide,
    steering: Steering,
    /// Identifies each part of the snake, from head to tail, so that the engine smooths it.
    pub part_ids: Vec<ObjectId>,
    /// Gives each round its own random generator.
    rng: Rng,
}

impl Session {
    pub fn new(mut rng: Rng) -> Self {
        let round = Round::new(rng.fork());
        Self {
            moment: Moment::Start,
            glide: Glide::new(&round),
            steering: Steering::new(Direction::Right),
            part_ids: new_part_ids(&round),
            round,
            rng,
        }
    }

    pub fn moment(&self) -> Moment {
        self.moment
    }

    /// Starts the first round, or a new one once the last is over. Ignored during a round,
    /// even paused.
    pub fn play(&mut self) {
        match self.moment {
            Moment::Start => {}
            Moment::Playing | Moment::Paused => return,
            // The new snake gets new identifiers: it must not glide from the place of the old one.
            Moment::Lost | Moment::Won => *self = Self::new(self.rng.fork()),
        }
        self.moment = Moment::Playing;
    }

    /// Stops a round being played, until the player resumes it.
    pub fn pause(&mut self) {
        if self.moment == Moment::Playing {
            self.moment = Moment::Paused;
        }
    }

    /// Pauses the round, or resumes it exactly where it was. Ignored outside of a round.
    pub fn toggle_pause(&mut self) {
        match self.moment {
            Moment::Playing => self.moment = Moment::Paused,
            Moment::Paused => self.moment = Moment::Playing,
            Moment::Start | Moment::Lost | Moment::Won => {}
        }
    }

    /// Asks for a turn. Ignored when the snake is not moving.
    pub fn turn(&mut self, direction: Direction) {
        if self.moment == Moment::Playing {
            self.glide
                .turn(direction, &mut self.round, &mut self.steering);
        }
    }

    /// Moves the round forward by one update, if it is being played.
    pub fn update(&mut self) {
        if self.moment != Moment::Playing {
            return;
        }

        self.glide.update(&mut self.round, &mut self.steering);
        // The snake changes length from its tail: the other parts keep their identifier.
        self.part_ids
            .resize_with(self.round.snake().len(), ObjectId::unique);

        // Until the end of the glide, a late turn can still save the snake.
        if self.glide.is_finished() {
            self.moment = match self.round.status() {
                Status::Playing => Moment::Playing,
                Status::Lost => Moment::Lost,
                Status::Won => Moment::Won,
            };
        }
    }
}

fn new_part_ids(round: &Round) -> Vec<ObjectId> {
    round.snake().iter().map(|_| ObjectId::unique()).collect()
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::*;
    use crate::rules::{BOARD_SIZE, Cell, full_circuit};

    /// Far more updates than needed to cross the board.
    const LONG_TIME: usize = 300;

    fn start() -> Session {
        Session::new(Rng::with_seed(0))
    }

    fn snake(session: &Session) -> Vec<Vec2> {
        session.glide.snake(&session.round).collect()
    }

    fn update_until_the_end(session: &mut Session) {
        for _ in 0..LONG_TIME {
            session.update();
        }
        assert_ne!(session.moment(), Moment::Playing);
    }

    /// Plays straight into the wall.
    fn lost() -> Session {
        let mut session = start();
        session.play();
        update_until_the_end(&mut session);
        session
    }

    /// Plays the last move of a round where a single cell is left.
    fn won() -> Session {
        let mut cell = Cell { column: 0, row: 0 };
        let mut cells = vec![cell];
        while cells.len() < BOARD_SIZE * BOARD_SIZE - 1 {
            cell = cell.neighbor(full_circuit(cell)).unwrap();
            cells.push(cell);
        }
        let cells = cells.into_iter().rev().collect();

        let mut session = start();
        session.round = Round::with_snake(cells, Rng::with_seed(0));
        session.glide = Glide::new(&session.round);
        session.steering = Steering::new(full_circuit(cell));
        session.play();
        update_until_the_end(&mut session);
        session
    }

    #[test]
    fn nothing_moves_before_the_player_starts() {
        let mut session = start();
        let before = snake(&session);
        session.turn(Direction::Up);
        for _ in 0..LONG_TIME {
            session.update();
        }
        assert_eq!(session.moment(), Moment::Start);
        assert_eq!(snake(&session), before);
    }

    #[test]
    fn turns_asked_before_the_start_are_forgotten() {
        let mut session = start();
        session.turn(Direction::Up);
        session.play();
        session.update();
        assert_eq!(session.round.snake()[0], Cell { column: 9, row: 8 });
    }

    #[test]
    fn starting_keeps_the_round_already_shown() {
        let mut session = start();
        let (food, ids) = (session.round.food(), session.part_ids.clone());
        session.play();
        assert_eq!(session.moment(), Moment::Playing);
        assert_eq!(session.round.food(), food);
        assert_eq!(session.part_ids, ids);
    }

    #[test]
    fn playing_again_is_ignored_during_a_round() {
        let mut session = start();
        session.play();
        for _ in 0..20 {
            session.update();
        }
        let before = snake(&session);
        session.play();
        assert_eq!(snake(&session), before);
    }

    /// Places of the snake after each of the next updates.
    fn next_places(session: &mut Session) -> Vec<Vec<Vec2>> {
        let updates = 0..20;
        updates
            .map(|_| {
                session.update();
                snake(session)
            })
            .collect()
    }

    #[test]
    fn paused_round_resumes_exactly_where_it_was() {
        let [mut paused, mut uninterrupted] = [start(), start()];
        for session in [&mut paused, &mut uninterrupted] {
            session.play();
            for _ in 0..10 {
                session.update();
            }
            // Still waiting for the next cell when the pause begins.
            session.turn(Direction::Up);
        }

        paused.toggle_pause();
        assert_eq!(paused.moment(), Moment::Paused);
        let before = snake(&paused);
        for _ in 0..LONG_TIME {
            paused.update();
        }
        assert_eq!(snake(&paused), before);

        // Neither of these keys has an effect during the pause.
        paused.turn(Direction::Left);
        paused.play();
        assert_eq!(paused.moment(), Moment::Paused);

        paused.toggle_pause();
        assert_eq!(paused.moment(), Moment::Playing);
        assert_eq!(next_places(&mut paused), next_places(&mut uninterrupted));
    }

    #[test]
    fn losing_focus_pauses_without_ever_resuming() {
        let mut session = start();
        session.play();
        session.pause();
        assert_eq!(session.moment(), Moment::Paused);
        session.pause();
        assert_eq!(session.moment(), Moment::Paused);
    }

    #[test]
    fn pause_is_ignored_outside_of_a_round() {
        for mut session in [start(), lost(), won()] {
            let moment = session.moment();
            session.pause();
            assert_eq!(session.moment(), moment);
            session.toggle_pause();
            assert_eq!(session.moment(), moment);
        }
    }

    #[test]
    fn hitting_a_wall_loses() {
        assert_eq!(lost().moment(), Moment::Lost);
    }

    #[test]
    fn filling_the_board_wins() {
        let session = won();
        assert_eq!(session.moment(), Moment::Won);
        assert_eq!(session.part_ids.len(), BOARD_SIZE * BOARD_SIZE);
    }

    #[test]
    fn loss_is_announced_once_a_late_turn_is_no_longer_possible() {
        let mut session = start();
        session.play();
        while session.round.status() == Status::Playing {
            session.update();
        }
        assert_eq!(session.moment(), Moment::Playing);

        session.turn(Direction::Up);
        assert_eq!(session.round.status(), Status::Playing);
        session.update();
        assert_eq!(session.moment(), Moment::Playing);
    }

    #[test]
    fn new_round_starts_afresh_after_a_loss_or_a_win() {
        for mut session in [lost(), won()] {
            let old_ids = session.part_ids.clone();
            session.turn(Direction::Up);
            session.play();

            assert_eq!(session.moment(), Moment::Playing);
            assert_eq!(session.round.status(), Status::Playing);
            assert_eq!(session.glide.score(&session.round), 0);
            assert_eq!(snake(&session), snake(&start()));
            assert_eq!(session.part_ids.len(), 3);
            assert!(session.part_ids.iter().all(|id| !old_ids.contains(id)));

            session.update();
            assert_eq!(session.round.snake()[0], Cell { column: 9, row: 8 });
            update_until_the_end(&mut session);
            assert_eq!(session.moment(), Moment::Lost);
        }
    }

    #[test]
    fn rounds_do_not_all_have_the_same_food() {
        let mut session = start();
        let mut foods = Vec::new();
        for _ in 0..5 {
            session.play();
            foods.push(session.round.food());
            update_until_the_end(&mut session);
        }
        assert!(foods.iter().any(|food| *food != foods[0]));
    }
}
