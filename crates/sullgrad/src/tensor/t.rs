use super::Tensor;

impl Tensor {
    ///
    /// Transpose the tensor, the rows becoming columns and vice versa.
    ///
    /// WARNING: This currently only supports 2D tensors.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn t(&self) -> Result<Self, ()> {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            x.t(),
            Ok(Tensor::from([[1.0, 4.0], [2.0, 5.0], [3.0, 6.0]])),
            "the rows become the columns"
        );
    }

    #[test]
    fn twice() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        let x_t = x.t().unwrap();

        assert_eq!(x_t.t(), Ok(x), "transposing twice changes nothing");
    }
}
