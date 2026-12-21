use std::cell::{Ref, RefCell};
use std::rc::Rc;

use super::Op;
use crate::error::TensorError;
use crate::math;

///
/// A tensor that has a gradient, as `torch.Tensor`
/// does in `PyTorch`.
///
/// The gradient has the same shape as the tensor. Each
/// of its elements says how fast the loss changes as
/// the tensor's element at that position grows:
///
/// ```text
/// x         2   3
/// x.grad()  4  -1
/// ```
///
#[derive(Clone, Debug)]
pub struct Tensor(Rc<TensorImpl>);

/// What the clones of a [`Tensor`] share
#[derive(Debug)]
struct TensorImpl {
    ///
    /// The tensor's values.
    ///
    /// A backward pass only reads them, so shared
    /// borrows are enough.
    ///
    data: math::Tensor,

    ///
    /// The tensor's gradient.
    ///
    /// A backward pass writes it while other clones of
    /// the tensor are alive. An `Rc` can't lend it
    /// mutably then, so the `RefCell` does.
    ///
    grad: RefCell<math::Tensor>,

    /// `None` for a tensor made directly from numbers
    op: Option<Box<dyn Op>>,
}

impl Tensor {
    /// The length of each axis, as `x.shape` gives in `PyTorch`
    #[must_use]
    pub fn shape(&self) -> &[usize] {
        self.data().shape()
    }

    ///
    /// The gradient found by backward passes, as `x.grad`
    /// gives in `PyTorch`.
    ///
    /// Zeros until a backward pass reaches this tensor,
    /// where `PyTorch` gives `None`.
    ///
    /// Drop the borrow before the next backward pass,
    /// which panics if it can't write the gradient.
    ///
    pub(crate) fn grad(&self) -> Ref<'_, math::Tensor> {
        let Self(tensor) = self;
        tensor.grad.borrow()
    }

    pub(crate) fn data(&self) -> &math::Tensor {
        let Self(tensor) = self;
        &tensor.data
    }

    pub(super) fn from_op(data: math::Tensor, op: impl Op + 'static) -> Self {
        Self::new(data, Some(Box::new(op)))
    }

    pub(super) fn operands(&self) -> impl Iterator<Item = &Self> {
        let Self(tensor) = self;
        let operands = tensor.op.as_ref().map(|op| op.operands());
        let (operand, other) = operands.unzip();

        operand.into_iter().chain(other.flatten())
    }

    /// Adds this tensor's contribution to the gradients of its operands
    pub(super) fn propagate_grad(&self) -> Result<(), TensorError> {
        let Self(tensor) = self;
        let Some(op) = &tensor.op else {
            return Ok(());
        };

        let (operand, other) = op.operands();
        let (grad, other_grad) = op.gradient(&self.grad(), self.data())?;

        operand.add_grad(grad)?;
        if let (Some(other), Some(other_grad)) = (other, other_grad) {
            other.add_grad(other_grad)?;
        }

        Ok(())
    }

    ///
    /// Seeds the gradients for backpropagation.
    ///
    /// A tensor's gradient with respect to itself is `1`.
    ///
    pub(super) fn seed_grad(&self) {
        let Self(tensor) = self;
        tensor.grad.replace(math::Tensor::from(1.0));
    }

    pub(super) fn id(&self) -> usize {
        let Self(tensor) = self;
        Rc::as_ptr(tensor).addr()
    }

    fn new(data: math::Tensor, op: Option<Box<dyn Op>>) -> Self {
        let grad = RefCell::new(data.zeros_like());
        Self(Rc::new(TensorImpl { data, grad, op }))
    }

    fn add_grad(&self, grad: math::Tensor) -> Result<(), TensorError> {
        let Self(tensor) = self;

        //
        // Sum `grad` down to this tensor's shape, in case
        // an operation broadcast this tensor.
        //
        // In `x + b`, each number of the row `b` is added
        // to every row of `x`. So it's used once per row,
        // and its gradient is the sum over those uses:
        //
        //     x         [2, 3]
        //     b         [3]
        //     loss      (x + b).sum()
        //
        //     grad      1 1 1    [2, 3]
        //               1 1 1
        //
        //     b.grad()  2 2 2    [3]
        //
        let grad = grad.sum_to_size(self.data().shape());
        let sum = (&*self.grad() + &grad)?;
        tensor.grad.replace(sum);

        Ok(())
    }
}

impl<T: Into<math::Tensor>> From<T> for Tensor {
    fn from(data: T) -> Self {
        Self::new(data.into(), None)
    }
}

impl PartialEq for Tensor {
    fn eq(&self, other: &Self) -> bool {
        self.data() == other.data()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            *x.grad(),
            math::Tensor::from([0.0, 0.0]),
            "a tensor starts with a gradient of zero"
        );
    }
}
