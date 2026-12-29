//! A snake game where every other snake learns from the player

mod bindings;
mod body;
mod brain;
mod config;
mod controls;
mod game;
mod senses;
mod turn;
mod world;

#[cfg(test)]
mod testing;

pub use bindings::Game;
pub use body::SnakeBody;
