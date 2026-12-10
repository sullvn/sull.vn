#[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
struct Tensor {
    data: Box<[f32]>,
    shape: Box<[usize]>,
}

impl Tensor {
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    fn matmul(&self, other: &Self) -> Result<Self, ()> {
        let is_mismatched_inner_dim = self.shape.last() != other.shape.first();
        if is_mismatched_inner_dim {
            return Err(());
        }

        // TODO: Figure out how tensors multiply above two dimensions
        let (Some(&rows_n), Some(&cols_n), Some(&inner_n)) =
            (self.shape.first(), other.shape.last(), self.shape.last())
        else {
            return Err(());
        };

        let mut result = Self {
            data: vec![0.0; rows_n * cols_n].into_boxed_slice(),
            shape: vec![rows_n, cols_n].into_boxed_slice(),
        };

        for r in 0usize..rows_n {
            for c in 0usize..cols_n {
                let mut sum: f32 = 0.0;

                // Inputs
                for i in 0usize..inner_n {
                    let left = self.data.get(r * inner_n + i).ok_or(())?;
                    let right = other.data.get(i * cols_n + c).ok_or(())?;

                    let summand: f32 = left * right;
                    sum += summand;
                }

                let dst = result.data.get_mut(r * cols_n + c).ok_or(())?;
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

    fn tensor(shape: &[usize], data: &[f32]) -> Tensor {
        Tensor {
            data: data.into(),
            shape: shape.into(),
        }
    }
}
