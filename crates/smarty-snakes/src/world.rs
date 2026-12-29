//! The board and the snakes on it, which know nothing about learning

mod base;
mod direction;
mod food;
mod point;
mod size;
mod snake;
mod spawn;
mod step;

pub(crate) use base::World;
pub(crate) use direction::Direction;
pub(crate) use point::Point;
pub(crate) use size::Size;
pub(crate) use snake::{Move, PLAYER, Snake, SnakeState, SnakeTail};
