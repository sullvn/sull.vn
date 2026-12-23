use std::error::Error;
use std::fmt::{Display, Formatter, Result};

/// A tensor operation couldn't be carried out
#[derive(Debug, PartialEq, Eq)]
pub enum TensorError {
    /// A tensor's shape didn't fit the operation
    Shape,

    /// An index pointed past the end of an axis
    Index,

    ///
    /// Elements couldn't be used as probabilities, as some
    /// were negative, infinite or NaN, or all were zero
    ///
    Probability,
}

impl Display for TensorError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Self::Shape => "a tensor's shape doesn't fit the operation",
            Self::Index => "an index doesn't name a valid position along the axis",
            Self::Probability => "the elements can't be used as probabilities",
        })
    }
}

impl Error for TensorError {}
