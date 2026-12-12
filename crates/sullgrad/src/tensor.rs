use std::iter::zip;
use std::ops::{Add, Mul, Sub};

use crate::error::TensorError;

///
/// A grid of numbers with any number of dimensions.
///
/// `data` holds them row by row, so its length is
/// always the product of `shape`.
///
#[derive(Debug, PartialEq)]
struct Tensor {
    data: Box<[f32]>,
    shape: Box<[usize]>,
}

impl Tensor {
    ///
    /// Matrix multiplication of two tensors.
    ///
    /// WARNING: This currently only supports 2D tensors.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    fn matmul(&self, other: &Self) -> Result<Self, TensorError> {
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

    ///
    /// Transpose the tensor, the rows becoming columns and vice versa.
    ///
    /// WARNING: This currently only supports 2D tensors.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    fn transpose(&self) -> Result<Self, ()> {
        let (Some(&rows_n), Some(&cols_n)) = (self.shape.first(), self.shape.last()) else {
            return Err(());
        };

        let mut result = Self {
            data: vec![0.0; rows_n * cols_n].into_boxed_slice(),
            shape: vec![cols_n, rows_n].into_boxed_slice(),
        };

        for r in 0..rows_n {
            for c in 0..cols_n {
                let src = self.data.get(r * cols_n + c).ok_or(())?;
                let dst = result.data.get_mut(c * rows_n + r).ok_or(())?;

                *dst = *src;
            }
        }

        Ok(result)
    }

    ///
    /// Sum a tensor along an axis, removing that axis.
    ///
    /// Supports tensors of any dimension.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    fn sum(&self, axis: usize) -> Result<Self, ()> {
        let outer_n: usize = self.shape.get(..axis).ok_or(())?.iter().product();
        let axis_n = *self.shape.get(axis).ok_or(())?;
        let inner_n: usize = self.shape.get(axis + 1..).ok_or(())?.iter().product();

        let mut shape_vec = self.shape.to_vec();
        shape_vec.remove(axis);
        let shape = shape_vec.into_boxed_slice();

        let mut data = vec![0.0; outer_n * inner_n].into_boxed_slice();

        for o in 0..outer_n {
            for a in 0..axis_n {
                for i in 0..inner_n {
                    let src = self.data.get((o * axis_n + a) * inner_n + i).ok_or(())?;
                    let dst = data.get_mut(o * inner_n + i).ok_or(())?;

                    *dst += *src;
                }
            }
        }

        Ok(Self { data, shape })
    }

    ///
    /// Element-wise `e`, raised to the power of each element.
    ///
    /// Mirrors the function signature of [`f64::exp`].
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    fn exp(&self) -> Self {
        self.map(f32::exp)
    }

    ///
    /// Element-wise logarithm, base `e`, of each element.
    ///
    /// Mirrors the function signature of [`f64::ln`].
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    fn ln(&self) -> Self {
        self.map(f32::ln)
    }

    ///
    /// Element-wise tanh of each element.
    ///
    /// Mirrors the function signature of [`f64::tanh`].
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    fn tanh(&self) -> Self {
        self.map(f32::tanh)
    }

    /// Map over the tensor elements
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    fn map(&self, mut f: impl FnMut(f32) -> f32) -> Self {
        Self {
            data: self.data.iter().map(|x| f(*x)).collect(),
            shape: self.shape.clone(),
        }
    }

    ///
    /// Broadcast an element-wise binary operation over two tensors.
    ///
    /// The right-hand side operand can either be a tensor of
    /// the same shape, or a valid vector operand.
    ///
    fn broadcast(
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

impl Add<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn add(self, rhs: &Tensor) -> Self::Output {
        self.broadcast(rhs, |s, r| s + r)
    }
}

impl Mul<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn mul(self, rhs: &Tensor) -> Self::Output {
        self.broadcast(rhs, |s, r| s * r)
    }
}

impl Sub<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn sub(self, rhs: &Tensor) -> Self::Output {
        self.broadcast(rhs, |s, r| s - r)
    }
}

impl From<f32> for Tensor {
    fn from(value: f32) -> Self {
        Self {
            data: [value].into(),
            shape: [].into(),
        }
    }
}

impl<const N: usize> From<[f32; N]> for Tensor {
    fn from(values: [f32; N]) -> Self {
        Self {
            data: values.into(),
            shape: [N].into(),
        }
    }
}

impl<const R: usize, const C: usize> From<[[f32; C]; R]> for Tensor {
    fn from(rows: [[f32; C]; R]) -> Self {
        Self {
            data: rows.as_flattened().into(),
            shape: [R, C].into(),
        }
    }
}

impl<const A: usize, const B: usize, const C: usize> From<[[[f32; C]; B]; A]> for Tensor {
    fn from(blocks: [[[f32; C]; B]; A]) -> Self {
        Self {
            data: blocks.as_flattened().as_flattened().into(),
            shape: [A, B, C].into(),
        }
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
    fn matmul_inner_dimension_mismatch() {
        let left = Tensor::from([[0.0; 3]; 2]);
        let right = Tensor::from([[0.0; 2]; 4]);

        assert_eq!(
            left.matmul(&right),
            Err(TensorError::Shape),
            "matmul rejects a left column count that differs from the right's rows"
        );
    }

    #[test]
    fn transpose() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            x.transpose(),
            Ok(Tensor::from([[1.0, 4.0], [2.0, 5.0], [3.0, 6.0]])),
            "the rows become the columns"
        );
    }

    #[test]
    fn transpose_twice() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let x_t = x.transpose().unwrap();

        assert_eq!(x_t.transpose(), Ok(x), "transposing twice changes nothing");
    }

    #[test]
    fn add_scalar() {
        let left = Tensor::from(1.0);
        let right = Tensor::from([1.0, 2.0]);

        assert_eq!(
            &left + &right,
            Err(TensorError::Shape),
            "add rejects a left without dimensions"
        );
    }

    #[test]
    fn add() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[10.0, 20.0], [30.0, 40.0]]);

        assert_eq!(
            &left + &right,
            Ok(Tensor::from([[11.0, 22.0], [33.0, 44.0]])),
            "each value is the sum of the values at its position"
        );
    }

    #[test]
    fn add_vector() {
        let matrix = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let vector = Tensor::from([10.0, 20.0, 30.0]);

        assert_eq!(
            &matrix + &vector,
            Ok(Tensor::from([[11.0, 22.0, 33.0], [14.0, 25.0, 36.0]])),
            "the vector is added to each row"
        );
    }

    #[test]
    fn add_mismatch() {
        let left = Tensor::from([[0.0; 3]; 2]);
        let right = Tensor::from([[0.0; 2]; 3]);

        assert_eq!(
            &left + &right,
            Err(TensorError::Shape),
            "add rejects matrices whose shapes differ"
        );
    }

    #[test]
    fn mul() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[10.0, 20.0], [30.0, 40.0]]);

        assert_eq!(
            &left * &right,
            Ok(Tensor::from([[10.0, 40.0], [90.0, 160.0]])),
            "each value is the product of the values at its position"
        );
    }

    #[test]
    fn sub() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[10.0, 20.0], [30.0, 40.0]]);

        assert_eq!(
            &left - &right,
            Ok(Tensor::from([[-9.0, -18.0], [-27.0, -36.0]])),
            "each value is the difference of the values at its position"
        );
    }

    #[test]
    fn sum_first() {
        assert_eq!(
            tensor_2x3x2().sum(0),
            Ok(Tensor::from([[8.0, 10.0], [12.0, 14.0], [16.0, 18.0]])),
            "each value is the sum along the first axis"
        );
    }

    #[test]
    fn sum_middle() {
        assert_eq!(
            tensor_2x3x2().sum(1),
            Ok(Tensor::from([[9.0, 12.0], [27.0, 30.0]])),
            "each value is the sum along the middle axis"
        );
    }

    #[test]
    fn sum_last() {
        assert_eq!(
            tensor_2x3x2().sum(2),
            Ok(Tensor::from([[3.0, 7.0, 11.0], [15.0, 19.0, 23.0]])),
            "each value is the sum along the last axis"
        );
    }

    #[test]
    fn sum_invalid() {
        assert_eq!(
            tensor_2x3x2().sum(3),
            Err(()),
            "sum rejects an axis the tensor doesn't have"
        );
    }

    #[test]
    fn exp() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.exp(),
            Tensor::from([1.0_f32.exp(), 2.0_f32.exp()]),
            "each value is the exponential of the value at its position"
        );
    }

    #[test]
    fn ln() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.ln(),
            Tensor::from([1.0_f32.ln(), 2.0_f32.ln()]),
            "each value is the natural logarithm of the value at its position"
        );
    }

    #[test]
    fn tanh() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.tanh(),
            Tensor::from([1.0_f32.tanh(), 2.0_f32.tanh()]),
            "each value is the hyperbolic tangent of the value at its position"
        );
    }

    #[test]
    fn from_scalar() {
        let x = Tensor::from(7.0);

        assert!(x.shape.is_empty(), "a number has no dimensions");
        assert_eq!(*x.data, [7.0], "a number is the only element");
    }

    #[test]
    fn from_vector() {
        let x = Tensor::from([1.0, 2.0, 3.0]);

        assert_eq!(*x.shape, [3], "an array has one dimension");
        assert_eq!(*x.data, [1.0, 2.0, 3.0], "an array keeps its order");
    }

    #[test]
    fn from_matrix() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(*x.shape, [2, 3], "the shape is rows, then columns");
        assert_eq!(
            *x.data,
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            "rows are stored one after another"
        );
    }

    #[test]
    fn from_three_dimensions() {
        let x = Tensor::from([[[1.0, 2.0], [3.0, 4.0]], [[5.0, 6.0], [7.0, 8.0]]]);

        assert_eq!(*x.shape, [2, 2, 2], "the shape reads from the outside in");
        assert_eq!(
            *x.data,
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
            "matrices are stored one after another"
        );
    }

    #[test]
    fn from_empty() {
        let x = Tensor::from([[0.0; 3]; 0]);

        assert_eq!(*x.shape, [0, 3], "an empty array keeps its inner length");
        assert!(x.data.is_empty(), "an empty array has no elements");
    }

    fn tensor_2x3x2() -> Tensor {
        Tensor::from([
            [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]],
            [[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]],
        ])
    }
}
