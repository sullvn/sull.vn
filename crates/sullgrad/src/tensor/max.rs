use super::Tensor;
use super::axis::Axis;

impl Tensor {
    ///
    /// The largest element along an axis, or NaN if the
    /// axis holds one.
    ///
    /// Gives the values alone, as `x.max(1).values` does
    /// in `PyTorch`.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn max(&self, axis: impl Into<Axis>) -> Self {
        self.fold(axis, f32::NEG_INFINITY, maximum)
    }
}

///
/// The larger of two numbers, or NaN if either is.
///
/// Stands in for [`f32::maximum`], which isn't stable.
/// [`f32::max`] drops a NaN.
///
fn maximum(a: f32, b: f32) -> f32 {
    if b > a || b.is_nan() { b } else { a }
}

#[cfg(test)]
mod tests {
    use super::super::axis::Keepdim;
    use super::*;

    #[test]
    fn max() {
        let x = Tensor::from([[1.0, 5.0, 3.0], [6.0, 2.0, 4.0]]);

        assert_eq!(
            x.max(1),
            Tensor::from([5.0, 6.0]),
            "each element is the largest of a row"
        );
    }

    #[test]
    fn keepdim() {
        let x = Tensor::from([[1.0, 5.0, 3.0], [6.0, 2.0, 4.0]]);

        assert_eq!(
            x.max(1.keepdim()),
            Tensor::from([[5.0], [6.0]]),
            "each row is left holding its largest element"
        );
    }

    #[test]
    fn negative() {
        let x = Tensor::from([-3.0, -1.0, -2.0]);

        assert_eq!(
            x.max(0),
            Tensor::from(-1.0),
            "the largest of negative elements is negative"
        );
    }

    #[test]
    fn empty_axis() {
        let x = Tensor::from([[0.0; 2]; 0]);

        assert_eq!(
            x.max(0),
            Tensor::from([f32::NEG_INFINITY, f32::NEG_INFINITY]),
            "the largest of no elements is negative infinity"
        );
    }

    #[test]
    fn nan() {
        let first = Tensor::from([f32::NAN, 1.0]);
        let last = Tensor::from([1.0, f32::NAN]);

        assert!(first.max(0).data[0].is_nan(), "a leading NaN is kept");
        assert!(last.max(0).data[0].is_nan(), "a trailing NaN is kept");
    }
}
