//!
//! Learns to make up new words from a list of real
//! ones, one character at a time.
//!
//! A port of the network from part 2 of Karpathy's
//! makemore, with the calmer starting weights of part 3.
//!
//! - `vocabulary` gives each character a number.
//!
//! - `dataset` turns words into samples to learn from.
//!
//! - `mlp` is the network, which scores each character as
//!   the next one.
//!
//! - `model` trains the network on a list of words, and
//!   makes up new ones.
//!
//! - `bindings` exports the model to JavaScript.
//!

mod bindings;
mod config;
mod dataset;
mod error;
mod mlp;
mod model;
mod vocabulary;

pub use bindings::Trainer;
