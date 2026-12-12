use super::Tensor;

impl Tensor {
    ///
    /// Every fiber along `axis`.
    ///
    /// A fiber is a line of elements through the
    /// tensor, as tensor maths defines it. Along a
    /// fiber, the index on `axis` moves, counting up
    /// from 0, while every other index is held still.
    /// Each way of holding the other indices still
    /// gives a fiber of its own.
    ///
    /// A matrix's elements are at `(row, column)`.
    /// Along axis 0 the row moves and the column is
    /// held still, so the fibers are the columns.
    /// Along axis 1 the column moves, so the fibers
    /// are the rows:
    ///
    /// ```text
    /// x            1 2 3
    ///              4 5 6
    ///
    /// x.fibers(0)  [1, 4] [2, 5] [3, 6]
    /// x.fibers(1)  [1, 2, 3] [4, 5, 6]
    /// ```
    ///
    /// So where does the element at `(i, j, k)` go
    /// along axis 1? The index that moves, `j`, is its
    /// place in a fiber. The indices held still, `i`
    /// and `k`, pick the fiber. Here `x` has shape
    /// `[2, 3, 2]`, drawn as two matrices side by side:
    ///
    /// ```text
    /// x            1 2     7  8
    ///              3 4     9 10
    ///              5 6    11 12
    ///
    /// x.fibers(1)  [1, 3, 5]      i = 0, k = 0
    ///              [2, 4, 6]      i = 0, k = 1
    ///              [7, 9, 11]     i = 1, k = 0
    ///              [8, 10, 12]    i = 1, k = 1
    /// ```
    ///
    /// The 10 is at `(1, 1, 1)`, so it's element 1 of
    /// the last fiber. Fibers come in the order of the
    /// indices held still, with the last one counting
    /// up fastest.
    ///
    /// An axis the tensor doesn't have counts as an
    /// axis of length 1, so each element is its own
    /// fiber.
    ///
    pub(super) fn fibers(&self, axis: usize) -> impl Iterator<Item = impl Iterator<Item = f32>> {
        let mut lengths = self.shape.iter().copied();
        let outer_n: usize = lengths.by_ref().take(axis).product();
        let axis_n = lengths.next().unwrap_or(1);
        let inner_n: usize = lengths.product();
        let block_n = axis_n * inner_n;

        let elements = self.data.iter().copied();
        let fiber = move |start| elements.clone().skip(start).step_by(inner_n).take(axis_n);

        (0..outer_n)
            .flat_map(move |block| block * block_n..block * block_n + inner_n)
            .map(fiber)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_axis() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            fibers(&x, 0),
            [[1.0, 4.0], [2.0, 5.0], [3.0, 6.0]],
            "fibers along a matrix's first axis are its columns"
        );
    }

    #[test]
    fn last_axis() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            fibers(&x, 1),
            [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]],
            "fibers along a matrix's last axis are its rows"
        );
    }

    #[test]
    fn middle_axis() {
        let x = Tensor::from([
            [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]],
            [[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]],
        ]);

        assert_eq!(
            fibers(&x, 1),
            [
                [1.0, 3.0, 5.0],
                [2.0, 4.0, 6.0],
                [7.0, 9.0, 11.0],
                [8.0, 10.0, 12.0],
            ],
            "fibers along a middle axis stay inside their block"
        );
    }

    #[test]
    fn missing_axis() {
        let x = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);

        assert_eq!(
            fibers(&x, 2),
            [[1.0], [2.0], [3.0], [4.0]],
            "each element is its own fiber along an axis the tensor doesn't have"
        );
    }

    #[test]
    fn empty_axis() {
        let x = Tensor::from([[0.0; 3]; 0]);

        assert_eq!(
            fibers(&x, 0),
            [[0.0; 0]; 3],
            "an empty axis still has a fiber for each column"
        );
    }

    #[test]
    fn empty_fibers() {
        let x = Tensor::from([[0.0; 0]; 3]);

        assert_eq!(
            fibers(&x, 0),
            [[0.0; 3]; 0],
            "a tensor without columns has no fibers down them"
        );
    }

    fn fibers(x: &Tensor, axis: usize) -> Vec<Vec<f32>> {
        x.fibers(axis).map(Iterator::collect).collect()
    }
}
