use wasm_bindgen::prelude::*;

use crate::world::Direction;

///
/// The way a snake goes on from a cell: toward its next
/// cell, or the way its head faces.
///
/// Drawing needs it, as a grid of [`Cell`](crate::Cell)
/// codes can't tell a coiled snake's cells apart.
///
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heading {
    /// No snake on the cell
    None = 0,

    /// Toward the top of the board
    North = 1,

    /// Toward the right of the board
    East = 2,

    /// Toward the bottom of the board
    South = 3,

    /// Toward the left of the board
    West = 4,
}

impl From<Option<Direction>> for Heading {
    fn from(direction: Option<Direction>) -> Self {
        match direction {
            None => Self::None,
            Some(Direction::North) => Self::North,
            Some(Direction::East) => Self::East,
            Some(Direction::South) => Self::South,
            Some(Direction::West) => Self::West,
        }
    }
}

impl From<Heading> for u8 {
    fn from(heading: Heading) -> Self {
        match heading {
            Heading::None => 0,
            Heading::North => 1,
            Heading::East => 2,
            Heading::South => 3,
            Heading::West => 4,
        }
    }
}
