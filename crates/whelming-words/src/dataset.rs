use std::iter::once;

use num_traits::AsPrimitive;
use rand::{Rng, RngExt};
use sullgrad::{Tensor, TensorError};

use crate::config::CONTEXT_CHARS;
use crate::error::DatasetError;
use crate::vocabulary::{BOUNDARY, Vocabulary};

///
/// Samples to learn from, as `build_dataset` gives in
/// makemore.
///
/// Each sample is 3 characters and the one that
/// follows. The word "emma" makes 5:
///
/// ```text
/// x      y
/// . . .  e
/// . . e  m
/// . e m  m
/// e m m  a
/// m m a  .
/// ```
///
/// Characters are stored as their index in the
/// [`Vocabulary`].
///
#[derive(Debug)]
pub(crate) struct Dataset {
    /// A row of 3 characters for each sample
    pub(crate) x: Tensor,

    /// The character that follows each row of `x`
    pub(crate) y: Tensor,
}

impl Dataset {
    ///
    /// Makes a sample for each character of each word,
    /// and one for each word's end.
    ///
    /// # Errors
    ///
    /// - [`DatasetError::Empty`] if there are no words.
    ///
    /// - [`DatasetError::Character`] if a word has a
    ///   character that isn't in the vocabulary.
    ///
    pub(crate) fn new(words: &[&str], vocabulary: &Vocabulary) -> Result<Self, DatasetError> {
        if words.is_empty() {
            return Err(DatasetError::Empty);
        }

        let mut x = Vec::new();
        let mut y = Vec::new();

        for word in words {
            let mut context = [BOUNDARY; CONTEXT_CHARS];
            let indices = word.chars().map(|char| vocabulary.index(char));

            for index in indices.chain(once(Some(BOUNDARY))) {
                let next = index.ok_or(DatasetError::Character)?;
                x.push(context);
                y.push(next);

                let [_, second, third] = context;
                context = [second, third, next];
            }
        }

        Ok(Self {
            x: Tensor::from(x.as_slice()),
            y: Tensor::from(y.as_slice()),
        })
    }

    ///
    /// A smaller dataset of `samples_n` random samples,
    /// where one can come up more than once.
    ///
    /// Works for datasets of up to 16 million samples, as
    /// an [`f32`] can't hold every row number past that.
    ///
    pub(crate) fn batch(&self, samples_n: usize, rng: &mut impl Rng) -> Result<Self, TensorError> {
        let rows_n = self.y.shape().iter().product();
        let rows = Tensor::from_fn([samples_n], |_| rng.random_range(0..rows_n).as_());

        Ok(Self {
            x: self.x.get(&rows)?,
            y: self.y.get(&rows)?,
        })
    }
}

///
/// The words in `text`, one per line.
///
/// Leaves out blank lines and the spaces around words,
/// as people can type the text by hand.
///
pub(crate) fn words(text: &str) -> Box<[&str]> {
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

    #[test]
    fn samples() {
        let words = ["emma", "a"];
        let Dataset { x, y } = Dataset::new(&words, &Vocabulary::new(&words)).unwrap();

        // a = 1, e = 2, m = 3
        assert_eq!(
            x,
            Tensor::from([
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 2.0],
                [0.0, 2.0, 3.0],
                [2.0, 3.0, 3.0],
                [3.0, 3.0, 1.0],
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
            ]),
            "each row is the 3 characters before, starting over for each word"
        );
        assert_eq!(
            y,
            Tensor::from([2.0, 3.0, 3.0, 1.0, 0.0, 1.0, 0.0]),
            "each row is followed by the next character, or the word's end"
        );
    }

    #[test]
    fn batch() {
        let words = ["a"];
        let dataset = Dataset::new(&words, &Vocabulary::new(&words)).unwrap();
        let Dataset { x, y } = dataset.batch(32, &mut SmallRng::seed_from_u64(1)).unwrap();

        assert_eq!(x.shape(), [32, 3], "a batch has as many rows as asked for");
        assert_eq!(y.shape(), [32], "each row has a character that follows");
    }

    #[test]
    fn no_words() {
        let error = Dataset::new(&[], &Vocabulary::new(&[])).unwrap_err();

        assert_eq!(
            error,
            DatasetError::Empty,
            "a dataset needs at least one word"
        );
    }

    #[test]
    fn unknown_character() {
        let error = Dataset::new(&["emma"], &Vocabulary::new(&["ava"])).unwrap_err();

        assert_eq!(
            error,
            DatasetError::Character,
            "every character has to be in the vocabulary"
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
