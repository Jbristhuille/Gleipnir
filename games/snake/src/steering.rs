//! Remembers the turns asked by the player, so that quick ones are not lost.

use std::collections::VecDeque;

use crate::rules::Direction;

/// Enough for a tight turn back. More would make the snake seem late.
const MAX_PENDING_TURNS: usize = 2;

pub struct Steering {
    /// Where the snake is going.
    direction: Direction,
    /// Turns to apply next, one per cell.
    pending: VecDeque<Direction>,
}

impl Steering {
    pub fn new(direction: Direction) -> Self {
        Self {
            direction,
            pending: VecDeque::new(),
        }
    }

    /// Asks for a turn. It is ignored if the snake already goes that way, if it would turn back,
    /// or if too many turns are pending.
    pub fn turn(&mut self, direction: Direction) {
        // What matters is where the snake will be going when this turn is applied.
        let previous = *self.pending.back().unwrap_or(&self.direction);
        let changes_nothing = direction == previous;
        let turns_back = direction == previous.opposite();

        if !changes_nothing && !turns_back && self.pending.len() < MAX_PENDING_TURNS {
            self.pending.push_back(direction);
        }
    }

    /// Returns where the snake is going.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Whether a direction is a turn that could be taken right now, with nothing to wait for.
    pub fn can_turn_now(&self, direction: Direction) -> bool {
        let is_turn = direction != self.direction && direction != self.direction.opposite();
        is_turn && self.pending.is_empty()
    }

    /// Returns the direction to follow for the next cell, applying a pending turn if any.
    pub fn advance(&mut self) -> Direction {
        if let Some(turn) = self.pending.pop_front() {
            self.direction = turn;
        }
        self.direction
    }
}

#[cfg(test)]
mod tests {
    use fastrand::Rng;

    use super::*;
    use crate::rules::{Direction::*, Round, Status};

    /// Asks for turns during a single cell, with a snake going right, then returns the
    /// directions followed for the next three cells.
    fn directions_after(turns: &[Direction]) -> [Direction; 3] {
        let mut steering = Steering::new(Right);
        for turn in turns {
            steering.turn(*turn);
        }
        [(); 3].map(|()| steering.advance())
    }

    #[test]
    fn snake_goes_straight_without_any_turn() {
        assert_eq!(directions_after(&[]), [Right, Right, Right]);
    }

    #[test]
    fn quick_turns_are_applied_in_order_one_per_cell() {
        assert_eq!(directions_after(&[Up, Left]), [Up, Left, Left]);
        assert_eq!(directions_after(&[Down, Right]), [Down, Right, Right]);
    }

    #[test]
    fn turning_back_is_ignored() {
        assert_eq!(directions_after(&[Left]), [Right, Right, Right]);
    }

    #[test]
    fn turning_back_from_a_pending_turn_is_ignored() {
        assert_eq!(directions_after(&[Up, Down]), [Up, Up, Up]);
    }

    #[test]
    fn direction_already_followed_is_ignored() {
        // Otherwise, these would take the place of the turn to the left.
        assert_eq!(
            directions_after(&[Right, Right, Up, Left]),
            [Up, Left, Left]
        );
        assert_eq!(directions_after(&[Up, Up, Up, Left]), [Up, Left, Left]);
    }

    #[test]
    fn turns_beyond_two_are_ignored() {
        assert_eq!(directions_after(&[Up, Left, Down]), [Up, Left, Left]);
    }

    #[test]
    fn applied_turn_makes_room_for_another() {
        let mut steering = Steering::new(Right);
        steering.turn(Up);
        steering.turn(Left);
        assert_eq!(steering.advance(), Up);

        steering.turn(Down);
        assert_eq!(steering.advance(), Left);
        assert_eq!(steering.advance(), Down);
    }

    #[test]
    fn snake_survives_a_tight_turn_back() {
        let mut round = Round::new(Rng::with_seed(0));
        let mut steering = Steering::new(Right);
        let start = round.snake()[0];

        steering.turn(Up);
        steering.turn(Left);
        for _ in 0..3 {
            round.step(steering.advance());
        }

        assert_eq!(round.status(), Status::Playing);
        let head = round.snake()[0];
        assert_eq!((head.column, head.row), (start.column - 2, start.row - 1));
    }
}
