use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl<T: Into<math::Tensor>> From<T> for Tensor {
    fn from(data: T) -> Self {
        let data: math::Tensor = data.into();
        Self::new(data, Op::Lit(LitOp))
    }
}

///
/// Makes a tensor directly from literals.
///
/// It has no operands, so a backward pass ends here.
///
#[derive(Debug)]
pub(super) struct LitOp;

impl Operation for LitOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (None, None)
    }

    fn gradient(
        &self,
        _grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        Ok((None, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.grad(),
            Tensor::from([0.0, 0.0]),
            "a tensor starts with a gradient of zero"
        );
    }
}
