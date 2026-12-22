use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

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
    pub fn matmul(&self, other: &Self) -> Result<Self, TensorError> {
        let product = self.data().matmul(other.data())?;
        let op = Op::Matmul(MatmulOp {
            left: self.clone(),
            right: other.clone(),
        });

        Ok(Self::new(product, op))
    }
}

#[derive(Debug)]
pub(super) struct MatmulOp {
    left: Tensor,
    right: Tensor,
}

impl Operation for MatmulOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.left), Some(&self.right))
    }

    ///
    /// Gradient for the matrix product.
    ///
    /// Each element of the product is a row of the left
    /// times a column of the right, summed:
    ///
    /// ```text
    /// l   1 2     r   5 6     l @ r   19 22
    ///     3 4         7 8             43 50
    ///
    /// 19 = 1 * 5 + 2 * 7
    /// 22 = 1 * 6 + 2 * 8
    /// ```
    ///
    /// The 1 in `l` is in both sums, once times 5 and
    /// once times 6. Raising the 1 raises 19 by 5 times
    /// as much, and 22 by 6 times as much.
    ///
    /// By the chain rule, the 1's gradient weighs each
    /// of those by its sum's gradient, and adds them up:
    ///
    /// ```text
    /// grad   a b
    ///        c d
    ///
    /// the 1's gradient = a * 5 + b * 6
    /// ```
    ///
    /// That's a row of `grad` times a row of `r`. Matrix
    /// products only pair rows with columns, so `r.t()`
    /// turns the rows of `r` into columns:
    ///
    /// ```text
    /// grad @ r.t()   a b  @  5 7   top-left is a * 5 + b * 6
    ///                c d     6 8
    /// ```
    ///
    /// Likewise for the right, giving:
    ///
    /// ```text
    /// l.grad = grad @ r.t()
    /// r.grad = l.t() @ grad
    /// ```
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        let left = self.left.data();
        let right = self.right.data();

        let (_, rows_shape) = left.shape().split_last().ok_or(TensorError::Shape)?;
        let (&inner_n, cols_shape) = right.shape().split_first().ok_or(TensorError::Shape)?;
        let rows_n: usize = rows_shape.iter().product();
        let cols_n: usize = cols_shape.iter().product();

        //
        // Reshape into matrices, so `t()` and `@` handle
        // batches and vectors:
        //
        //     left    [2, 3, inner_n]  ->  [6, inner_n]
        //     right   [inner_n]        ->  [inner_n, 1]
        //     grad    [2, 3]           ->  [6, 1]
        //
        // A batch becomes one tall matrix. Otherwise
        // `l.t() @ grad` would give a gradient larger than
        // the right itself:
        //
        //     right          [inner_n, cols_n]
        //     l.t() @ grad   [2, inner_n, cols_n]
        //
        // Each matrix in the batch uses the right, and
        // gives it a gradient of its own. The right's
        // gradient is their sum.
        //
        // A vector becomes a single column, which `t()`
        // turns into a row. A vector itself comes back from
        // `t()` unchanged.
        //
        let left_matrix = left.clone().into_shape([rows_n, inner_n])?;
        let right_matrix = right.clone().into_shape([inner_n, cols_n])?;
        let grad_matrix = grad.clone().into_shape([rows_n, cols_n])?;

        let left_grad = grad_matrix
            .matmul(&right_matrix.t())?
            .into_shape(left.shape())?;
        let right_grad = left_matrix
            .t()
            .matmul(&grad_matrix)?
            .into_shape(right.shape())?;

        Ok((Some(left_grad), Some(right_grad)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matmul() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[5.0, 6.0], [7.0, 8.0]]);

        assert_eq!(
            left.matmul(&right),
            Ok(Tensor::from([[19.0, 22.0], [43.0, 50.0]])),
            "each element sums a row of the left times a column of the right"
        );
    }

    #[test]
    fn gradient() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[5.0, 6.0], [7.0, 8.0]]);
        let weights = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let product = left.matmul(&right).unwrap();
        let loss = (&product * &weights).unwrap().sum(0).sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *left.grad(),
            math::Tensor::from([[17.0, 23.0], [39.0, 53.0]]),
            "the left's gradient is the weights @ right.t()"
        );
        assert_eq!(
            *right.grad(),
            math::Tensor::from([[10.0, 14.0], [14.0, 20.0]]),
            "the right's gradient is left.t() @ the weights"
        );
    }

    #[test]
    fn batch_and_vector_gradient() {
        let left = Tensor::from([[[1.0, 2.0]], [[3.0, 4.0]]]);
        let right = Tensor::from([5.0, 6.0]);
        let weights = Tensor::from([[1.0], [2.0]]);
        let product = left.matmul(&right).unwrap();
        let loss = (&product * &weights).unwrap().sum(0).sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *left.grad(),
            math::Tensor::from([[[5.0, 6.0]], [[10.0, 12.0]]]),
            "each matrix in the batch gets its own gradient"
        );
        assert_eq!(
            *right.grad(),
            math::Tensor::from([7.0, 10.0]),
            "a vector on the right gets a gradient from every matrix in the batch"
        );
    }
}
