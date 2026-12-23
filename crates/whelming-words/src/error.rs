use std::error::Error;
use std::fmt::{Display, Formatter};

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
