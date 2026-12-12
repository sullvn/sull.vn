use std::iter::{repeat_n, zip};

use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// Combines each element with its partner in `other`,
    /// after expanding `other` to this tensor's shape.
    ///
    /// `other` expands along an axis where it has length
    /// 1, and along leading axes it doesn't have, as
    /// broadcasting does in `PyTorch`. Only `other`
    /// expands, and only at the ends of its shape.
    ///
    pub(super) fn broadcast(
        &self,
        other: &Self,
        mut f: impl FnMut(f32, f32) -> f32,
    ) -> Result<Self, TensorError> {
        let repeats = self.repeats(other).ok_or(TensorError::Shape)?;

        //
        // `other` can be smaller than this tensor in two
        // ways, and each needs a step of its own:
        //
        // - Its last axes can have length 1. One element
        //   then stands for several in a row, so each
        //   element is repeated.
        //
        // - Its first axes can be missing or have length
        //   1. All of `other` then stands for each block
        //   in turn, so the whole sequence is tiled,
        //   starting over every time it runs out.
        //
        // This example needs both steps. The last axis of
        // `other` is 1 where this tensor has 3, and its
        // first axis is missing:
        //
        //     self      [2, 2, 3]    1  2  3  4  5  6  7  8  9 10 11 12
        //     other        [2, 1]   10 20
        //
        //     repeats   3
        //     repeated              10 10 10 20 20 20
        //     tiled                 10 10 10 20 20 20 10 10 10 20 20 20
        //
        // Each element of this tensor now has its partner
        // right below it.
        //
        let repeated = other
            .data
            .iter()
            .flat_map(|&other_x| repeat_n(other_x, repeats));
        let tiled = repeated.cycle();
        let pairs = zip(&self.data, tiled);

        Ok(Self {
            data: pairs.map(|(&x, other_x)| f(x, other_x)).collect(),
            shape: self.shape.clone(),
        })
    }

    ///
    /// How many times in a row each of `other`'s elements
    /// repeats to fill this tensor, if `other` fits
    ///
    fn repeats(&self, other: &Self) -> Option<usize> {
        //
        // `other` lines up with this tensor's last axes.
        // The extra axes in front are skipped, and the
        // rest pair up:
        //
        //     self     [4, 2, 3, 5]
        //     other       [1, 3, 1]
        //
        //     extra_n  1
        //     pairs    (2, 1) (3, 3) (5, 1)
        //
        // With more axes than this tensor, `other` can't
        // fit.
        //
        let extra_n = self.shape.len().checked_sub(other.shape.len())?;
        let pairs = zip(self.shape.iter().skip(extra_n), &other.shape);

        //
        // A shape that fits is leading 1s, then axes that
        // match, then trailing 1s. Only a trailing 1
        // makes elements repeat, along the `n` it is
        // paired with:
        //
        //     pairs                 (2, 1) (3, 3) (5, 1)
        //     skip leading 1s              (3, 3) (5, 1)
        //     skip matching axes                  (5, 1)
        //     keep `n` beside a 1                 Some(5)
        //     product                             Some(5)
        //
        // A pair that is left over and isn't a trailing 1
        // becomes `None`, and then so does the product.
        //
        pairs
            .skip_while(|&(_, &other_n)| other_n == 1)
            .skip_while(|(n, other_n)| n == other_n)
            .map(|(n, &other_n)| (other_n == 1).then_some(n))
            .product()
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Add;

    use super::*;

    #[test]
    fn same_shape() {
        let left = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let right = Tensor::from([[10.0, 20.0, 30.0], [40.0, 50.0, 60.0]]);

        assert_eq!(
            left.broadcast(&right, f32::add),
            Ok(Tensor::from([[11.0, 22.0, 33.0], [44.0, 55.0, 66.0]])),
            "each element is combined with the one at its position"
        );
    }

    #[test]
    fn row() {
        let left = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let vector = Tensor::from([10.0, 20.0, 30.0]);
        let matrix = Tensor::from([[10.0, 20.0, 30.0]]);
        let sum = Tensor::from([[11.0, 22.0, 33.0], [14.0, 25.0, 36.0]]);

        assert_eq!(
            left.broadcast(&vector, f32::add).as_ref(),
            Ok(&sum),
            "a vector is combined with each row"
        );
        assert_eq!(
            left.broadcast(&matrix, f32::add),
            Ok(sum),
            "a matrix with one row is combined with each row"
        );
    }

    #[test]
    fn column() {
        let left = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let right = Tensor::from([[10.0], [20.0]]);

        assert_eq!(
            left.broadcast(&right, f32::add),
            Ok(Tensor::from([[11.0, 12.0, 13.0], [24.0, 25.0, 26.0]])),
            "a matrix with one column is combined with each column"
        );
    }

    #[test]
    fn single_element() {
        let left = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let sum = Tensor::from([[8.0, 9.0, 10.0], [11.0, 12.0, 13.0]]);
        let rights = [
            Tensor::from(7.0),
            Tensor::from([7.0]),
            Tensor::from([[7.0]]),
        ];

        for right in rights {
            assert_eq!(
                left.broadcast(&right, f32::add).as_ref(),
                Ok(&sum),
                "a single element is combined with every element"
            );
        }
    }

    #[test]
    fn middle_axis() {
        let left = Tensor::from([
            [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]],
            [[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]],
        ]);
        let sum = Tensor::from([
            [[11.0, 12.0], [23.0, 24.0], [35.0, 36.0]],
            [[17.0, 18.0], [29.0, 30.0], [41.0, 42.0]],
        ]);
        let rights = [
            Tensor::from([[10.0], [20.0], [30.0]]),
            Tensor::from([[[10.0], [20.0], [30.0]]]),
        ];

        for right in rights {
            assert_eq!(
                left.broadcast(&right, f32::add).as_ref(),
                Ok(&sum),
                "1s at both ends expand around an axis that matches"
            );
        }
    }

    #[test]
    fn leading_axes() {
        let left = Tensor::from([
            [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]],
            [[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]],
        ]);
        let right = Tensor::from([[[10.0, 20.0]]]);

        assert_eq!(
            left.broadcast(&right, f32::add),
            Ok(Tensor::from([
                [[11.0, 22.0], [13.0, 24.0], [15.0, 26.0]],
                [[17.0, 28.0], [19.0, 30.0], [21.0, 32.0]],
            ])),
            "leading 1s expand along every axis in front"
        );
    }

    #[test]
    fn empty() {
        let left = Tensor::from([[0.0; 3]; 0]);
        let rights = [Tensor::from([1.0, 2.0, 3.0]), Tensor::from([[1.0]])];

        for right in rights {
            assert_eq!(
                left.broadcast(&right, f32::add).as_ref(),
                Ok(&left),
                "an empty left stays empty"
            );
        }
    }

    #[test]
    fn mismatch() {
        let left = Tensor::from([[0.0; 3]; 2]);
        let rights = [
            Tensor::from([[0.0; 2]; 3]),
            Tensor::from([0.0; 2]),
            Tensor::from([0.0; 4]),
            Tensor::from([[0.0; 2]; 1]),
            Tensor::from([0.0; 0]),
            Tensor::from([[0.0; 0]; 2]),
        ];

        for right in rights {
            assert_eq!(
                left.broadcast(&right, f32::add),
                Err(TensorError::Shape),
                "broadcast rejects {:?}, which doesn't line up with {:?}",
                right.shape,
                left.shape
            );
        }
    }

    #[test]
    fn too_many_axes() {
        let left = Tensor::from([[0.0; 3]; 2]);
        let rights = [
            Tensor::from([[[0.0; 1]; 3]; 2]),
            Tensor::from([[[0.0; 3]; 2]; 1]),
            Tensor::from([[[0.0; 1]; 1]; 2]),
            Tensor::from([[[0.0; 1]; 1]; 1]),
            Tensor::from([[[0.0; 3]; 1]; 1]),
        ];

        for right in rights {
            assert_eq!(
                left.broadcast(&right, f32::add),
                Err(TensorError::Shape),
                "broadcast rejects {:?}, which has more axes than {:?}",
                right.shape,
                left.shape
            );
        }
    }

    #[test]
    fn growing_left() {
        let vector = Tensor::from([0.0; 3]);
        let scalar = Tensor::from(0.0);
        let pairs = [
            (&vector, Tensor::from([[0.0; 1]; 3])),
            (&vector, Tensor::from([[0.0; 3]; 1])),
            (&scalar, Tensor::from([0.0; 3])),
            (&scalar, Tensor::from([0.0; 1])),
        ];

        for (left, right) in pairs {
            assert_eq!(
                left.broadcast(&right, f32::add),
                Err(TensorError::Shape),
                "broadcast rejects {:?}, which would grow {:?}",
                right.shape,
                left.shape
            );
        }
    }
}
