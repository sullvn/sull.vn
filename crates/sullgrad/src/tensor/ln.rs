use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Tensor {
    /// The natural logarithm of each element, as [`f32::ln`] gives
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn ln(&self) -> Self {
        let op = LnOp {
            operand: self.clone(),
        };

        Self::from_op(self.data().ln(), op)
    }
}

#[derive(Debug)]
struct LnOp {
    operand: Tensor,
}

impl Op for LnOp {
    fn operands(&self) -> (&Tensor, Option<&Tensor>) {
        (&self.operand, None)
    }

    ///
    /// Gradient for the natural logarithm.
    ///
    /// Follows from:
    ///
    /// ```text
    /// f(x)  = ln(x)
    /// df/dx = 1 / x
    /// ```
    ///
    /// By the chain rule, the operand's gradient is
    /// `grad / x`.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(math::Tensor, Option<math::Tensor>), TensorError> {
        Ok(((grad / self.operand.data())?, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ln() {
        let x = Tensor::from([1.0, 4.0]);

        assert_eq!(
            x.ln(),
            Tensor::from([0.0, 4.0_f32.ln()]),
            "each element is its natural logarithm"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from([0.5, 4.0]);
        let loss = x.ln().sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([2.0, 0.25]),
            "the smaller the operand, the faster its logarithm changes"
        );
    }
}
