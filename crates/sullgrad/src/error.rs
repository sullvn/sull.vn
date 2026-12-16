use std::error::Error;
use std::fmt::{Display, Formatter, Result};

/// A tensor operation couldn't be carried out
#[derive(Debug, PartialEq, Eq)]
pub enum TensorError {
    /// A tensor's shape didn't fit the operation
    Shape,

    /// An index pointed past the end of an axis
    Index,
}

impl Display for TensorError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Self::Shape => "a tensor's shape doesn't fit the operation",
            Self::Index => "an index doesn't name a valid position along the axis",
        })
    }
}

impl Error for TensorError {}
