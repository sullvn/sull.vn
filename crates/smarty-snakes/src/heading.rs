use wasm_bindgen::prelude::*;

use crate::world::Direction;

/// The way a snake's head faces
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heading {
    /// Toward the top of the board
    North = 0,

    /// Toward the right of the board
    East = 1,

    /// Toward the bottom of the board
    South = 2,

    /// Toward the left of the board
    West = 3,
}

impl From<Direction> for Heading {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::North => Self::North,
            Direction::East => Self::East,
            Direction::South => Self::South,
            Direction::West => Self::West,
        }
    }
}
