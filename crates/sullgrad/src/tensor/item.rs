use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// The number in a tensor that holds exactly one, as
    /// `x.item()` gives in `PyTorch`.
    ///
    /// # Errors
    ///
    /// [`TensorError::Shape`] if it holds any other number
    /// of elements.
    ///
    pub fn item(&self) -> Result<f32, TensorError> {
        self.data().item()
    }
}
