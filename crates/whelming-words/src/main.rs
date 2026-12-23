//!
//! Learns to make up new words from a list of real
//! ones, one character at a time.
//!
//! A port of the network from part 2 of Karpathy's
//! makemore.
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

use crate::model::Model;

fn main() -> Result<(), Box<dyn Error>> {
    let path = args_os().nth(1).ok_or("usage: whelming-words <path>")?;
    let text = read_to_string(path)?;

    let mut rng = SmallRng::seed_from_u64(2_147_483_647);
    let mut model = Model::new(&text, &mut rng)?;

    // 200,000 steps in all, as in makemore
    for burst in 1..=20 {
        model.train(10_000, &mut rng)?;

        let loss = model.test_loss()?.ok_or("too few words to test on")?;
        let words = (0..5)
            .map(|_| model.generate(&mut rng))
            .collect::<Result<Vec<_>, _>>()?
            .join(", ");
        writeln!(stdout(), "{burst}0,000 steps, loss: {loss:.3}, {words}")?;
    }

    Ok(())
}
