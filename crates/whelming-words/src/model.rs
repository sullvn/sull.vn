use rand::Rng;
use rand::seq::SliceRandom;
use sullgrad::functional::{cross_entropy, softmax};
use sullgrad::{Tensor, TensorError};

use crate::config::{BATCH_SAMPLES, CONTEXT_CHARS, MAX_CHARS, WORDS_PER_TEST_WORD};
use crate::dataset::Dataset;
use crate::error::DatasetError;
use crate::mlp::Mlp;
use crate::vocabulary::{BOUNDARY, Vocabulary};

///
/// A network that learns from a list of words.
///
/// Some of the words are kept for testing, and the
/// network trains on the rest. So the loss on the test
/// words says how well it does on new words, rather than
/// how well it remembers old ones.
///
/// A single word can't be split, so it's for both. A
/// word that's listed twice can also end up in both.
///
#[derive(Debug)]
pub(crate) struct Model {
    vocabulary: Vocabulary,
    mlp: Mlp,
    training: Dataset,
    test: Dataset,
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
        let (test_words, training_words) = match words.len() {
            1 => (words.as_ref(), words.as_ref()),
            words_n => words.split_at(words_n.div_ceil(WORDS_PER_TEST_WORD)),
        };

        Ok(Self {
            mlp: Mlp::new(vocabulary.size(), rng),
            training: Dataset::new(training_words, &vocabulary)?,
            test: Dataset::new(test_words, &vocabulary)?,
            vocabulary,
        })
    }

    ///
    /// Takes `steps_n` more training steps, each on a
    /// random batch.
    ///
    /// The learning rate, `lr`, is how far each step moves
    /// the parameters.
    ///
    pub(crate) fn train(
        &mut self,
        steps_n: u32,
        lr: f32,
        rng: &mut impl Rng,
    ) -> Result<(), TensorError> {
        for _ in 0..steps_n {
            let batch = self.training.batch(BATCH_SAMPLES, rng)?;
            self.loss(&batch)?.backward()?;

            for p in self.mlp.parameters() {
                p.try_add_assign(&(-lr * p.grad()))?;
            }
        }

        Ok(())
    }

    /// The loss on the test words
    pub(crate) fn test_loss(&self) -> Result<f32, TensorError> {
        self.loss(&self.test)?.item()
    }

    ///
    /// Makes up a word, one random character at a time.
    ///
    /// The network says how likely each character is to
    /// follow the last few. The word ends when its end is
    /// picked, which can be right away, or after
    /// [`MAX_CHARS`].
    ///
    /// # Errors
    ///
    /// [`TensorError::Probability`] if training went
    /// wrong and left the network without usable scores.
    ///
    pub(crate) fn generate(&self, rng: &mut impl Rng) -> Result<String, TensorError> {
        let mut word = String::new();
        let mut context = [BOUNDARY; CONTEXT_CHARS];

        for _ in 0..MAX_CHARS {
            let logits = self.mlp.forward(&Tensor::from([context]))?;
            let probs = softmax(&logits, 1)?;
            let index = probs.multinomial(rng)?.item()?;

            let Some(char) = self.vocabulary.char(index) else {
                break;
            };
            word.push(char);

            let [_, second, third] = context;
            context = [second, third, index];
        }

        Ok(word)
    }

    fn loss(&self, Dataset { x, y }: &Dataset) -> Result<Tensor, TensorError> {
        let logits = self.mlp.forward(x)?;
        cross_entropy(&logits, y)
    }
}

///
/// The words in `text`, one per line.
///
/// Leaves out blank lines and the spaces around words,
/// as people can type the text by hand.
///
fn words(text: &str) -> Box<[&str]> {
    text.lines()
        .map(str::trim)
        .filter(|word| !word.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;
    use crate::config::LEARNING_RATE;

    #[test]
    fn learns() {
        let mut rng = SmallRng::seed_from_u64(1);
        let mut model = Model::new(&"emma\nava\n".repeat(10), &mut rng).unwrap();

        let before = model.test_loss().unwrap();
        model.train(50, LEARNING_RATE, &mut rng).unwrap();
        let after = model.test_loss().unwrap();

        assert!(
            (before - 5.0_f32.ln()).abs() < 0.1,
            "an untrained model finds all 5 indices about as likely"
        );
        assert!(after < 1.0, "training lowers the loss on the test words");
    }

    #[test]
    fn generate() {
        let mut rng = SmallRng::seed_from_u64(1);
        let mut model = Model::new("emma", &mut rng).unwrap();
        model.train(200, LEARNING_RATE, &mut rng).unwrap();

        assert_eq!(
            model.generate(&mut rng).as_deref(),
            Ok("emma"),
            "a model that only knows one word makes up that word"
        );
    }

    #[test]
    fn endless_word() {
        let mut rng = SmallRng::seed_from_u64(1);
        let mut model = Model::new(&"a".repeat(10_000), &mut rng).unwrap();
        model.train(200, LEARNING_RATE, &mut rng).unwrap();

        assert_eq!(
            model.generate(&mut rng),
            Ok("a".repeat(MAX_CHARS)),
            "a word that doesn't end is cut short"
        );
    }

    #[test]
    fn few_words() {
        for text in ["emma", "emma\nava"] {
            let mut rng = SmallRng::seed_from_u64(1);
            let mut model = Model::new(text, &mut rng).unwrap();
            model.train(1, LEARNING_RATE, &mut rng).unwrap();

            assert!(
                model.test_loss().is_ok_and(f32::is_finite),
                "{text:?} is enough to train and test on"
            );
        }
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

    #[test]
    fn typed_words() {
        assert_eq!(
            *words("emma\r\n\n  olivia \nmary ann\n"),
            ["emma", "olivia", "mary ann"],
            "blank lines and outer spaces are left out"
        );
        assert!(words(" \n\n").is_empty(), "blank text has no words");
    }
}
