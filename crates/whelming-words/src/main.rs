//!
//! Learns to make up new words from a list of real
//! ones, one character at a time.
//!
//! A port of the network from part 2 of Karpathy's
//! makemore.
//!

mod dataset;
mod mlp;
mod vocabulary;

use std::error::Error;
use std::io::{Write, stdout};

use rand::SeedableRng;
use rand::rngs::SmallRng;
use sullgrad::functional::cross_entropy;

use crate::dataset::{Dataset, words};
use crate::mlp::Mlp;
use crate::vocabulary::Vocabulary;

fn main() -> Result<(), Box<dyn Error>> {
    let mut rng = SmallRng::seed_from_u64(2_147_483_647);

    let words = words("emma");
    let vocabulary = Vocabulary::new(&words);
    let dataset = Dataset::new(&words, &vocabulary)?;
    let mut model = Mlp::new(vocabulary.size(), &mut rng);

    let lr = 0.1;

    for _ in 0..10 {
        let logits = model.forward(&dataset.xs)?;
        let loss = cross_entropy(&logits, &dataset.ys)?;
        loss.backward()?;

        for p in model.parameters() {
            p.add_assign(&(-lr * p.grad()))?;
        }

        writeln!(stdout(), "loss: {}", loss.item()?)?;
    }

    Ok(())
}
