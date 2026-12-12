use std::ops::Add;

use super::Tensor;
use super::axis::Axis;

impl Tensor {
    /// The sum of the elements along an axis
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn sum(&self, axis: impl Into<Axis>) -> Self {
        self.fold(axis, 0.0, f32::add)
    }
}

#[cfg(test)]
mod tests {
    use super::super::axis::Keepdim;
    use super::*;

    #[test]
    fn sum() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            x.sum(1),
            Tensor::from([6.0, 15.0]),
            "each element is the sum of a row"
        );
    }

    #[test]
    fn keepdim() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            x.sum(1.keepdim()),
            Tensor::from([[6.0], [15.0]]),
            "each row is left holding its sum"
        );
    }
}
