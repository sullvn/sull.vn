use std::error::Error;
use std::fmt::{Display, Formatter};
use std::iter::once;

use rand::Rng;
use rand::seq::IndexedRandom;
use sullgrad::Tensor;

use crate::vocabulary::{BOUNDARY, Vocabulary};

///
/// Samples to learn from, as `build_dataset` gives in
/// makemore.
///
/// Each sample is 3 characters and the one that
/// follows. The word "emma" makes 5:
///
/// ```text
/// x   ...  ..e  .em  emm  mma
/// y   e    m    m    a    .
/// ```
///
/// Characters are stored as their index in the
/// [`Vocabulary`].
///
#[derive(Debug)]
pub(crate) struct Dataset {
    samples: Box<[Sample]>,
}

/// Three characters and the one that follows
#[derive(Debug)]
struct Sample {
    x: [f32; 3],
    y: f32,
}

/// Samples in the form the network takes
#[derive(Debug)]
pub(crate) struct Batch {
    /// A row of 3 characters for each sample
    pub(crate) xb: Tensor,

    /// The character that follows each row of `xb`
    pub(crate) yb: Tensor,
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

        let mut samples = Vec::new();

        for word in words {
            let mut context = [BOUNDARY; 3];
            let indices = word.chars().map(|char| vocabulary.index(char));

            for index in indices.chain(once(Some(BOUNDARY))) {
                let y = index.ok_or(DatasetError::Character)?;
                samples.push(Sample { x: context, y });

                let [_, second, third] = context;
                context = [second, third, y];
            }
        }

        Ok(Self {
            samples: samples.into(),
        })
    }

    /// Every sample
    pub(crate) fn all(&self) -> Batch {
        self.samples.iter().collect()
    }

    /// `samples_n` random samples, where one can come up more than once
    pub(crate) fn random(&self, samples_n: usize, rng: &mut impl Rng) -> Batch {
        (0..samples_n)
            .filter_map(|_| self.samples.choose(rng))
            .collect()
    }
}

impl<'a> FromIterator<&'a Sample> for Batch {
    fn from_iter<T: IntoIterator<Item = &'a Sample>>(samples: T) -> Self {
        let (xb, yb): (Vec<_>, Vec<_>) = samples.into_iter().map(|&Sample { x, y }| (x, y)).unzip();

        Self {
            xb: Tensor::from(&*xb),
            yb: Tensor::from(&*yb),
        }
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

/// Words couldn't be made into samples
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum DatasetError {
    /// There were no words
    Empty,

    /// A word had a character that isn't in the vocabulary
    Character,
}

impl Display for DatasetError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Empty => "there are no words to learn from",
            Self::Character => "a word has a character that isn't in the vocabulary",
        })
    }
}

impl Error for DatasetError {}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;

    #[test]
    fn samples() {
        let words = ["emma", "a"];
        let dataset = Dataset::new(&words, &Vocabulary::new(&words)).unwrap();
        let Batch { xb, yb } = dataset.all();

        // a = 1, e = 2, m = 3
        assert_eq!(
            xb,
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
            yb,
            Tensor::from([2.0, 3.0, 3.0, 1.0, 0.0, 1.0, 0.0]),
            "each row is followed by the next character, or the word's end"
        );
    }

    #[test]
    fn random() {
        let words = ["a"];
        let dataset = Dataset::new(&words, &Vocabulary::new(&words)).unwrap();
        let Batch { xb, yb } = dataset.random(32, &mut SmallRng::seed_from_u64(1));

        assert_eq!(xb.shape(), [32, 3], "a batch has as many rows as asked for");
        assert_eq!(yb.shape(), [32], "each row has a character that follows");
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
