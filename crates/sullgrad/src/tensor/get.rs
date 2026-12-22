use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math;

impl Tensor {
    ///
    /// `indices` where each index element is replaced
    /// by the subtensor it names from `self`, as
    /// `x[indices]` gives in `PyTorch`.
    ///
    /// This tensor, `self`, holds subtensors at each
    /// position along its first axis. Each position
    /// may be addressed by an element in `indices`.
    ///
    /// For an example of subtensors, consider a
    /// rank-2 tensor and rank-2 indices tensor. Each
    /// subtensor is a row:
    ///
    /// ```text
    /// x                10 11
    ///                  20 21
    ///                  30 31
    ///
    /// indices          2        0
    ///                  1        2
    ///
    /// x.get(&indices)  30 31    10 11
    ///                  20 21    30 31
    /// ```
    ///
    /// The result has the shape of `indices`
    /// concatenated with the shape of a subtensor
    /// of `self`.
    ///
    /// # Errors
    ///
    /// - [`TensorError::Shape`] if `self` has no axes.
    ///
    /// - [`TensorError::Index`] if an index isn't a whole
    ///   number, or is past the end of the first axis.
    ///
    pub fn get(&self, indices: &Self) -> Result<Self, TensorError> {
        let subtensors = self.data().get(indices.data())?;
        let op = Op::Get(GetOp {
            operand: self.clone(),
            indices: indices.clone(),
        });

        Ok(Self::new(subtensors, op))
    }
}

#[derive(Debug)]
pub(super) struct GetOp {
    operand: Tensor,
    indices: Tensor,
}

impl Operation for GetOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
    }

    ///
    /// Gradient for picking subtensors.
    ///
    /// Each subtensor of the result is a copy of one in
    /// the operand, so its gradient goes back to that
    /// one. A subtensor picked more than once gets the
    /// sum of its copies' gradients.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        _result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        let operand = self.operand.data();
        let indices = self.indices.data();

        let (&subtensors_n, subtensor_shape) =
            operand.shape().split_first().ok_or(TensorError::Shape)?;
        let subtensor_elements_n: usize = subtensor_shape.iter().product();
        let indices_n: usize = indices.shape().iter().product();

        //
        // Add up the gradients of each subtensor's copies
        // by multiplying with a one-hot matrix. Each row
        // of `picks` marks the subtensor one index picked:
        //
        //     indices        2 0 2
        //
        //     picks          0 0 1
        //                    1 0 0
        //                    0 0 1
        //
        //     grads          1 1
        //                    2 2
        //                    3 3
        //
        //     picks.t()      0 1 0
        //                    0 0 0
        //                    1 0 1
        //
        //     operand_grad   2 2      picks.t() @ grads
        //                    0 0
        //                    4 4
        //
        // `indices` and `grad` can have any number of axes,
        // so both are flattened first, to one row per index.
        //
        let picks =
            math::tensor::one_hot(indices, subtensors_n)?.into_shape([indices_n, subtensors_n])?;
        let grads = grad.clone().into_shape([indices_n, subtensor_elements_n])?;
        let operand_grad = picks.t().matmul(&grads)?.into_shape(operand.shape())?;

        Ok((Some(operand_grad), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get() {
        let x = Tensor::from([[10.0, 11.0], [20.0, 21.0], [30.0, 31.0]]);
        let indices = Tensor::from([[2.0, 0.0], [1.0, 2.0]]);

        assert_eq!(
            x.get(&indices),
            Ok(Tensor::from([
                [[30.0, 31.0], [10.0, 11.0]],
                [[20.0, 21.0], [30.0, 31.0]],
            ])),
            "each index is replaced by the subtensor it names"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from([[10.0, 11.0], [20.0, 21.0], [30.0, 31.0]]);
        let indices = Tensor::from([2.0, 0.0, 2.0]);
        let weights = Tensor::from([[1.0], [2.0], [3.0]]);
        let picked = x.get(&indices).unwrap();
        let loss = (&picked * &weights).unwrap().sum(0).sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[2.0, 2.0], [0.0, 0.0], [4.0, 4.0]]),
            "each row gets the sum of its copies' gradients"
        );
    }

    #[test]
    fn batch_gradient() {
        let x = Tensor::from([[10.0, 11.0], [20.0, 21.0], [30.0, 31.0]]);
        let indices = Tensor::from([[2.0, 0.0], [1.0, 2.0]]);
        let weights = Tensor::from([[[1.0], [2.0]], [[3.0], [4.0]]]);
        let picked = x.get(&indices).unwrap();
        let loss = (&picked * &weights).unwrap().sum(0).sum(0).sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[2.0, 2.0], [3.0, 3.0], [5.0, 5.0]]),
            "copies add up across every axis of the indices"
        );
    }
}
