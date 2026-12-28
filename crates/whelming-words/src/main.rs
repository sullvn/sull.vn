//!
//! Learns to make up new words from a list of real
//! ones, one character at a time.
//!
//! A port of the network from part 2 of Karpathy's
//! makemore, with the calmer starting weights of part 3.
//!
//! Takes the path of a text file with one word per
//! line, and prints the loss and some made-up words as it
//! trains.
//!

mod config;
mod dataset;
mod error;
mod mlp;
mod model;
mod vocabulary;

use std::env::args_os;
use std::error::Error;
use std::fs::read_to_string;
use std::io::{Write, stdout};

use rand::SeedableRng;
use rand::rngs::SmallRng;

use crate::config::{BURST_STEPS, DECAY_BURSTS, DECAYED_LEARNING_RATE, LEARNING_RATE};
use crate::model::Model;

fn main() -> Result<(), Box<dyn Error>> {
    let path = args_os().nth(1).ok_or("usage: whelming-words <path>")?;
    let text = read_to_string(path)?;

    let mut rng = SmallRng::seed_from_u64(2_147_483_647);
    let mut model = Model::new(&text, &mut rng)?;

    for burst in 1..=20 {
        let lr = if burst <= DECAY_BURSTS {
            LEARNING_RATE
        } else {
            DECAYED_LEARNING_RATE
        };
        model.train(BURST_STEPS, lr, &mut rng)?;

        let loss = model.test_loss()?;
        let words = (0..5)
            .map(|_| model.generate(&mut rng))
            .collect::<Result<Vec<_>, _>>()?
            .join(", ");
        let steps_n = burst * BURST_STEPS;
        writeln!(stdout(), "{steps_n} steps, loss: {loss:.3}, {words}")?;
    }

    Ok(())
}
