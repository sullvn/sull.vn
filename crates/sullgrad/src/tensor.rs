use std::iter::zip;
use std::ops::{Add, Mul, Sub};

use crate::error::TensorError;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matmul() {
        let left = tensor(&[2, 3], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let right = tensor(
            &[3, 4],
            &[
                1.0, 2.0, 3.0, 4.0, //
                5.0, 6.0, 7.0, 8.0, //
                9.0, 10.0, 11.0, 12.0,
            ],
        );
        let product = left.matmul(&right).unwrap();

        assert_eq!(
            *product.shape,
            [2, 4],
            "product has the left's rows and the right's columns"
        );
        assert_eq!(
            *product.data,
            [38.0, 44.0, 50.0, 56.0, 83.0, 98.0, 113.0, 128.0],
            "each value is the dot product of a left row and a right column"
        );
    }

    #[test]
    fn matmul_inner_dimension_mismatch() {
        let left = tensor(&[2, 3], &[0.0; 6]);
        let right = tensor(&[4, 2], &[0.0; 8]);

        assert!(
            left.matmul(&right).is_err(),
            "matmul rejects a left column count that differs from the right's rows"
        );
    }

    #[test]
    fn transpose() {
        let x = tensor(&[2, 3], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let x_t = x.transpose().unwrap();

        assert_eq!(
            *x_t.shape,
            [3, 2],
            "transpose flips the shape's rows and columns"
        );
        assert_eq!(
            *x_t.data,
            [1.0, 4.0, 2.0, 5.0, 3.0, 6.0],
            "transpose changes the order of the stored data"
        );
    }

    #[test]
    fn transpose_twice() {
        let x = tensor(&[2, 3], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let x_t_t = x.transpose().unwrap().transpose().unwrap();

        assert_eq!(
            *x_t_t.shape,
            [2, 3],
            "transpose twice results in no shape change"
        );
        assert_eq!(
            *x_t_t.data,
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            "transpose twice results in no data change"
        );
    }

    #[test]
    fn add_scalar() {
        let left = tensor(&[], &[1.0]);
        let right = tensor(&[2], &[1.0, 2.0]);

        assert!(
            (&left + &right).is_err(),
            "add rejects a tensor without dimensions"
        );
    }

    #[test]
    fn add() {
        let left = tensor(&[2, 3], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let right = tensor(&[2, 3], &[10.0, 20.0, 30.0, 40.0, 50.0, 60.0]);
        let sum = (&left + &right).unwrap();

        assert_eq!(*sum.shape, [2, 3], "sum keeps the operands' shape");
        assert_eq!(
            *sum.data,
            [11.0, 22.0, 33.0, 44.0, 55.0, 66.0],
            "each value is the sum of the values at its position"
        );
    }

    #[test]
    fn add_vector() {
        let matrix = tensor(&[2, 3], &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let vector = tensor(&[3], &[10.0, 20.0, 30.0]);
        let sum = (&matrix + &vector).unwrap();

        assert_eq!(*sum.shape, [2, 3], "sum keeps the matrix's shape");
        assert_eq!(
            *sum.data,
            [11.0, 22.0, 33.0, 14.0, 25.0, 36.0],
            "the vector is added to each row"
        );
    }

    #[test]
    fn add_mismatch() {
        let left = tensor(&[2, 3], &[0.0; 6]);
        let right = tensor(&[3, 2], &[0.0; 6]);

        assert!(
            (&left + &right).is_err(),
            "add rejects matrices whose shapes differ"
        );
    }

    #[test]
    fn mul() {
        let left = tensor(&[2, 2], &[1.0, 2.0, 3.0, 4.0]);
        let right = tensor(&[2, 2], &[10.0, 20.0, 30.0, 40.0]);
        let product = (&left * &right).unwrap();

        assert_eq!(
            *product.data,
            [10.0, 40.0, 90.0, 160.0],
            "each value is the product of the values at its position"
        );
    }

    #[test]
    fn sub() {
        let left = tensor(&[2, 2], &[1.0, 2.0, 3.0, 4.0]);
        let right = tensor(&[2, 2], &[10.0, 20.0, 30.0, 40.0]);
        let difference = (&left - &right).unwrap();

        assert_eq!(
            *difference.data,
            [-9.0, -18.0, -27.0, -36.0],
            "each value is the difference of the values at its position"
        );
    }

    #[test]
    fn sum_first() {
        let sum = tensor_2x3x2().sum(0).unwrap();

        assert_eq!(*sum.shape, [3, 2], "sum removes the first axis");
        assert_eq!(
            *sum.data,
            [8.0, 10.0, 12.0, 14.0, 16.0, 18.0],
            "each value is the sum along the first axis"
        );
    }

    #[test]
    fn sum_middle() {
        let sum = tensor_2x3x2().sum(1).unwrap();

        assert_eq!(*sum.shape, [2, 2], "sum removes the middle axis");
        assert_eq!(
            *sum.data,
            [9.0, 12.0, 27.0, 30.0],
            "each value is the sum along the middle axis"
        );
    }

    #[test]
    fn sum_last() {
        let sum = tensor_2x3x2().sum(2).unwrap();

        assert_eq!(*sum.shape, [2, 3], "sum removes the last axis");
        assert_eq!(
            *sum.data,
            [3.0, 7.0, 11.0, 15.0, 19.0, 23.0],
            "each value is the sum along the last axis"
        );
    }

    #[test]
    fn sum_invalid() {
        assert!(
            tensor_2x3x2().sum(3).is_err(),
            "sum rejects an axis the tensor doesn't have"
        );
    }

    #[test]
    fn exp() {
        let x = tensor(&[2], &[1.0, 2.0]);

        assert_eq!(
            *x.exp().data,
            [1.0_f32.exp(), 2.0_f32.exp()],
            "each value is the exponential of the value at its position"
        );
    }

    #[test]
    fn ln() {
        let x = tensor(&[2], &[1.0, 2.0]);

        assert_eq!(
            *x.ln().data,
            [1.0_f32.ln(), 2.0_f32.ln()],
            "each value is the natural logarithm of the value at its position"
        );
    }

    #[test]
    fn tanh() {
        let x = tensor(&[2], &[1.0, 2.0]);

        assert_eq!(
            *x.tanh().data,
            [1.0_f32.tanh(), 2.0_f32.tanh()],
            "each value is the hyperbolic tangent of the value at its position"
        );
    }

    fn tensor_2x3x2() -> Tensor {
        tensor(
            &[2, 3, 2],
            &[
                1.0, 2.0, //
                3.0, 4.0, //
                5.0, 6.0, //
                //
                7.0, 8.0, //
                9.0, 10.0, //
                11.0, 12.0,
            ],
        )
    }

    fn tensor(shape: &[usize], data: &[f32]) -> Tensor {
        Tensor {
            data: data.into(),
            shape: shape.into(),
        }
    }
}
