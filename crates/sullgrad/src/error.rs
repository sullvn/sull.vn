/// A tensor operation couldn't be carried out
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum TensorError {
    /// A tensor's shape didn't fit the operation
    Shape,

    /// An index pointed past the end of an axis
    Index,
}
