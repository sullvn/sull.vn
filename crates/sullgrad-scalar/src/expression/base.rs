use std::cell::Cell;
use std::ops::Deref;
use std::rc::Rc;

use super::Expr;

#[derive(Debug)]
struct Node<T: ?Sized> {
    grad: Cell<f64>,
    expr: T,
}

#[derive(Clone, Debug)]
pub(crate) struct Expression(Rc<Node<dyn Expr>>);

impl Expression {
    pub(super) fn propagate(&self) {
        let Self(node) = self;
        node.expr.propagate(node.grad.get());
    }

    pub(crate) fn data(&self) -> f64 {
        let Self(node) = self;
        node.expr.data()
    }

    pub(crate) fn grad(&self) -> f64 {
        let Self(node) = self;
        node.grad.get()
    }

    pub(super) fn add_grad(&self, grad: f64) {
        let Self(node) = self;
        node.grad.set(node.grad.get() + grad);
    }

    ///
    /// Seeds a backward pass.
    ///
    /// An expression's gradient with respect to itself
    /// is `1`.
    ///
    pub(super) fn seed_grad(&self) {
        let Self(node) = self;
        node.grad.set(1.0);
    }

    pub(super) fn id(&self) -> usize {
        let Self(node) = self;
        Rc::as_ptr(node).addr()
    }
}

impl Deref for Expression {
    type Target = dyn Expr;

    fn deref(&self) -> &Self::Target {
        let Self(node) = self;
        &node.expr
    }
}

impl<T: Expr + 'static> From<T> for Expression {
    fn from(expr: T) -> Self {
        let grad = Cell::new(0.0);

        Self(Rc::new(Node { grad, expr }))
    }
}

impl From<&Self> for Expression {
    fn from(expression: &Self) -> Self {
        expression.clone()
    }
}
