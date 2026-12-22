use std::ops::Deref;

use super::Tensor;
use super::add::AddOp;
use super::exp::ExpOp;
use super::get::GetOp;
use super::into_shape::IntoShapeOp;
use super::lit::LitOp;
use super::ln::LnOp;
use super::matmul::MatmulOp;
use super::max::MaxOp;
use super::mean::MeanOp;
use super::mul::MulOp;
use super::neg::NegOp;
use super::sum::SumOp;
use super::tanh::TanhOp;
use crate::error::TensorError;
use crate::math;

///
/// Any [`Operation`], as stored in the tensor it made.
///
/// Operations are explicitly stored for use during
/// backpropagation. An enum stores them inside the
/// tensor, without a heap allocation of their own.
///
#[derive(Debug)]
pub(super) enum Op {
    Add(AddOp),
    Exp(ExpOp),
    Get(GetOp),
    IntoShape(IntoShapeOp),
    Lit(LitOp),
    Ln(LnOp),
    Matmul(MatmulOp),
    Max(MaxOp),
    Mean(MeanOp),
    Mul(MulOp),
    Neg(NegOp),
    Sum(SumOp),
    Tanh(TanhOp),
}

///
/// An operation on tensors.
///
/// By the chain rule, each one only needs to know its
/// own derivative.
///
pub(super) trait Operation {
    /// The tensors that get a gradient from this operation
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>);

    ///
    /// Compute the gradient through the operation.
    ///
    /// `grad` is the gradient of `result`, the tensor
    /// the operation computed. Gives the gradient of
    /// each operand.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError>;
}

impl Deref for Op {
    type Target = dyn Operation;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Add(op) => op,
            Self::Exp(op) => op,
            Self::Get(op) => op,
            Self::IntoShape(op) => op,
            Self::Lit(op) => op,
            Self::Ln(op) => op,
            Self::Matmul(op) => op,
            Self::Max(op) => op,
            Self::Mean(op) => op,
            Self::Mul(op) => op,
            Self::Neg(op) => op,
            Self::Sum(op) => op,
            Self::Tanh(op) => op,
        }
    }
}
