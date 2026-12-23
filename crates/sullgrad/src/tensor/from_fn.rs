use super::Tensor;
use crate::math;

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
    pub fn from_fn(shape: impl Into<Box<[usize]>>, f: impl FnMut(usize) -> f32) -> Self {
        math::Tensor::from_fn(shape, f).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_fn() {
        let mut countdown = [3.0, 2.0, 1.0, 0.0].into_iter();

        assert_eq!(
            Tensor::from_fn([2, 2], |_| countdown.next().unwrap()),
            Tensor::from([[3.0, 2.0], [1.0, 0.0]]),
            "each element comes from the function, row by row"
        );
    }
}
