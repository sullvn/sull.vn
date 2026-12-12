use super::Tensor;

impl Tensor {
    ///
    /// A tensor of the given shape, with each element
    /// from `f`.
    ///
    /// Works like [`std::array::from_fn`]. `f` is called
    /// with each element's index, counting row by row:
    ///
    /// ```text
    /// Tensor::from_fn([2, 3], f)  f(0) f(1) f(2)
    ///                             f(3) f(4) f(5)
    /// ```
    ///
    /// A shape with no axes is a single number, as
    /// `Tensor::from(7.0)` is. A tensor with no elements
    /// has an axis of length 0.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(super) fn from_fn<const N: usize>(shape: [usize; N], f: impl FnMut(usize) -> f32) -> Self {
        let elements_n: usize = shape.iter().product();
        let data = (0..elements_n).map(f).collect();

        Self {
            data,
            shape: shape.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix() {
        let values = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0];

        assert_eq!(
            Tensor::from_fn([2, 3], |i| values[i]),
            Tensor::from([[10.0, 20.0, 30.0], [40.0, 50.0, 60.0]]),
            "elements are asked for row by row"
        );
    }

    #[test]
    fn scalar() {
        assert_eq!(
            Tensor::from_fn([], |_| 7.0),
            Tensor::from(7.0),
            "a shape without axes holds one element"
        );
    }

    #[test]
    fn empty() {
        assert_eq!(
            Tensor::from_fn([0, 3], |_| 7.0),
            Tensor::from([[0.0; 3]; 0]),
            "an axis of length 0 leaves no elements to ask for"
        );
    }
}
