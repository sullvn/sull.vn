use std::fmt::Debug;

use super::Expression;

#[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
pub(crate) trait Expr: Debug {
    fn propagate(&self, grad: f64);

    fn data(&self) -> f64;
    fn left(&self) -> Option<&Expression>;
    fn right(&self) -> Option<&Expression>;
    fn symbol(&self) -> &'static str;
}
