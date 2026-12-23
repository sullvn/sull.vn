use rand::Rng;

use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// A random index into each row, where an element
    /// twice as large is twice as likely, as
    /// `torch.multinomial(x, 1)` gives in `PyTorch`.
    ///
    /// A row runs along the last axis, which drops out of
    /// the shape. A backward pass doesn't go through the
    /// result, as an index has no slope.
    ///
    /// # Errors
    ///
    /// - [`TensorError::Shape`] if the tensor has no axes.
    ///
    /// - [`TensorError::Probability`] if a row has nothing
    ///   to pick, or holds a negative number or NaN.
    ///
    pub fn multinomial(&self, rng: &mut impl Rng) -> Result<Self, TensorError> {
        self.data().multinomial(rng).map(Self::from)
    }
}
