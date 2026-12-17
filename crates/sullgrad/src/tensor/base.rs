use std::cell::{Ref, RefCell};
use std::rc::Rc;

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
}

impl Tensor {
    ///
    /// The gradient found by backward passes, as `x.grad`
    /// gives in `PyTorch`.
    ///
    /// Zeros until a backward pass reaches this tensor,
    /// where `PyTorch` gives `None`.
    ///
    #[must_use]
    pub fn grad(&self) -> Ref<'_, math::Tensor> {
        let Self(tensor) = self;
        tensor.grad.borrow()
    }

    fn data(&self) -> &math::Tensor {
        let Self(tensor) = self;
        &tensor.data
    }

    fn new(data: math::Tensor) -> Self {
        let grad = RefCell::new(data.zeros_like());
        Self(Rc::new(TensorImpl { data, grad }))
    }
}

impl<T: Into<math::Tensor>> From<T> for Tensor {
    fn from(data: T) -> Self {
        Self::new(data.into())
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
