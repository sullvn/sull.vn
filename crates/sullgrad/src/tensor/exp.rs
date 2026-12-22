use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Tensor {
    /// `e` raised to the power of each element, as [`f32::exp`] gives
    pub(crate) fn exp(&self) -> Self {
        let result = self.data().exp();
        let op = Op::Exp(ExpOp {
            operand: self.clone(),
        });

        Self::new(result, op)
    }
}

#[derive(Debug)]
pub(super) struct ExpOp {
    operand: Tensor,
}

impl Operation for ExpOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
    }

    ///
    /// Gradient for the exponential.
    ///
    /// Follows from:
    ///
    /// ```text
    /// f(x)  = exp(x)
    /// df/dx = exp(x)
    /// ```
    ///
    /// By the chain rule, the operand's gradient is
    /// `grad * exp(x)`, which is `grad` times the
    /// result.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        Ok((Some((grad * result)?), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp() {
        let x = Tensor::from([0.0, 1.0]);

        assert_eq!(
            x.exp(),
            Tensor::from([1.0, 1.0_f32.exp()]),
            "each element is e raised to its power"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from([0.0, 1.0]);
        let loss = x.exp().sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([1.0, 1.0_f32.exp()]),
            "the exponential changes as fast as its own value"
        );
    }
}
