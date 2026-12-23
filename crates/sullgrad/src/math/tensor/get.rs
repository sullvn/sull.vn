use num_traits::ToPrimitive;

use super::Tensor;
use crate::error::TensorError;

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
    pub(crate) fn get(&self, indices: &Self) -> Result<Self, TensorError> {
        let (_, subtensor_shape) = self.shape.split_first().ok_or(TensorError::Shape)?;
        let subtensor_elements_n: usize = subtensor_shape.iter().product();

        // Subtensors without elements would ask for empty chunks, which panics
        let chunk_n = subtensor_elements_n.max(1);

        //
        // An index names a subtensor, but `data` is one
        // flat sequence with none marked in it. They are
        // stored one after another, so cutting `data`
        // into chunks the size of a subtensor finds
        // them, and an index counts along the chunks:
        //
        // Tensors are stored as flat array. So we can
        // directly pull out subtensor data if we figure
        // out the corresponding 1-dimensional span.
        //
        //     data   10 11 | 20 21 | 30 31
        //     index    0       1       2
        //
        let subtensor = |x: f32| self.data.chunks_exact(chunk_n).nth(whole(x)?);
        let subtensors: Option<Vec<_>> = indices.data.iter().copied().map(subtensor).collect();

        let data = subtensors.ok_or(TensorError::Index)?.concat().into();
        let shape = [indices.shape(), subtensor_shape].concat().into();

        Ok(Self { data, shape })
    }
}

/// Convert `x` to a whole, non-negative integer if possible without loss
fn whole(x: f32) -> Option<usize> {
    x.to_usize().filter(|_| x.fract() == 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_of_indices() {
        let indices = Tensor::from([[2.0, 0.0], [1.0, 2.0]]);

        assert_eq!(
            matrix().get(&indices),
            Ok(Tensor::from([
                [[30.0, 31.0], [10.0, 11.0]],
                [[20.0, 21.0], [30.0, 31.0]],
            ])),
            "each index is replaced by the subtensor it names"
        );
    }

    #[test]
    fn vector_of_indices() {
        assert_eq!(
            matrix().get(&Tensor::from([2.0, 0.0, 2.0])),
            Ok(Tensor::from([[30.0, 31.0], [10.0, 11.0], [30.0, 31.0]])),
            "the result has the shape of the indices, then of a subtensor"
        );
    }

    #[test]
    fn single_index() {
        assert_eq!(
            matrix().get(&Tensor::from(1.0)),
            Ok(Tensor::from([20.0, 21.0])),
            "a single index gives a single subtensor"
        );
    }

    #[test]
    fn subtensors_of_a_vector() {
        let x = Tensor::from([10.0, 20.0, 30.0]);

        assert_eq!(
            x.get(&Tensor::from([2.0, 2.0, 0.0])),
            Ok(Tensor::from([30.0, 30.0, 10.0])),
            "a vector's subtensors are its elements"
        );
    }

    #[test]
    fn subtensors_of_three_axes() {
        let x = Tensor::from([
            [[1.0, 2.0], [3.0, 4.0]],
            [[5.0, 6.0], [7.0, 8.0]],
            [[9.0, 10.0], [11.0, 12.0]],
        ]);

        assert_eq!(
            x.get(&Tensor::from([2.0, 0.0])),
            Ok(Tensor::from([
                [[9.0, 10.0], [11.0, 12.0]],
                [[1.0, 2.0], [3.0, 4.0]],
            ])),
            "the subtensors of a tensor with three axes are matrices"
        );
    }

    #[test]
    fn no_indices() {
        assert_eq!(
            matrix().get(&Tensor::from([[0.0; 3]; 0])),
            Ok(Tensor::from([[[0.0; 2]; 3]; 0])),
            "an empty tensor of indices keeps its shape and a subtensor's"
        );
    }

    #[test]
    fn not_an_index() {
        let indices = [3.0, 1.5, -1.0, f32::NAN, f32::INFINITY];

        for index in indices {
            assert_eq!(
                matrix().get(&Tensor::from([0.0, index])),
                Err(TensorError::Index),
                "get rejects {index}, which doesn't name a subtensor"
            );
        }
    }

    #[test]
    fn subtensors_without_elements() {
        let x = Tensor::from([[0.0; 0]; 3]);

        assert_eq!(
            x.get(&Tensor::from([1.0])),
            Err(TensorError::Index),
            "subtensors without elements can't be looked up"
        );
    }

    #[test]
    fn no_subtensors() {
        assert_eq!(
            Tensor::from(7.0).get(&Tensor::from(0.0)),
            Err(TensorError::Shape),
            "a single number has no subtensors to look up"
        );
    }

    fn matrix() -> Tensor {
        Tensor::from([[10.0, 11.0], [20.0, 21.0], [30.0, 31.0]])
    }
}
