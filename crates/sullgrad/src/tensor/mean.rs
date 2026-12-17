use num_traits::AsPrimitive;

use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Tensor {
    /// The mean of every element, as `x.mean()` gives in `PyTorch`
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn mean(&self) -> Self {
        let op = MeanOp {
            operand: self.clone(),
        };

        Self::from_op(self.data().mean(), op)
    }
}

#[derive(Debug)]
struct MeanOp {
    operand: Tensor,
}

impl Op for MeanOp {
    fn operands(&self) -> (&Tensor, Option<&Tensor>) {
        (&self.operand, None)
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
    ) -> Result<(math::Tensor, Option<math::Tensor>), TensorError> {
        let operand = self.operand.data();
        let elements_n: usize = operand.shape().iter().product();
        let n: f32 = elements_n.as_();
        let element_grad = (grad / &math::Tensor::from(n))?;

        Ok(((&operand.zeros_like() + &element_grad)?, None))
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
