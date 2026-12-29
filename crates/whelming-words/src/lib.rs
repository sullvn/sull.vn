//!
//! Learns to make up new words from a list of real
//! ones, one character at a time.
//!
//! A port of the network from part 2 of Karpathy's
//! makemore, with the calmer starting weights of part 3.
//!

mod bindings;
mod config;
mod dataset;
mod error;
mod mlp;
mod model;
mod vocabulary;

pub use bindings::Trainer;
