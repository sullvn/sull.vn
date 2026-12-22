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
    /// The up arrow
    Up = "Up",

    /// The right arrow
    Right = "Right",

    /// The down arrow
    Down = "Down",

    /// The left arrow
    Left = "Left",

    /// A tap on the left half of the screen
    TapLeft = "TapLeft",

    /// A tap on the right half of the screen
    TapRight = "TapRight",

    /// A click or tap on the board, which sets a parked snake off straight
    Click = "Click",
}

///
/// The move a moving snake makes for `input`.
///
/// The arrow behind the snake is ignored, as it can't
/// reverse.
///
pub(crate) fn steer(input: Input, heading: Direction) -> Turn {
    match input {
        Input::Click | Input::__Invalid => Turn::Straight,
        Input::TapLeft => Turn::Left,
        Input::TapRight => Turn::Right,
        Input::Up => toward(heading, Direction::North),
        Input::Right => toward(heading, Direction::East),
        Input::Down => toward(heading, Direction::South),
        Input::Left => toward(heading, Direction::West),
    }
}

///
/// The move a parked snake wakes with.
///
/// Any arrow wakes it, so the player never wonders
/// which one to press. The arrow behind it can't
/// reverse, so like a tap or click it sets off straight.
///
pub(crate) fn wake(input: Input, heading: Direction) -> Turn {
    match input {
        Input::TapLeft | Input::TapRight | Input::Click | Input::__Invalid => Turn::Straight,
        Input::Up | Input::Right | Input::Down | Input::Left => steer(input, heading),
    }
}

/// The turn toward `arrow`, or straight on if it's behind the snake
fn toward(heading: Direction, arrow: Direction) -> Turn {
    heading.turn_to(arrow).unwrap_or(Turn::Straight)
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
                Turn::Right,
                Turn::Straight,
                Turn::Left,
                Turn::Left,
                Turn::Right,
                Turn::Straight,
            ],
            "steer goes straight for a click, the forward arrow, or the reverse arrow"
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
                Turn::Straight,
                Turn::Right,
                Turn::Straight,
                Turn::Left,
                Turn::Straight,
                Turn::Straight,
                Turn::Straight,
            ],
            "wake sets off straight for the reverse arrow, and taps and clicks only wake"
        );
    }

    const INPUTS: [Input; 7] = [
        Input::Up,
        Input::Right,
        Input::Down,
        Input::Left,
        Input::TapLeft,
        Input::TapRight,
        Input::Click,
    ];
}
