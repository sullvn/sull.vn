use std::ops::Neg;

use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Neg for &Tensor {
    type Output = Tensor;

    /// Negation of every element of the tensor
    fn neg(self) -> Self::Output {
        let result = -self.data();
        let op = Op::Neg(NegOp {
            operand: self.clone(),
        });

        Tensor::new(result, op)
    }
}

#[derive(Debug)]
pub(super) struct NegOp {
    operand: Tensor,
}

impl Operation for NegOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
    }

    ///
    /// Gradient for negation.
    ///
    /// Follows from:
    ///
    /// ```text
    /// f(x)  = -x
    /// df/dx = -1
    /// ```
    ///
    /// By the chain rule, the operand's gradient is
    /// `grad * -1`.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        Ok((Some(-grad), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neg() {
        let x = Tensor::from([1.0, -2.0]);

        assert_eq!(
            -&x,
            Tensor::from([-1.0, 2.0]),
            "each element changes its sign"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from(2.0);
        let loss = -&x;
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from(-1.0),
            "raising the operand lowers its negation by as much"
        );
    }
}
