use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// Matrix multiplication of two tensors.
    ///
    /// WARNING: This currently only supports 2D tensors.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn matmul(&self, other: &Self) -> Result<Self, TensorError> {
        let is_mismatched_inner_dim = self.shape.last() != other.shape.first();
        if is_mismatched_inner_dim {
            return Err(TensorError::Shape);
        }

        let (Some(&rows_n), Some(&cols_n), Some(&inner_n)) =
            (self.shape.first(), other.shape.last(), self.shape.last())
        else {
            return Err(TensorError::Shape);
        };

        let mut result = Self {
            data: vec![0.0; rows_n * cols_n].into_boxed_slice(),
            shape: vec![rows_n, cols_n].into_boxed_slice(),
        };

        // Destination row and column for result tensor
        for r in 0..rows_n {
            for c in 0..cols_n {
                let mut sum: f32 = 0.0;

                // Iterate through matching row/column of input tensors
                for i in 0..inner_n {
                    let left = self.data.get(r * inner_n + i).ok_or(TensorError::Shape)?;
                    let right = other.data.get(i * cols_n + c).ok_or(TensorError::Shape)?;

                    let summand: f32 = left * right;
                    sum += summand;
                }

                let dst = result
                    .data
                    .get_mut(r * cols_n + c)
                    .ok_or(TensorError::Shape)?;
                *dst = sum;
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matmul() {
        let left = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let right = Tensor::from([
            [1.0, 2.0, 3.0, 4.0],
            [5.0, 6.0, 7.0, 8.0],
            [9.0, 10.0, 11.0, 12.0],
        ]);

        assert_eq!(
            left.matmul(&right),
            Ok(Tensor::from([
                [38.0, 44.0, 50.0, 56.0],
                [83.0, 98.0, 113.0, 128.0],
            ])),
            "each value is the dot product of a left row and a right column"
        );
    }

    #[test]
    fn inner_dimension_mismatch() {
        let left = Tensor::from([[0.0; 3]; 2]);
        let right = Tensor::from([[0.0; 2]; 4]);

        assert_eq!(
            left.matmul(&right),
            Err(TensorError::Shape),
            "matmul rejects a left column count that differs from the right's rows"
        );
    }
}
