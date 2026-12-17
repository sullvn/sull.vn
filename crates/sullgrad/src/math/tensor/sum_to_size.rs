use super::Tensor;
use super::axis::Keep;

impl Tensor {
    ///
    /// Sums this tensor down to `shape`, as
    /// `x.sum_to_size(shape)` does in `PyTorch`.
    ///
    /// Undoes broadcasting. Where broadcasting copies
    /// one number to several places, this adds the
    /// numbers in those places back up into one:
    ///
    /// ```text
    /// x                      1 2 3    [2, 3]
    ///                        4 5 6
    ///
    /// x.sum_to_size([3])     5 7 9    [3]
    ///
    /// x.sum_to_size([2, 1])  6        [2, 1]
    ///                        15
    /// ```
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn sum_to_size(self, shape: &[usize]) -> Self {
        //
        // Broadcasting copies in two ways, and each is
        // undone on its own:
        //
        // - A missing first axis copies the whole tensor
        //   along it. Summing along axis 0 removes it.
        //
        // - An axis of length 1 copies each element
        //   along it. Summing along that axis, and
        //   keeping it, gives the length of 1 back.
        //
        let extra_axes = shape.len()..self.shape.len();
        let without_extra = extra_axes.fold(self, |x, _| x.sum(0));

        let lengths = shape.iter().enumerate();
        let copied_axes = lengths.filter(|&(_, &n)| n == 1);
        copied_axes.fold(without_extra, |x, (axis, _)| x.sum(axis.keep()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row() {
        assert_eq!(
            tensor_2x3().sum_to_size(&[3]),
            Tensor::from([5.0, 7.0, 9.0]),
            "a missing first axis is summed away"
        );
        assert_eq!(
            tensor_2x3().sum_to_size(&[1, 3]),
            Tensor::from([[5.0, 7.0, 9.0]]),
            "a first axis of length 1 is summed and kept"
        );
    }

    #[test]
    fn column() {
        assert_eq!(
            tensor_2x3().sum_to_size(&[2, 1]),
            Tensor::from([[6.0], [15.0]]),
            "a last axis of length 1 is summed and kept"
        );
    }

    #[test]
    fn single_number() {
        assert_eq!(
            tensor_2x3().sum_to_size(&[]),
            Tensor::from(21.0),
            "a shape without axes gets the sum of every element"
        );
    }

    #[test]
    fn same_shape() {
        assert_eq!(
            tensor_2x3().sum_to_size(&[2, 3]),
            tensor_2x3(),
            "nothing is summed when the shape already matches"
        );
    }

    fn tensor_2x3() -> Tensor {
        Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    }
}
