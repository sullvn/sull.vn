use std::cell::RefCell;
use std::ops::Add;
use std::rc::Rc;

use super::Op;
use super::lit::LitOp;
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
/// Clones share references to the same values and
/// gradient.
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
    data: Rc<math::Tensor>,

    ///
    /// The tensor's gradient.
    ///
    /// A backward pass writes it while several references
    /// to the tensor exist. An `Rc` can't lend it
    /// mutably then, so the `RefCell` does.
    ///
    grad: RefCell<Rc<math::Tensor>>,

    op: Op,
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
    /// Later backward passes don't show up in it.
    ///
    #[must_use]
    pub fn grad(&self) -> Self {
        let Self(tensor) = self;
        let grad = Rc::clone(&tensor.grad.borrow());
        Self::new(grad, Op::Lit(LitOp))
    }

    pub(crate) fn data(&self) -> &math::Tensor {
        let Self(tensor) = self;
        &tensor.data
    }

    pub(super) fn operands(&self) -> (Option<&Self>, Option<&Self>) {
        let Self(tensor) = self;
        tensor.op.operands()
    }

    /// Adds this tensor's contribution to the gradients of its operands
    pub(super) fn propagate_grad(&self) -> Result<(), TensorError> {
        let Self(tensor) = self;
        let (left, right) = self.operands();
        let (left_grad, right_grad) = tensor.op.gradient(&tensor.grad.borrow(), self.data())?;

        if let (Some(left), Some(left_grad)) = (left, left_grad) {
            left.add_grad(left_grad)?;
        }
        if let (Some(right), Some(right_grad)) = (right, right_grad) {
            right.add_grad(right_grad)?;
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
        tensor.grad.replace(Rc::new(math::Tensor::from(1.0)));
    }

    pub(super) fn id(&self) -> usize {
        let Self(tensor) = self;
        Rc::as_ptr(tensor).addr()
    }

    pub(super) fn new(data: impl Into<Rc<math::Tensor>>, op: Op) -> Self {
        let data = data.into();
        let grad = RefCell::new(Rc::new(data.zeros_like()));
        Self(Rc::new(TensorImpl { data, grad, op }))
    }

    fn add_grad(&self, grad: math::Tensor) -> Result<(), TensorError> {
        let Self(tensor) = self;

        //
        // Sum `grad` down to this tensor's shape, in case
        // an operation broadcasted this tensor.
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
        let sum = tensor.grad.borrow().add(&grad)?;
        tensor.grad.replace(Rc::new(sum));

        Ok(())
    }
}

impl PartialEq for Tensor {
    fn eq(&self, other: &Self) -> bool {
        self.data() == other.data()
    }
}
