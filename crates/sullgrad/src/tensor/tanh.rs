use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Tensor {
    /// The hyperbolic tangent of each element, as [`f32::tanh`] gives
    #[must_use]
    pub fn tanh(&self) -> Self {
        let result = self.data().tanh();
        let op = Op::Tanh(TanhOp {
            operand: self.clone(),
        });

        Self::new(result, op)
    }
}

#[derive(Debug)]
pub(super) struct TanhOp {
    operand: Tensor,
}

impl Operation for TanhOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
    }

    ///
    /// Gradient for the hyperbolic tangent.
    ///
    /// Follows from:
    ///
    /// ```text
    /// f(x)  = tanh(x)
    /// df/dx = 1 - tanh(x)^2
    /// ```
    ///
    /// By the chain rule, the operand's gradient is
    /// `grad * (1 - tanh(x)^2)`, where `tanh(x)` is the
    /// result.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        let squared = (result * result)?;

        // `1` goes on the right, as only the right operand broadcasts
        let slope = (&-&squared + &math::Tensor::from(1.0))?;

        Ok((Some((grad * &slope)?), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tanh() {
        let x = Tensor::from([0.0, 1.0]);

        assert_eq!(
            x.tanh(),
            Tensor::from([0.0, 1.0_f32.tanh()]),
            "each element is its hyperbolic tangent"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from([0.0, 1.0]);
        let weights = Tensor::from([7.0, 8.0]);
        let loss = (&x.tanh() * &weights).unwrap().sum(0);
        loss.backward().unwrap();

        let h = 1.0_f32.tanh();
        let squared = h * h;

        assert_eq!(
            *x.grad(),
            math::Tensor::from([7.0, 8.0 * (1.0 - squared)]),
            "the further the operand is from 0, the slower its hyperbolic tangent changes"
        );
    }
}
