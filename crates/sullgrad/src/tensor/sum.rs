use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math::{self, Axis};

impl Tensor {
    /// The sum of the elements along an axis
    pub(crate) fn sum(&self, axis: impl Into<Axis>) -> Self {
        let axis = axis.into();
        let result = self.data().sum(axis);
        let op = Op::Sum(SumOp {
            operand: self.clone(),
            axis,
        });

        Self::new(result, op)
    }
}

#[derive(Debug)]
pub(super) struct SumOp {
    operand: Tensor,
    axis: Axis,
}

impl Operation for SumOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
    }

    ///
    /// Gradient for the sum along an axis.
    ///
    /// Follows from, for each element of a sum:
    ///
    /// ```text
    /// f(x)   = x1 + x2 + ... + xn
    /// df/dxi = 1
    /// ```
    ///
    /// By the chain rule, the gradient of every element
    /// is the `grad` of the sum it went into.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        let operand = self.operand.data();

        //
        // Copy each sum's gradient to the elements that
        // went into it.
        //
        // Here, raising an element of the first row
        // raises the loss 7 times as much, and in the
        // second row 8 times as much:
        //
        //     s = x.sum(1)
        //     loss = 7 * s0 + 8 * s1
        //
        //     grad           7 8      [2]
        //
        //     aligned_grad   7        [2, 1]
        //                    8
        //
        //     gradient       7 7 7    [2, 3]
        //                    8 8 8
        //
        // Broadcasting does the copying, but only along
        // an axis of length 1. Hence, creating
        // `aligned_grad` with an additional axis.
        //
        let lengths = operand.shape().iter().enumerate();
        let aligned_shape: Box<[usize]> = lengths
            .map(|(index, &n)| if index == self.axis.index { 1 } else { n })
            .collect();
        let aligned_grad = grad.clone().into_shape(aligned_shape)?;

        Ok((Some((&operand.zeros_like() + &aligned_grad)?), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Keep;

    #[test]
    fn sum() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            x.sum(1),
            Tensor::from([6.0, 15.0]),
            "each element is the sum of a row"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let loss = x.sum(1).mean();
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[0.5; 3]; 2]),
            "each element moves the mean of 2 sums by half as much"
        );
    }

    #[test]
    fn gradient_per_row() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let weights = Tensor::from([7.0, 8.0]);
        let loss = (&x.sum(1) * &weights).unwrap().sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[7.0; 3], [8.0; 3]]),
            "each element gets the gradient of its own row's sum"
        );
    }

    #[test]
    fn keep_gradient() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let loss = x.sum(1.keep()).mean();
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[0.5; 3]; 2]),
            "keeping the axis doesn't change the gradient"
        );
    }
}
