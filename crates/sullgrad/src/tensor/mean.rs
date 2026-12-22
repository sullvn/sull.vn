use num_traits::AsPrimitive;

use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Tensor {
    /// The mean of every element, as `x.mean()` gives in `PyTorch`
    pub(crate) fn mean(&self) -> Self {
        let result = self.data().mean();
        let op = Op::Mean(MeanOp {
            operand: self.clone(),
        });

        Self::new(result, op)
    }
}

#[derive(Debug)]
pub(super) struct MeanOp {
    operand: Tensor,
}

impl Operation for MeanOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
    }

    ///
    /// Gradient for the mean.
    ///
    /// Follows from, for each of the `n` elements:
    ///
    /// ```text
    /// f(x)   = (x1 + x2 + ... + xn) / n
    /// df/dxi = 1 / n
    /// ```
    ///
    /// By the chain rule, the gradient of every element
    /// is `grad * 1 / n`.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        let operand = self.operand.data();
        let elements_n: usize = operand.shape().iter().product();
        let n: f32 = elements_n.as_();
        let element_grad = (grad / &math::Tensor::from(n))?;

        Ok((Some((&operand.zeros_like() + &element_grad)?), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean() {
        let x = Tensor::from([1.0, 2.0, 6.0]);

        assert_eq!(
            x.mean(),
            Tensor::from(3.0),
            "the mean of a vector is a single number"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from([[1.0, 2.0], [3.0, 6.0]]);
        let loss = -&x.mean();
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[-0.25; 2]; 2]),
            "each of the 4 elements moves the mean by a quarter as much"
        );
    }
}
