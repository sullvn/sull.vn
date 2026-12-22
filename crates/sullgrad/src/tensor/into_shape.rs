use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Tensor {
    ///
    /// This tensor's elements in the same order under a
    /// new shape, as `x.view(shape)` gives in `PyTorch`.
    ///
    /// # Errors
    ///
    /// [`TensorError::Shape`] if the new shape holds a
    /// different number of elements.
    ///
    pub fn into_shape(self, shape: impl Into<Box<[usize]>>) -> Result<Self, TensorError> {
        let reshaped = self.data().clone().into_shape(shape)?;
        let op = Op::IntoShape(IntoShapeOp { operand: self });

        Ok(Self::new(reshaped, op))
    }
}

#[derive(Debug)]
pub(super) struct IntoShapeOp {
    operand: Tensor,
}

impl Operation for IntoShapeOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
    }

    ///
    /// Gradient for reshaping.
    ///
    /// Reshaping changes no values and no order, so each
    /// element's gradient is unchanged. The operand's
    /// gradient is `grad` in the operand's shape, as each
    /// gradient lines up with its tensor's elements.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        let operand_grad = grad.clone().into_shape(self.operand.shape())?;

        Ok((Some(operand_grad), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_shape() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            x.into_shape([3, 2]),
            Ok(Tensor::from([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]])),
            "the elements keep their order under the new shape"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let weights = Tensor::from([5.0, 6.0, 7.0, 8.0]);
        let flat = x.clone().into_shape([4]).unwrap();
        let loss = (&flat * &weights).unwrap().sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[5.0, 6.0], [7.0, 8.0]]),
            "each element keeps its gradient, in the operand's shape"
        );
    }
}
