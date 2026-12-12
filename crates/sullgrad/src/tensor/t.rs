use std::mem;

use super::Tensor;

impl Tensor {
    ///
    /// Transpose the tensor, the rows becoming columns and vice versa.
    ///
    /// Swaps the last two axes, so each matrix in a batch
    /// is transposed. A tensor with fewer than two axes
    /// comes back unchanged.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn t(&self) -> Self {
        let row_axis = self.shape.len().saturating_sub(2);

        // Fibers along the rows' axis are the columns, which become the rows
        let mut data = Vec::with_capacity(self.data.len());
        self.fibers(row_axis).for_each(|fiber| data.extend(fiber));

        let mut shape = self.shape.clone();
        if let [.., rows_n, cols_n] = &mut *shape {
            mem::swap(rows_n, cols_n);
        }

        Self {
            data: data.into(),
            shape,
        }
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
            Tensor::from([[1.0, 4.0], [2.0, 5.0], [3.0, 6.0]]),
            "the rows become the columns"
        );
    }

    #[test]
    fn twice() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(x.t().t(), x, "transposing twice changes nothing");
    }

    #[test]
    fn batch() {
        let x = Tensor::from([[[1.0, 2.0], [3.0, 4.0]], [[5.0, 6.0], [7.0, 8.0]]]);

        assert_eq!(
            x.t(),
            Tensor::from([[[1.0, 3.0], [2.0, 4.0]], [[5.0, 7.0], [6.0, 8.0]]]),
            "each matrix in a batch is transposed on its own"
        );
    }

    #[test]
    fn vector() {
        let x = Tensor::from([1.0, 2.0, 3.0]);

        assert_eq!(x.t(), x, "a vector has no rows and columns to swap");
    }

    #[test]
    fn scalar() {
        let x = Tensor::from(7.0);

        assert_eq!(x.t(), x, "a number has no rows and columns to swap");
    }

    #[test]
    fn empty() {
        let no_rows = Tensor::from([[0.0; 3]; 0]);
        let no_columns = Tensor::from([[0.0; 0]; 3]);

        assert_eq!(no_rows.t(), no_columns, "no rows become no columns");
        assert_eq!(no_columns.t(), no_rows, "no columns become no rows");
    }
}
