use std::fmt::Debug;

use super::Tensor;
use crate::error::TensorError;
use crate::math;

///
/// An operation on tensors.
///
/// Operations are explicitly stored for use during
/// backpropagation.
///
/// By the chain rule, each `Op` only needs to know its
/// own derivative.
///
pub(super) trait Op: Debug {
    fn operands(&self) -> (&Tensor, Option<&Tensor>);

    ///
    /// Compute the gradient through the operation.
    ///
    /// `grad` is the gradient of `result`, the tensor
    /// the operation computed. Gives the gradient of
    /// each operand.
    ///
    #[expect(dead_code, reason = "wip")]
    fn gradient(
        &self,
        grad: &math::Tensor,
        result: &math::Tensor,
    ) -> Result<(math::Tensor, Option<math::Tensor>), TensorError>;
}
