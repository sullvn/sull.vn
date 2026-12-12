use std::iter::zip;

use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// Broadcast an element-wise binary operation over two tensors.
    ///
    /// The right-hand side operand can either be a tensor of
    /// the same shape, or a valid vector operand.
    ///
    pub(super) fn broadcast(
        &self,
        other: &Self,
        mut f: impl FnMut(f32, f32) -> f32,
    ) -> Result<Self, TensorError> {
        let (Some(&self_last_n), Some(&other_first_n)) = (self.shape.last(), other.shape.first())
        else {
            return Err(TensorError::Shape);
        };

        if self.shape == other.shape {
            Ok(self.zip_with(other, f))
        } else if other.shape.len() == 1 && self_last_n == other_first_n {
            let data = self
                .data
                .iter()
                .enumerate()
                .map(|(i, &s)| {
                    f(
                        s,
                        other
                            .data
                            .get(i % other_first_n)
                            .copied()
                            .unwrap_or_default(),
                    )
                })
                .collect();

            Ok(Self {
                data,
                shape: self.shape.clone(),
            })
        } else {
            Err(TensorError::Shape)
        }
    }

    /// Zip two tensors into one
    fn zip_with(&self, other: &Self, mut f: impl FnMut(f32, f32) -> f32) -> Self {
        Self {
            data: zip(&self.data, &other.data)
                .map(|(s, o)| f(*s, *o))
                .collect(),
            shape: self.shape.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector() {
        let matrix = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let vector = Tensor::from([10.0, 20.0, 30.0]);

        assert_eq!(
            matrix.broadcast(&vector, |m, v| m + v),
            Ok(Tensor::from([[11.0, 22.0, 33.0], [14.0, 25.0, 36.0]])),
            "the vector is combined with each row"
        );
    }

    #[test]
    fn mismatch() {
        let left = Tensor::from([[0.0; 3]; 2]);
        let right = Tensor::from([[0.0; 2]; 3]);

        assert_eq!(
            left.broadcast(&right, |l, r| l + r),
            Err(TensorError::Shape),
            "broadcast rejects matrices whose shapes differ"
        );
    }

    #[test]
    fn scalar_left() {
        let left = Tensor::from(1.0);
        let right = Tensor::from([1.0, 2.0]);

        assert_eq!(
            left.broadcast(&right, |l, r| l + r),
            Err(TensorError::Shape),
            "broadcast rejects a left without dimensions"
        );
    }
}
