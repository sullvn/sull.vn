//! Errors from tensor operations

/// A tensor operation couldn't be carried out
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum TensorError {
    /// Two tensors' shapes didn't fit the operation
    Shape,
}
