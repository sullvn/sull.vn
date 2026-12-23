use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// Adds `other` to this tensor, as `x.data += other`
    /// does in `PyTorch`.
    ///
    /// Replaces this tensor with a new one, which has no
    /// history and a gradient of zeros. Clones keep the
    /// old values, so a result computed from them can
    /// still run its backward pass.
    ///
    /// The standard [`AddAssign`](std::ops::AddAssign)
    /// (`+=`) can't be implemented, as we need to return
    /// an error if the shapes don't fit.
    ///
    /// # Errors
    ///
    /// [`TensorError::Shape`] if the shape of `other`
    /// doesn't fit this tensor's. This tensor is left
    /// unchanged.
    ///
    pub fn try_add_assign(&mut self, other: &Self) -> Result<(), TensorError> {
        let sum = (self.data() + other.data())?;
        *self = Self::from(sum);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descends() {
        let mut x = Tensor::from([3.0, -1.0]);
        let loss = (&x * &x).unwrap().mean();
        loss.backward().unwrap();
        x.try_add_assign(&(-0.5 * x.grad())).unwrap();

        assert_eq!(
            x,
            Tensor::from([1.5, -0.5]),
            "x moves against its gradient, [3, -1]"
        );
        assert_eq!(
            x.grad(),
            Tensor::from([0.0, 0.0]),
            "the gradient starts over at zeros"
        );
    }

    #[test]
    fn earlier_result() {
        let mut x = Tensor::from([3.0, -1.0]);
        let before = x.clone();
        let loss = (&x * &x).unwrap().mean();

        x.try_add_assign(&Tensor::from(100.0)).unwrap();
        loss.backward().unwrap();

        assert_eq!(
            before.grad(),
            Tensor::from([3.0, -1.0]),
            "a backward pass uses the values its result was computed from"
        );
    }

    #[test]
    fn mismatch() {
        let mut x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.try_add_assign(&Tensor::from([1.0, 2.0, 3.0])),
            Err(TensorError::Shape),
            "try_add_assign rejects a shape that doesn't fit"
        );
        assert_eq!(x, Tensor::from([1.0, 2.0]), "the tensor is unchanged");
    }
}
