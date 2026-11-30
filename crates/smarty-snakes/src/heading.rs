use wasm_bindgen::prelude::*;

use crate::world::Direction;

/// The way a snake's head faces
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heading {
    /// Toward the top of the board
    North = "North",

    /// Toward the right of the board
    East = "East",

    /// Toward the bottom of the board
    South = "South",

    /// Toward the left of the board
    West = "West",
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
