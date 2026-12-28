use rand::Rng;
use sullgrad::{Tensor, TensorError};

use crate::config::{
    CONTEXT_CHARS, EMBEDDING_DIMENSIONS, HIDDEN_BIAS_SCALE, HIDDEN_NEURONS, HIDDEN_WEIGHT_SCALE,
    OUTPUT_WEIGHT_SCALE,
};

///
/// A multilayer perceptron that reads the last few
/// characters and scores each character as the next one.
///
#[derive(Debug)]
pub(crate) struct Mlp {
    /// Embeddings, with a row for each character in the vocabulary
    c: Tensor,

    /// Hidden layer weights, from the embeddings of the characters read to each neuron
    w1: Tensor,

    /// Hidden layer biases, one for each neuron
    b1: Tensor,

    /// Output layer weights, from each neuron to a score for each character
    w2: Tensor,

    /// Output layer biases, one for each character
    b2: Tensor,
}

impl Mlp {
    /// Creates a network for `vocabulary_size` characters, with its random parameters drawn from `rng`
    pub(crate) fn new(vocabulary_size: usize, rng: &mut impl Rng) -> Self {
        Self {
            c: Tensor::randn([vocabulary_size, EMBEDDING_DIMENSIONS], rng),
            w1: HIDDEN_WEIGHT_SCALE * Tensor::randn([INPUTS_N, HIDDEN_NEURONS], rng),
            b1: HIDDEN_BIAS_SCALE * Tensor::randn([HIDDEN_NEURONS], rng),
            w2: OUTPUT_WEIGHT_SCALE * Tensor::randn([HIDDEN_NEURONS, vocabulary_size], rng),
            b2: Tensor::from_fn([vocabulary_size], |_| 0.0),
        }
    }

    ///
    /// Forward pass, predicting the next characters
    /// for a batch.
    ///
    /// As `model(Xb)` gives in `PyTorch`.
    ///
    /// Each row of `xb` holds the characters of one
    /// sample. Each row of the result holds the
    /// predicted scores for each possible character.
    ///
    pub(crate) fn forward(&self, xb: &Tensor) -> Result<Tensor, TensorError> {
        let [batch_n, _] = *xb.shape() else {
            return Err(TensorError::Shape);
        };

        let emb = self.c.get(xb)?;
        let embcat = emb.into_shape([batch_n, INPUTS_N])?;
        let hpreact = (&embcat.matmul(&self.w1)? + &self.b1)?;
        let h = hpreact.tanh();
        let logits = (&h.matmul(&self.w2)? + &self.b2)?;

        Ok(logits)
    }

    ///
    /// Model parameters, available for tweaking.
    ///
    /// As `model.parameters()` gives in `PyTorch`.
    ///
    pub(crate) const fn parameters(&mut self) -> [&mut Tensor; 5] {
        [
            &mut self.c,
            &mut self.w1,
            &mut self.b1,
            &mut self.w2,
            &mut self.b2,
        ]
    }
}

/// Numbers the hidden layer takes in, which are the embeddings of every character read
const INPUTS_N: usize = CONTEXT_CHARS * EMBEDDING_DIMENSIONS;

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;

    #[test]
    fn forward() {
        let mlp = Mlp {
            c: Tensor::from([[0.5; 10], [-0.5; 10]]),
            w1: Tensor::from([[0.25]; 30]),
            b1: Tensor::from([0.25]),
            w2: Tensor::from([[1.0, -1.0]]),
            b2: Tensor::from([0.0, 0.5]),
        };
        let xb = Tensor::from([[0.0, 0.0, 1.0]]);

        let h = (1.25_f32 + 0.25).tanh();

        assert_eq!(
            mlp.forward(&xb),
            Ok(Tensor::from([[h, 0.5 - h]])),
            "the scores follow from the parameters"
        );
    }

    #[test]
    fn not_a_batch() {
        let mlp = Mlp::new(27, &mut SmallRng::seed_from_u64(1));
        let batches = [Tensor::from([0.0; 3]), Tensor::from([[0.0; 2]])];

        for xb in batches {
            assert_eq!(
                mlp.forward(&xb),
                Err(TensorError::Shape),
                "forward rejects a batch of shape {:?}",
                xb.shape()
            );
        }
    }

    #[test]
    fn not_a_character() {
        let mlp = Mlp::new(27, &mut SmallRng::seed_from_u64(1));

        assert_eq!(
            mlp.forward(&Tensor::from([[0.0, 0.0, 27.0]])),
            Err(TensorError::Index),
            "forward rejects 27, as the last character is 26"
        );
    }
}
