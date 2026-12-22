use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// This tensor's elements in the same order under a
    /// new shape, as `x.view(shape)` gives in `PyTorch`.
    ///
    /// # Errors
    ///
    /// [`TensorError::Shape`] if the new shape holds a
    /// different number of elements.
    ///
    pub(crate) fn into_shape(self, shape: impl Into<Box<[usize]>>) -> Result<Self, TensorError> {
        let shape = shape.into();
        let elements_n: usize = shape.iter().product();

        if elements_n != self.data.len() {
            return Err(TensorError::Shape);
        }

        Ok(Self {
            data: self.data,
            shape,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fewer_axes() {
        assert_eq!(
            tensor_2x3x2().into_shape([2, 6]),
            Ok(Tensor::from([
                [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                [7.0, 8.0, 9.0, 10.0, 11.0, 12.0],
            ])),
            "each matrix becomes a row"
        );
    }

    #[test]
    fn more_axes() {
        let x = Tensor::from([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);

        assert_eq!(
            x.into_shape([3, 2]),
            Ok(Tensor::from([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]])),
            "a vector is cut into rows"
        );
    }

    #[test]
    fn scalar() {
        assert_eq!(
            Tensor::from([7.0]).into_shape([]),
            Ok(Tensor::from(7.0)),
            "one element fits a shape with no axes"
        );
    }

    #[test]
    fn wrong_count() {
        let shapes = [[2, 5], [4, 4], [0, 12]];

        for shape in shapes {
            assert_eq!(
                tensor_2x3x2().into_shape(shape),
                Err(TensorError::Shape),
                "into_shape rejects {shape:?}, which doesn't hold 12 elements"
            );
        }
    }

    fn tensor_2x3x2() -> Tensor {
        Tensor::from([
            [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]],
            [[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]],
        ])
    }
}
