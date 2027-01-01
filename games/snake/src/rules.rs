//! The rules of the game, cell by cell. They know nothing about display or keyboard.

use std::collections::VecDeque;

/// Number of cells along each side of the board.
pub const BOARD_SIZE: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// A cell of the board. Row 0 is the furthest from the player, and column 0 is on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub column: usize,
    pub row: usize,
}

impl Cell {
    /// Returns the next cell in a direction, or nothing past the edge of the board.
    fn neighbor(self, direction: Direction) -> Option<Cell> {
        let (columns, rows) = match direction {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let column = self.column.checked_add_signed(columns)?;
        let row = self.row.checked_add_signed(rows)?;
        (column < BOARD_SIZE && row < BOARD_SIZE).then_some(Cell { column, row })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Lost,
}

/// A game from its start to its end.
pub struct Round {
    /// The cells of the snake, from head to tail.
    snake: VecDeque<Cell>,
    status: Status,
}

impl Round {
    /// Places the snake near the center, three cells long and facing right.
    pub fn new() -> Self {
        let row = BOARD_SIZE / 2;
        let head = BOARD_SIZE / 2;
        Self {
            snake: [head, head - 1, head - 2]
                .map(|column| Cell { column, row })
                .into(),
            status: Status::Playing,
        }
    }

    /// Returns the cells of the snake, from head to tail.
    pub fn snake(&self) -> &VecDeque<Cell> {
        &self.snake
    }

    pub fn status(&self) -> Status {
        self.status
    }

    /// Moves the snake by one cell. If it cannot, the round is lost and the snake stays in place.
    pub fn step(&mut self, direction: Direction) {
        if self.status != Status::Playing {
            return;
        }

        match self.snake[0].neighbor(direction) {
            Some(cell) if !self.is_blocked(cell) => {
                self.snake.pop_back();
                self.snake.push_front(cell);
            }
            _ => self.status = Status::Lost,
        }
    }

    /// Whether the body prevents the head from entering a cell. The tail does not, as it leaves
    /// its cell at the same time.
    fn is_blocked(&self, cell: Cell) -> bool {
        let without_tail = self.snake.len() - 1;
        self.snake
            .iter()
            .take(without_tail)
            .any(|part| *part == cell)
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction::*, *};

    const LAST: usize = BOARD_SIZE - 1;

    /// Creates a round with the snake on the given columns and rows, from head to tail.
    fn round_with(snake: &[(usize, usize)]) -> Round {
        Round {
            snake: snake
                .iter()
                .map(|&(column, row)| Cell { column, row })
                .collect(),
            status: Status::Playing,
        }
    }

    /// Returns the columns and rows of the snake, from head to tail.
    fn positions(round: &Round) -> Vec<(usize, usize)> {
        let snake = round.snake().iter();
        snake.map(|cell| (cell.column, cell.row)).collect()
    }

    #[test]
    fn snake_starts_near_the_center_facing_right() {
        let round = Round::new();
        assert_eq!(BOARD_SIZE, 16);
        assert_eq!(positions(&round), [(8, 8), (7, 8), (6, 8)]);
        assert_eq!(round.status(), Status::Playing);
    }

    #[test]
    fn head_moves_by_one_cell_in_each_direction() {
        // The snake comes from the opposite side, so that it never turns back.
        for (direction, tail, expected) in [
            (Up, (5, 6), (5, 4)),
            (Down, (5, 4), (5, 6)),
            (Left, (6, 5), (4, 5)),
            (Right, (4, 5), (6, 5)),
        ] {
            let mut round = round_with(&[(5, 5), tail]);
            round.step(direction);
            assert_eq!(positions(&round), [expected, (5, 5)], "{direction:?}");
            assert_eq!(round.status(), Status::Playing);
        }
    }

    #[test]
    fn body_follows_the_head_around_corners() {
        let mut round = Round::new();
        round.step(Up);
        assert_eq!(positions(&round), [(8, 7), (8, 8), (7, 8)]);
        round.step(Left);
        assert_eq!(positions(&round), [(7, 7), (8, 7), (8, 8)]);
        round.step(Left);
        assert_eq!(positions(&round), [(6, 7), (7, 7), (8, 7)]);
    }

    #[test]
    fn leaving_the_board_loses_on_each_side() {
        for (direction, snake) in [
            (Up, [(5, 0), (5, 1)]),
            (Down, [(5, LAST), (5, LAST - 1)]),
            (Left, [(0, 5), (1, 5)]),
            (Right, [(LAST, 5), (LAST - 1, 5)]),
        ] {
            let mut round = round_with(&snake);
            round.step(direction);
            assert_eq!(round.status(), Status::Lost, "{direction:?}");
            assert_eq!(positions(&round), snake, "the snake should stay in place");
        }
    }

    #[test]
    fn snake_can_reach_the_edge_without_losing() {
        let mut round = Round::new();
        for _ in 0..LAST - 8 {
            round.step(Right);
        }
        assert_eq!(positions(&round)[0], (LAST, 8));
        assert_eq!(round.status(), Status::Playing);
    }

    #[test]
    fn touching_the_body_loses() {
        // The head, at (5, 5), is surrounded by a body that continues past it.
        let snake = [(5, 5), (5, 6), (6, 6), (6, 5), (6, 4)];
        let mut round = round_with(&snake);
        round.step(Right);
        assert_eq!(round.status(), Status::Lost);
        assert_eq!(positions(&round), snake);
    }

    #[test]
    fn turning_back_loses() {
        let mut round = Round::new();
        round.step(Left);
        assert_eq!(round.status(), Status::Lost);
    }

    #[test]
    fn head_can_enter_the_cell_left_by_the_tail() {
        // A square of four cells, whose tail is right in front of the head.
        let mut round = round_with(&[(5, 5), (5, 6), (6, 6), (6, 5)]);
        round.step(Right);
        assert_eq!(round.status(), Status::Playing);
        assert_eq!(positions(&round), [(6, 5), (5, 5), (5, 6), (6, 6)]);
    }

    #[test]
    fn lost_round_does_not_move_anymore() {
        let mut round = round_with(&[(0, 5), (1, 5)]);
        round.step(Left);
        // This move would have been possible before losing.
        round.step(Up);
        assert_eq!(round.status(), Status::Lost);
        assert_eq!(positions(&round), [(0, 5), (1, 5)]);
    }
}
