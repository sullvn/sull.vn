use wasm_bindgen::prelude::*;

use crate::turn::Turn;
use crate::world::Direction;

///
/// What the player pressed, tapped or clicked since the
/// last move.
///
/// Arrows point on the screen. Taps turn relative to
/// their snake's heading.
///
#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// Nothing, so the player's snake goes straight
    None = 0,

    /// The up arrow
    Up = 1,

    /// The right arrow
    Right = 2,

    /// The down arrow
    Down = 3,

    /// The left arrow
    Left = 4,

    /// A tap on the left half of the screen
    TapLeft = 5,

    /// A tap on the right half of the screen
    TapRight = 6,

    /// A click or tap on the board, which sets a parked snake off straight
    Click = 7,
}

///
/// The move a moving snake makes for `input`.
///
/// The arrow behind the snake is ignored, as it can't
/// reverse.
///
pub(crate) fn steer(input: Input, heading: Direction) -> Turn {
    match input {
        Input::TapLeft => Turn::Left,
        Input::TapRight => Turn::Right,
        Input::None | Input::Up | Input::Right | Input::Down | Input::Left | Input::Click => {
            arrow_turn(input, heading).unwrap_or(Turn::Straight)
        }
    }
}

///
/// The move a parked snake wakes with, if `input` wakes
/// it.
///
/// Any arrow wakes it, so the player never wonders
/// which one to press. The arrow behind it can't
/// reverse, so like a tap or click it sets off straight.
///
pub(crate) fn wake(input: Input, heading: Direction) -> Option<Turn> {
    match input {
        Input::None => None,
        Input::TapLeft | Input::TapRight | Input::Click => Some(Turn::Straight),
        Input::Up | Input::Right | Input::Down | Input::Left => Some(steer(input, heading)),
    }
}

/// The turn toward an arrow, unless it's behind the snake
fn arrow_turn(input: Input, heading: Direction) -> Option<Turn> {
    let direction = match input {
        Input::Up => Direction::North,
        Input::Right => Direction::East,
        Input::Down => Direction::South,
        Input::Left => Direction::West,
        Input::None | Input::TapLeft | Input::TapRight | Input::Click => return None,
    };

    heading.turn_to(direction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steer() {
        assert_eq!(
            INPUTS.map(|input| super::steer(input, Direction::North)),
            [
                Turn::Straight,
                Turn::Straight,
                Turn::Right,
                Turn::Straight,
                Turn::Left,
                Turn::Left,
                Turn::Right,
                Turn::Straight,
            ],
            "steer goes straight for nothing, a click, the forward arrow, or the reverse arrow"
        );
    }

    #[test]
    fn steer_relative() {
        assert_eq!(
            [Input::Up, Input::Down, Input::TapLeft]
                .map(|input| super::steer(input, Direction::East)),
            [Turn::Left, Turn::Right, Turn::Left],
            "steer turns arrows by the heading, and taps by the snake's own left and right"
        );
    }

    #[test]
    fn wake() {
        assert_eq!(
            INPUTS.map(|input| super::wake(input, Direction::North)),
            [
                None,
                Some(Turn::Straight),
                Some(Turn::Right),
                Some(Turn::Straight),
                Some(Turn::Left),
                Some(Turn::Straight),
                Some(Turn::Straight),
                Some(Turn::Straight),
            ],
            "wake ignores nothing, sets off straight for the reverse arrow, and taps and clicks only wake"
        );
    }

    const INPUTS: [Input; 8] = [
        Input::None,
        Input::Up,
        Input::Right,
        Input::Down,
        Input::Left,
        Input::TapLeft,
        Input::TapRight,
        Input::Click,
    ];
}
