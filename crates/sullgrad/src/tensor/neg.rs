use std::ops::Neg;

use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Neg for &Tensor {
    type Output = Tensor;

    /// Negation of every element of the tensor
    fn neg(self) -> Self::Output {
        let op = NegOp {
            operand: self.clone(),
        };

        Tensor::from_op(-self.data(), op)
    }
}

#[derive(Debug)]
struct NegOp {
    operand: Tensor,
}

impl Op for NegOp {
    fn operands(&self) -> (&Tensor, Option<&Tensor>) {
        (&self.operand, None)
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
    ) -> Result<(math::Tensor, Option<math::Tensor>), TensorError> {
        Ok((-grad, None))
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
