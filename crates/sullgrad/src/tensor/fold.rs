use super::Tensor;
use super::axis::Axis;

impl Tensor {
    ///
    /// Reduces the tensor along `axis`, combining the
    /// elements that lie along it into one.
    ///
    /// Works like [`Iterator::fold`] and takes its
    /// arguments after the axis. Each line of elements
    /// along `axis` is folded on its own, starting
    /// from `init`:
    ///
    /// ```text
    /// x                         1 2 3
    ///                           4 5 6
    ///
    /// x.fold(0, 0.0, f32::add)  5 7 9
    /// x.fold(1, 0.0, f32::add)  6 15
    /// ```
    ///
    /// The axis drops out of the shape. An axis that
    /// asks to stay, as `1.keepdim()` does, is left
    /// with length 1.
    ///
    pub(super) fn fold(
        &self,
        axis: impl Into<Axis>,
        init: f32,
        mut f: impl FnMut(f32, f32) -> f32,
    ) -> Self {
        let axis = axis.into();
        let folded = |(index, &n)| {
            if index == axis.index {
                axis.keep.then_some(1)
            } else {
                Some(n)
            }
        };

        Self {
            data: self
                .fibers(axis.index)
                .map(|fiber| fiber.fold(init, &mut f))
                .collect(),
            shape: self.shape.iter().enumerate().filter_map(folded).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Add;

    use super::super::axis::Keepdim;
    use super::*;

    #[test]
    fn first_axis() {
        assert_eq!(
            tensor_2x3x2().fold(0, 0.0, f32::add),
            Tensor::from([[8.0, 10.0], [12.0, 14.0], [16.0, 18.0]]),
            "each element is folded from a fiber along the first axis"
        );
    }

    #[test]
    fn middle_axis() {
        assert_eq!(
            tensor_2x3x2().fold(1, 0.0, f32::add),
            Tensor::from([[9.0, 12.0], [27.0, 30.0]]),
            "each element is folded from a fiber along the middle axis"
        );
    }

    #[test]
    fn last_axis() {
        assert_eq!(
            tensor_2x3x2().fold(2, 0.0, f32::add),
            Tensor::from([[3.0, 7.0, 11.0], [15.0, 19.0, 23.0]]),
            "each element is folded from a fiber along the last axis"
        );
    }

    #[test]
    fn keepdim() {
        assert_eq!(
            tensor_2x3x2().fold(1.keepdim(), 0.0, f32::add),
            Tensor::from([[[9.0, 12.0]], [[27.0, 30.0]]]),
            "a kept axis is left with length 1"
        );
    }

    #[test]
    fn vector() {
        let x = Tensor::from([1.0, 2.0, 3.0]);

        assert_eq!(
            x.fold(0, 0.0, f32::add),
            Tensor::from(6.0),
            "folding a vector's only axis leaves no axes"
        );
    }

    #[test]
    fn missing_axis() {
        assert_eq!(
            tensor_2x3x2().fold(3, 0.0, f32::add),
            tensor_2x3x2(),
            "folding an axis the tensor doesn't have changes nothing"
        );
        assert_eq!(
            tensor_2x3x2().fold(3.keepdim(), 0.0, f32::add),
            tensor_2x3x2(),
            "an axis the tensor doesn't have can't be kept"
        );
    }

    #[test]
    fn empty_axis() {
        let x = Tensor::from([[0.0; 3]; 0]);

        assert_eq!(
            x.fold(0, 7.0, f32::add),
            Tensor::from([7.0, 7.0, 7.0]),
            "an empty fiber folds to the starting value"
        );
    }

    fn tensor_2x3x2() -> Tensor {
        Tensor::from([
            [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]],
            [[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]],
        ])
    }
}
