use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// Backpropagation, as `loss.backward()` is in
    /// `PyTorch`.
    ///
    /// Computes the gradient of this tensor with respect
    /// to every tensor it was computed from.
    ///
    /// # Warnings
    ///
    /// Run the forward pass again before each call, as it
    /// makes new tensors with gradients of zeros. Old
    /// tensors keep their gradient, which would be counted
    /// twice in another backward pass. This is incorrect.
    ///
    /// # Errors
    ///
    /// [`TensorError::Shape`] if the tensor isn't a
    /// single number without axes. For a single-number
    /// `loss`, `dloss/dx` is one number per element of
    /// `x`, so gradients have the same shape as their
    /// data.
    ///
    pub fn backward(&self) -> Result<(), TensorError> {
        if !self.data().shape().is_empty() {
            return Err(TensorError::Shape);
        }

        self.seed_grad();
        for tensor in self.walk() {
            tensor.propagate_grad()?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backward() {
        let x = Tensor::from(5.0);
        let a = -&x;
        let b = -&a;
        b.backward().unwrap();

        assert_eq!(
            b.grad(),
            Tensor::from(1.0),
            "a tensor's gradient with respect to itself is one"
        );
        assert_eq!(a.grad(), Tensor::from(-1.0), "backward reaches the operand");
        assert_eq!(
            x.grad(),
            Tensor::from(1.0),
            "backward chains gradients through steps"
        );
    }

    #[test]
    fn not_a_single_number() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.backward(),
            Err(TensorError::Shape),
            "backward rejects a tensor with axes"
        );
    }
}
