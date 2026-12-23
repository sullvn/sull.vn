use std::ops::Mul;

use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Mul<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn mul(self, rhs: &Tensor) -> Self::Output {
        let result = (self.data() * rhs.data())?;
        let op = Op::Mul(MulOp {
            left: self.clone(),
            right: rhs.clone(),
        });

        Ok(Tensor::new(result, op))
    }
}

impl Mul<Tensor> for f32 {
    type Output = Tensor;

    fn mul(self, rhs: Tensor) -> Self::Output {
        let result = rhs.data().map(|x| self * x);
        let op = Op::Mul(MulOp {
            left: rhs,
            right: Tensor::from(self),
        });

        Tensor::new(result, op)
    }
}

#[derive(Debug)]
pub(super) struct MulOp {
    left: Tensor,
    right: Tensor,
}

impl Operation for MulOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.left), Some(&self.right))
    }

    ///
    /// Gradient for multiplication.
    ///
    /// Follows from:
    ///
    /// ```text
    /// f(l, r) = l * r
    /// ∂f/∂l   = r
    /// ∂f/∂r   = l
    /// ```
    ///
    /// By the chain rule, each operand's gradient is
    /// `grad` times the other operand.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        let left_grad = (grad * self.right.data())?;
        let right_grad = (grad * self.left.data())?;

        Ok((Some(left_grad), Some(right_grad)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul() {
        let left = Tensor::from([1.0, 2.0]);
        let right = Tensor::from([10.0, 20.0]);

        assert_eq!(
            &left * &right,
            Ok(Tensor::from([10.0, 40.0])),
            "each element is the product of the elements at its position"
        );
    }

    #[test]
    fn gradient() {
        let left = Tensor::from([1.0, 2.0]);
        let right = Tensor::from([10.0, 20.0]);
        let loss = (&left * &right).unwrap().sum(0);
        loss.backward().unwrap();

        assert_eq!(
            left.grad(),
            Tensor::from([10.0, 20.0]),
            "raising a left element raises the product by the right one"
        );
        assert_eq!(
            right.grad(),
            Tensor::from([1.0, 2.0]),
            "raising a right element raises the product by the left one"
        );
    }

    #[test]
    fn shared_operand() {
        let x = Tensor::from(3.0);
        let loss = (&x * &x).unwrap();
        loss.backward().unwrap();

        assert_eq!(
            x.grad(),
            Tensor::from(6.0),
            "a tensor used twice adds up both gradients"
        );
    }

    #[test]
    fn scale() {
        let x = Tensor::from([1.0, 2.0]);
        let scaled = 3.0 * x.clone();
        scaled.sum(0).backward().unwrap();

        assert_eq!(
            scaled,
            Tensor::from([3.0, 6.0]),
            "each element is multiplied by the number"
        );
        assert_eq!(
            x.grad(),
            Tensor::from([3.0, 3.0]),
            "raising an element raises its product by the number"
        );
    }
}
