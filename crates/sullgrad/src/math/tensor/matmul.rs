use std::iter::zip;

use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// Matrix product of two tensors, as `a @ b` is in
    /// `PyTorch`.
    ///
    /// The left can be a vector, a matrix or a batch of
    /// matrices, and the right a vector or a matrix:
    ///
    /// ```text
    /// [.., inner_n] @ [inner_n, cols_n]  ->  [.., cols_n]
    /// [.., inner_n] @ [inner_n]          ->  [..]
    /// ```
    ///
    /// A batch on the right is an error, where `PyTorch`
    /// would pair it up with the left's batch.
    ///
    /// # Errors
    ///
    /// [`TensorError::Shape`] if the two shapes don't fit
    /// the forms above.
    ///
    pub(crate) fn matmul(&self, other: &Self) -> Result<Self, TensorError> {
        //
        // The left's last axis has to match the right's
        // first. The left's other axes are its batch,
        // which the product keeps.
        //
        let (batch, cols_n) = match (self.shape(), other.shape()) {
            // A vector on the right
            ([batch @ .., inner_n], [other_inner_n]) if inner_n == other_inner_n => (batch, None),

            // A matrix on the right
            ([batch @ .., inner_n], [other_inner_n, cols_n]) if inner_n == other_inner_n => {
                (batch, Some(*cols_n))
            }

            _ => return Err(TensorError::Shape),
        };

        // The sums start at zero, one for each element of the product
        let shape: Box<[usize]> = batch.iter().copied().chain(cols_n).collect();
        let shape_n = shape.iter().product();
        let mut data = vec![0.0; shape_n].into_boxed_slice();

        //
        // An empty product has no rows to fill. A right
        // without columns would also ask `chunks_exact`
        // for a length of 0, which panics.
        //
        if data.is_empty() {
            return Ok(Self { data, shape });
        }

        // A vector on the right counts as a single column
        let row_n = cols_n.unwrap_or(1);
        let output_rows = data.chunks_exact_mut(row_n);
        let rows = self.fibers(batch.len());

        //
        // A row of the product is made from the matching
        // row of the left. Each element of that row is
        // the `scale` for one row of the right, and the
        // scaled rows are added up:
        //
        //     [2 3] @ [1 0 1]  =  2 × [1 0 1]
        //             [0 1 1]   + 3 × [0 1 1]  =  [2 3 5]
        //
        // In the example, `row` is `[2 3]` and `scale` is
        // 2, then 3. `sums` starts as `[0 0 0]`, is
        // `[2 0 2]` after the first `other_row`, and ends
        // as `[2 3 5]`.
        //
        for (sums, row) in zip(output_rows, rows) {
            for (scale, other_row) in zip(row, other.data.chunks_exact(row_n)) {
                let scaled = other_row.iter().map(|x| scale * x);
                for (sum, x) in zip(sums.iter_mut(), scaled) {
                    *sum += x;
                }
            }
        }

        Ok(Self { data, shape })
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
            "each element is the dot product of a left row and a right column"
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

    #[test]
    fn matrix_vector() {
        let matrix = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let vector = Tensor::from([1.0, 0.0, -1.0]);

        assert_eq!(
            matrix.matmul(&vector),
            Ok(Tensor::from([-2.0, -2.0])),
            "a vector on the right gives one dot product per row"
        );
    }

    #[test]
    fn vector_matrix() {
        let vector = Tensor::from([1.0, 2.0]);
        let matrix = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            vector.matmul(&matrix),
            Ok(Tensor::from([9.0, 12.0, 15.0])),
            "a vector on the left gives one dot product per column"
        );
    }

    #[test]
    fn vector_vector() {
        let left = Tensor::from([1.0, 2.0, 3.0]);
        let right = Tensor::from([4.0, 5.0, 6.0]);

        assert_eq!(
            left.matmul(&right),
            Ok(Tensor::from(32.0)),
            "two vectors give their dot product, without axes"
        );
    }

    #[test]
    fn batch() {
        let left = Tensor::from([[[1.0, 2.0], [3.0, 4.0]], [[5.0, 6.0], [7.0, 8.0]]]);
        let right = Tensor::from([[1.0, 0.0, 1.0], [0.0, 1.0, 1.0]]);

        assert_eq!(
            left.matmul(&right),
            Ok(Tensor::from([
                [[1.0, 2.0, 3.0], [3.0, 4.0, 7.0]],
                [[5.0, 6.0, 11.0], [7.0, 8.0, 15.0]],
            ])),
            "each matrix in a batch on the left is multiplied on its own"
        );
    }

    #[test]
    fn empty_inner_dimension() {
        let left = Tensor::from([[0.0; 0]; 2]);
        let right = Tensor::from([[0.0; 3]; 0]);

        assert_eq!(
            left.matmul(&right),
            Ok(Tensor::from([[0.0; 3]; 2])),
            "with an inner dimension of 0, every dot product is an empty sum"
        );
    }

    #[test]
    fn empty_batch() {
        let left = Tensor::from([[0.0; 3]; 0]);
        let right = Tensor::from([[0.0; 4]; 3]);

        assert_eq!(
            left.matmul(&right),
            Ok(Tensor::from([[0.0; 4]; 0])),
            "no rows on the left give no rows in the product"
        );
    }

    #[test]
    fn no_columns() {
        let left = Tensor::from([[0.0; 3]; 2]);
        let right = Tensor::from([[0.0; 0]; 3]);

        assert_eq!(
            left.matmul(&right),
            Ok(Tensor::from([[0.0; 0]; 2])),
            "a right without columns gives a product without columns"
        );
    }

    #[test]
    fn scalar_operand() {
        let scalar = Tensor::from(2.0);
        let vector = Tensor::from([1.0, 2.0]);

        assert_eq!(
            scalar.matmul(&vector),
            Err(TensorError::Shape),
            "matmul rejects a left without axes"
        );
        assert_eq!(
            vector.matmul(&scalar),
            Err(TensorError::Shape),
            "matmul rejects a right without axes"
        );
    }

    #[test]
    fn batch_on_right() {
        let left = Tensor::from([[0.0; 2]; 2]);
        let right = Tensor::from([[[0.0; 2]; 2]; 3]);

        assert_eq!(
            left.matmul(&right),
            Err(TensorError::Shape),
            "matmul rejects a batch of matrices on the right"
        );
    }
}
