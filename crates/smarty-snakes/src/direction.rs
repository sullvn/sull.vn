use wasm_bindgen::prelude::*;

use crate::world;

/// A fixed direction on the board, named like a map
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Toward the top of the board
    North = "North",

    /// Toward the right of the board
    East = "East",

    /// Toward the bottom of the board
    South = "South",

    /// Toward the left of the board
    West = "West",
}

impl From<world::Direction> for Direction {
    fn from(direction: world::Direction) -> Self {
        match direction {
            world::Direction::North => Self::North,
            world::Direction::East => Self::East,
            world::Direction::South => Self::South,
            world::Direction::West => Self::West,
        }
    }
}
