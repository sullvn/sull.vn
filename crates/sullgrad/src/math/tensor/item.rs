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
    pub(crate) fn item(&self) -> Result<f32, TensorError> {
        match *self.data {
            [x] => Ok(x),
            _ => Err(TensorError::Shape),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_element() {
        let tensors = [
            Tensor::from(7.0),
            Tensor::from([7.0]),
            Tensor::from([[7.0]]),
        ];

        for x in tensors {
            assert_eq!(
                x.item(),
                Ok(7.0),
                "one element is the item, under any shape"
            );
        }
    }

    #[test]
    fn other_counts() {
        let tensors = [Tensor::from([1.0, 2.0]), Tensor::from([0.0; 0])];

        for x in tensors {
            assert_eq!(
                x.item(),
                Err(TensorError::Shape),
                "item rejects a tensor of shape {:?}",
                x.shape
            );
        }
    }
}
