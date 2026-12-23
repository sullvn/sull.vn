use num_traits::ToPrimitive;
use rand::Rng;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;

use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// A random index into each row, as
    /// `torch.multinomial(x, 1)` gives in `PyTorch`.
    ///
    /// Each element says how likely its index is to be
    /// picked, as a share of the row's sum.
    ///
    /// Here the first row gives its likeliest index, and
    /// the second row its second likeliest:
    ///
    /// ```text
    /// x                        0.1  0.7  0.2
    ///                          3.0  0.0  1.0
    ///
    /// chances                  10%  70%  20%
    ///                          75%   0%  25%
    ///
    /// x.multinomial(&mut rng)  1 2
    /// ```
    ///
    /// A row runs along the last axis, which drops out of
    /// the shape.
    ///
    /// # Errors
    ///
    /// - [`TensorError::Shape`] if the tensor has no axes.
    ///
    /// - [`TensorError::Probability`] if a row is empty or
    ///   all zeros, or holds a negative number, infinity
    ///   or NaN.
    ///
    pub(crate) fn multinomial(&self, rng: &mut impl Rng) -> Result<Self, TensorError> {
        let (_, rows_shape) = self.shape.split_last().ok_or(TensorError::Shape)?;
        let index = |row| WeightedIndex::<f32>::new(row).ok()?.sample(rng).to_f32();
        let indices: Option<_> = self.fibers(rows_shape.len()).map(index).collect();

        Ok(Self {
            data: indices.ok_or(TensorError::Probability)?,
            shape: rows_shape.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;

    #[test]
    fn rows() {
        let x = Tensor::from([[0.0, 0.0, 1.0], [0.5, 0.0, 0.0]]);

        assert_eq!(
            x.multinomial(&mut SmallRng::seed_from_u64(1)),
            Ok(Tensor::from([2.0, 0.0])),
            "each row gives its only index above zero"
        );
    }

    #[test]
    fn weighted() {
        let x = Tensor::from([1.0, 3.0]);
        let mut rng = SmallRng::seed_from_u64(1);
        let ones_n = (0..1000)
            .filter(|_| x.multinomial(&mut rng) == Ok(Tensor::from(1.0)))
            .count();

        assert!(
            (700..800).contains(&ones_n),
            "an element 3 times as large comes up 3 times as often"
        );
    }

    #[test]
    fn not_probabilities() {
        let rows = [
            Tensor::from([0.0, 0.0]),
            Tensor::from([0.5, -0.5]),
            Tensor::from([0.5, f32::NAN]),
            Tensor::from([0.5, f32::INFINITY]),
            Tensor::from([0.0; 0]),
        ];

        for row in rows {
            assert_eq!(
                row.multinomial(&mut SmallRng::seed_from_u64(1)),
                Err(TensorError::Probability),
                "multinomial rejects {row:?}"
            );
        }
    }

    #[test]
    fn scalar() {
        assert_eq!(
            Tensor::from(1.0).multinomial(&mut SmallRng::seed_from_u64(1)),
            Err(TensorError::Shape),
            "a number has no row to pick from"
        );
    }
}
