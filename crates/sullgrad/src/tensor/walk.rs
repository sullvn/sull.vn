use std::collections::HashSet;

use super::Tensor;

enum Visit {
    Enter(Tensor),
    Exit(Tensor),
}

impl Tensor {
    ///
    /// This tensor and everything it was computed from,
    /// with results before their operands.
    ///
    /// Backpropagation needs this order. A tensor can
    /// be used more than once, and its gradient is only
    /// complete after every result that used it has
    /// added its part.
    ///
    /// Here `y` is used once. But `x` is used by both
    /// `a` and `b`, so it has to wait for both, and
    /// still comes up only once:
    ///
    /// ```text
    /// c = b + y        c
    ///                 / \
    /// b = a * x      b   y
    ///               / \
    /// a = -x       a   |
    ///               \ /
    /// x              x
    ///
    /// c.walk()      c, b, a, x, y
    /// ```
    ///
    pub(super) fn walk(&self) -> impl Iterator<Item = Self> {
        let mut seen = HashSet::new();
        let mut order = Vec::new();
        let mut stack = vec![Visit::Enter(self.clone())];

        while let Some(visit) = stack.pop() {
            match visit {
                Visit::Enter(tensor) => {
                    if seen.insert(tensor.id()) {
                        stack.push(Visit::Exit(tensor.clone()));

                        let (left, right) = tensor.operands();
                        let operands = left.into_iter().chain(right).cloned();
                        stack.extend(operands.map(Visit::Enter));
                    }
                }
                Visit::Exit(tensor) => order.push(tensor),
            }
        }

        order.into_iter().rev()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walk() {
        let x = Tensor::from(5.0);
        let a = -&x;
        let b = -&a;
        let order: Vec<_> = b.walk().collect();

        assert_eq!(order, [b, a, x], "walk visits results before operands");
    }

    #[test]
    fn shared_operand() {
        let x = Tensor::from(5.0);
        let a = -&x;
        let b = (&a * &x).unwrap();
        let order: Vec<_> = b.walk().collect();

        assert_eq!(
            order,
            [b, a, x],
            "walk visits a tensor used twice once, after both results"
        );
    }
}
