use rand::Rng;
use rand::seq::SliceRandom;
use sullgrad::functional::cross_entropy;
use sullgrad::{Tensor, TensorError};

use crate::config::{
    BATCH_SAMPLES, DECAY_STEPS, DECAYED_LEARNING_RATE, LEARNING_RATE, WORDS_PER_TEST_WORD,
};
use crate::dataset::{Batch, Dataset, DatasetError, words};
use crate::mlp::Mlp;
use crate::vocabulary::Vocabulary;

///
/// A network that learns from a list of words.
///
/// Some of the words are kept for testing. The network
/// never trains on them, so the loss on them says how
/// well it does on new words, rather than how well it
/// remembers old ones.
///
#[derive(Debug)]
pub(crate) struct Model {
    mlp: Mlp,
    training: Dataset,

    /// `None` when there are too few words to spare any
    test: Option<Batch>,

    /// Training steps taken so far
    steps_n: u64,
}

impl Model {
    ///
    /// An untrained model for the words in `text`, one
    /// per line.
    ///
    /// # Errors
    ///
    /// - [`DatasetError::Empty`] if there are no words.
    ///
    /// - [`DatasetError::Character`] if there are more
    ///   different characters than a [`Vocabulary`] holds.
    ///
    pub(crate) fn new(text: &str, rng: &mut impl Rng) -> Result<Self, DatasetError> {
        let mut words = words(text);
        let vocabulary = Vocabulary::new(&words);

        // Lists are often sorted, so without a shuffle the test words would differ in kind
        words.shuffle(rng);
        let test_n = words.len() / WORDS_PER_TEST_WORD;
        let (test_words, training_words) = words.split_at(test_n);

        let test_batch = match test_words {
            [] => None,
            _ => Some(Dataset::new(test_words, &vocabulary)?.all()),
        };

        Ok(Self {
            mlp: Mlp::new(vocabulary.size(), rng),
            training: Dataset::new(training_words, &vocabulary)?,
            test: test_batch,
            steps_n: 0,
        })
    }

    /// Takes `steps_n` more training steps, each on a random batch
    pub(crate) fn train(&mut self, steps_n: u32, rng: &mut impl Rng) -> Result<(), TensorError> {
        for _ in 0..steps_n {
            let batch = self.training.random(BATCH_SAMPLES, rng);
            self.loss(&batch)?.backward()?;

            let lr = if self.steps_n < DECAY_STEPS {
                LEARNING_RATE
            } else {
                DECAYED_LEARNING_RATE
            };
            for p in self.mlp.parameters() {
                p.add_assign(&(-lr * p.grad()))?;
            }

            self.steps_n += 1;
        }

        Ok(())
    }

    /// The loss on the test words, or `None` when there are too few words to have any
    pub(crate) fn test_loss(&self) -> Result<Option<f32>, TensorError> {
        self.test
            .as_ref()
            .map(|batch| self.loss(batch)?.item())
            .transpose()
    }

    fn loss(&self, Batch { xb, yb }: &Batch) -> Result<Tensor, TensorError> {
        let logits = self.mlp.forward(xb)?;
        cross_entropy(&logits, yb)
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;

    #[test]
    fn learns() {
        let mut rng = SmallRng::seed_from_u64(1);
        let mut model = Model::new(&"emma\nava\n".repeat(10), &mut rng).unwrap();

        let before = model.test_loss().unwrap().unwrap();
        model.train(50, &mut rng).unwrap();
        let after = model.test_loss().unwrap().unwrap();

        assert!(before > 5.0, "the untrained loss starts high");
        assert!(after < 1.0, "training lowers the loss on the test words");
    }

    #[test]
    fn few_words() {
        let mut rng = SmallRng::seed_from_u64(1);
        let mut model = Model::new("emma", &mut rng).unwrap();
        model.train(1, &mut rng).unwrap();

        assert_eq!(
            model.test_loss(),
            Ok(None),
            "a single word is for training, with none left to test on"
        );
    }

    #[test]
    fn no_words() {
        let error = Model::new("\n", &mut SmallRng::seed_from_u64(1)).unwrap_err();

        assert_eq!(
            error,
            DatasetError::Empty,
            "a model needs at least one word"
        );
    }
}
