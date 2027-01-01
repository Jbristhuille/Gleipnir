//! The rules of the game, cell by cell. They know nothing about display or keyboard.

use std::collections::VecDeque;

use fastrand::Rng;

/// Number of cells along each side of the board.
pub const BOARD_SIZE: usize = 16;

const INITIAL_LENGTH: usize = 3;

// Speeds are in cells per second.
const INITIAL_SPEED: f32 = 8.0;
const SPEED_GAIN_PER_FOOD: f32 = 0.2;
const MAX_SPEED: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

/// A cell of the board. Row 0 is the furthest from the player, and column 0 is on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub column: usize,
    pub row: usize,
}

impl Cell {
    /// Returns the next cell in a direction, or nothing past the edge of the board.
    pub fn neighbor(self, direction: Direction) -> Option<Cell> {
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
    /// The snake fills the whole board.
    Won,
}

/// A game from its start to its end.
#[derive(Clone)]
pub struct Round {
    /// The cells of the snake, from head to tail.
    snake: VecDeque<Cell>,
    /// Always on a free cell. Missing only once the board is full.
    food: Option<Cell>,
    status: Status,
    rng: Rng,
}

impl Round {
    /// Places the snake near the center, three cells long and facing right. The random generator
    /// chooses where food appears.
    pub fn new(rng: Rng) -> Self {
        let row = BOARD_SIZE / 2;
        let head = BOARD_SIZE / 2;
        let snake = (0..INITIAL_LENGTH).map(|distance| Cell {
            column: head - distance,
            row,
        });
        Self::with_snake(snake.collect(), rng)
    }

    /// Places a snake on the given cells, from head to tail.
    pub fn with_snake(snake: VecDeque<Cell>, rng: Rng) -> Self {
        let mut round = Self {
            snake,
            food: None,
            status: Status::Playing,
            rng,
        };
        round.place_food();
        round
    }

    /// Returns the cells of the snake, from head to tail.
    pub fn snake(&self) -> &VecDeque<Cell> {
        &self.snake
    }

    pub fn food(&self) -> Option<Cell> {
        self.food
    }

    /// Returns how many times the snake has eaten.
    pub fn score(&self) -> usize {
        self.snake.len() - INITIAL_LENGTH
    }

    /// Returns how fast the snake should move, in cells per second. It increases with the score.
    pub fn speed(&self) -> f32 {
        let speed = INITIAL_SPEED + SPEED_GAIN_PER_FOOD * self.score() as f32;
        speed.min(MAX_SPEED)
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
            Some(cell) if !self.is_blocked(cell) => self.advance_to(cell),
            _ => self.status = Status::Lost,
        }
    }

    /// Moves the head to a free cell. The tail follows, unless the snake grows by eating.
    fn advance_to(&mut self, cell: Cell) {
        self.snake.push_front(cell);
        if self.food == Some(cell) {
            self.place_food();
        } else {
            self.snake.pop_back();
        }
    }

    /// Puts food on a random free cell. Without any left, the round is won.
    fn place_food(&mut self) {
        let free_cells = self.free_cells();
        self.food = self.rng.choice(free_cells);
        if self.food.is_none() {
            self.status = Status::Won;
        }
    }

    fn free_cells(&self) -> Vec<Cell> {
        (0..BOARD_SIZE)
            .flat_map(|row| (0..BOARD_SIZE).map(move |column| Cell { column, row }))
            .filter(|cell| !self.snake.contains(cell))
            .collect()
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

/// Direction to follow from a cell to go through the whole board, and back to the start: up
/// along the left side, then down in zigzags.
#[cfg(test)]
pub fn full_circuit(cell: Cell) -> Direction {
    use Direction::{Down, Left, Right, Up};
    const LAST: usize = BOARD_SIZE - 1;

    let goes_right = cell.row % 2 == 0;
    match cell.column {
        0 if cell.row > 0 => Up,
        LAST if goes_right => Down,
        1 if !goes_right && cell.row < LAST => Down,
        _ if goes_right => Right,
        _ => Left,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{Direction::*, *};

    const LAST: usize = BOARD_SIZE - 1;
    const CORNER: Cell = Cell {
        column: LAST,
        row: LAST,
    };

    /// Creates a round with the snake on the given columns and rows, from head to tail. Food is in
    /// a corner, away from the moves of the tests.
    fn round_with(snake: &[(usize, usize)]) -> Round {
        let snake = snake.iter().map(|&(column, row)| Cell { column, row });
        let mut round = Round::with_snake(snake.collect(), Rng::with_seed(0));
        round.food = Some(CORNER);
        round
    }

    fn new_round() -> Round {
        let mut round = Round::new(Rng::with_seed(0));
        round.food = Some(CORNER);
        round
    }

    /// Returns the columns and rows of the snake, from head to tail.
    fn positions(round: &Round) -> Vec<(usize, usize)> {
        let snake = round.snake().iter();
        snake.map(|cell| (cell.column, cell.row)).collect()
    }

    #[test]
    fn snake_starts_near_the_center_facing_right() {
        let round = new_round();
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
        let mut round = new_round();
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
        let mut round = new_round();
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
        let mut round = new_round();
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

    #[test]
    fn food_is_always_on_a_free_cell() {
        for seed in 0..1000 {
            let round = Round::new(Rng::with_seed(seed));
            let food = round.food().expect("there should be food");
            assert!(!round.snake().contains(&food), "seed {seed}");
        }
    }

    #[test]
    fn food_appears_in_various_places() {
        let foods = (0..1000).map(|seed| Round::new(Rng::with_seed(seed)).food());
        let places: HashSet<_> = foods
            .flatten()
            .map(|cell| (cell.column, cell.row))
            .collect();
        assert!(places.len() > 200, "only {} places", places.len());
    }

    #[test]
    fn eating_gives_a_point_a_cell_and_new_food() {
        let mut round = new_round();
        let food = Cell { column: 9, row: 8 };
        round.food = Some(food);
        assert_eq!(round.score(), 0);

        round.step(Right);

        assert_eq!(round.score(), 1);
        assert_eq!(positions(&round), [(9, 8), (8, 8), (7, 8), (6, 8)]);
        assert!(round.food().is_some_and(|new| new != food));
        assert_eq!(round.status(), Status::Playing);
    }

    #[test]
    fn head_can_enter_the_cell_left_by_the_tail_after_growing() {
        // The snake eats while turning in a square, which its four cells then fill.
        let mut round = round_with(&[(5, 6), (6, 6), (6, 5)]);
        round.food = Some(Cell { column: 5, row: 5 });
        round.step(Up);
        assert_eq!(positions(&round), [(5, 5), (5, 6), (6, 6), (6, 5)]);

        round.food = Some(CORNER);
        round.step(Right);
        assert_eq!(round.status(), Status::Playing);
        assert_eq!(positions(&round), [(6, 5), (5, 5), (5, 6), (6, 6)]);
    }

    #[test]
    fn speed_increases_with_each_food_up_to_a_limit() {
        // A straight snake is enough to get a score, even if it would not fit on the board.
        let speed_at = |score| {
            let snake: Vec<_> = (0..INITIAL_LENGTH + score).map(|x| (x, 0)).collect();
            round_with(&snake).speed()
        };
        assert_eq!(speed_at(0), 8.0);
        assert!((speed_at(1) - 8.2).abs() < 1e-4);
        assert!((speed_at(10) - 10.0).abs() < 1e-4);
        assert!((speed_at(20) - 12.0).abs() < 1e-4);
        assert_eq!(speed_at(21), 12.0);
        assert_eq!(speed_at(200), 12.0);
    }

    #[test]
    fn filling_the_board_wins() {
        let mut round = Round::new(Rng::with_seed(0));
        let cells = BOARD_SIZE * BOARD_SIZE;
        // Each food takes one tour of the circuit at most.
        for _ in 0..cells * cells {
            round.step(full_circuit(round.snake()[0]));
            assert_ne!(round.status(), Status::Lost);
        }

        assert_eq!(round.status(), Status::Won);
        assert_eq!(round.snake().len(), cells);
        assert_eq!(round.score(), cells - 3);
        assert_eq!(round.food(), None);
        let places: HashSet<_> = positions(&round).into_iter().collect();
        assert_eq!(places.len(), cells, "each cell should be filled once");
    }
}
