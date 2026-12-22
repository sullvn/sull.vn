use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Tensor {
    /// The natural logarithm of each element, as [`f32::ln`] gives
    pub(crate) fn ln(&self) -> Self {
        let result = self.data().ln();
        let op = Op::Ln(LnOp {
            operand: self.clone(),
        });

        Self::new(result, op)
    }
}

#[derive(Debug)]
pub(super) struct LnOp {
    operand: Tensor,
}

impl Operation for LnOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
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
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        Ok((Some((grad / self.operand.data())?), None))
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
