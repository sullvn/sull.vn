use std::ops::Add;

use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Add<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn add(self, rhs: &Tensor) -> Self::Output {
        let result = (self.data() + rhs.data())?;
        let op = Op::Add(AddOp {
            left: self.clone(),
            right: rhs.clone(),
        });

        Ok(Tensor::new(result, op))
    }
}

#[derive(Debug)]
pub(super) struct AddOp {
    left: Tensor,
    right: Tensor,
}

impl Operation for AddOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.left), Some(&self.right))
    }

    ///
    /// Gradient for addition.
    ///
    /// Follows from:
    ///
    /// ```text
    /// f(l, r) = l + r
    /// ∂f/∂l   = 1
    /// ∂f/∂r   = 1
    /// ```
    ///
    /// By the chain rule, each operand's gradient is
    /// `grad * 1`, so the gradient passes through
    /// unchanged.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        Ok((Some(grad.clone()), Some(grad.clone())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() {
        let left = Tensor::from([1.0, 2.0]);
        let right = Tensor::from([10.0, 20.0]);

        assert_eq!(
            &left + &right,
            Ok(Tensor::from([11.0, 22.0])),
            "each element is the sum of the elements at its position"
        );
    }

    #[test]
    fn gradient() {
        let left = Tensor::from([1.0, 2.0]);
        let right = Tensor::from([10.0, 20.0]);
        let weights = Tensor::from([7.0, 8.0]);
        let sum = (&left + &right).unwrap();
        let loss = (&sum * &weights).unwrap().sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *left.grad(),
            math::Tensor::from([7.0, 8.0]),
            "raising a left element raises the sum by as much"
        );
        assert_eq!(
            *right.grad(),
            math::Tensor::from([7.0, 8.0]),
            "raising a right element raises the sum by as much"
        );
    }

    #[test]
    fn broadcast_gradient() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let row = Tensor::from([10.0, 20.0, 30.0]);
        let column = Tensor::from([[10.0], [20.0]]);
        let loss = (&(&x + &row).unwrap() + &column).unwrap().sum(0).sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *row.grad(),
            math::Tensor::from([2.0; 3]),
            "each element of the row is used by 2 rows"
        );
        assert_eq!(
            *column.grad(),
            math::Tensor::from([[3.0]; 2]),
            "each element of the column is used by 3 columns"
        );
    }
}
