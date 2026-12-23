//!
//! Learns to make up new words from a list of real
//! ones, one character at a time.
//!
//! A port of the network from part 2 of Karpathy's
//! makemore.
//!

mod mlp;

use std::error::Error;
use std::io::{Write, stdout};

use rand::SeedableRng;
use rand::rngs::SmallRng;
use sullgrad::Tensor;
use sullgrad::functional::cross_entropy;

use crate::mlp::Mlp;

fn main() -> Result<(), Box<dyn Error>> {
    let mut rng = SmallRng::seed_from_u64(2_147_483_647);
    let mut model = Mlp::new(&mut rng);

    //
    // The word "emma", as 5 samples. Characters are
    // numbered from a = 1, and 0 is `.`, which marks
    // both ends of a word:
    //
    //     xb   ...  ..e  .em  emm  mma
    //     yb   e    m    m    a    .
    //
    let xb = Tensor::from([
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 5.0],
        [0.0, 5.0, 13.0],
        [5.0, 13.0, 13.0],
        [13.0, 13.0, 1.0],
    ]);
    let yb = Tensor::from([5.0, 13.0, 13.0, 1.0, 0.0]);

    let lr = 0.1;

    for _ in 0..10 {
        let logits = model.forward(&xb)?;
        let loss = cross_entropy(&logits, &yb)?;
        loss.backward()?;

        for p in model.parameters() {
            p.add_assign(&(-lr * p.grad()))?;
        }

        writeln!(stdout(), "loss: {}", loss.item()?)?;
    }

    Ok(())
}
