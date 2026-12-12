use super::Tensor;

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
    fn scalar() {
        let x = Tensor::from(7.0);

        assert!(x.shape.is_empty(), "a number has no dimensions");
        assert_eq!(*x.data, [7.0], "a number is the only element");
    }

    #[test]
    fn vector() {
        let x = Tensor::from([1.0, 2.0, 3.0]);

        assert_eq!(*x.shape, [3], "an array has one dimension");
        assert_eq!(*x.data, [1.0, 2.0, 3.0], "an array keeps its order");
    }

    #[test]
    fn matrix() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(*x.shape, [2, 3], "the shape is rows, then columns");
        assert_eq!(
            *x.data,
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            "rows are stored one after another"
        );
    }

    #[test]
    fn three_dimensions() {
        let x = Tensor::from([[[1.0, 2.0], [3.0, 4.0]], [[5.0, 6.0], [7.0, 8.0]]]);

        assert_eq!(*x.shape, [2, 2, 2], "the shape reads from the outside in");
        assert_eq!(
            *x.data,
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0],
            "matrices are stored one after another"
        );
    }

    #[test]
    fn empty() {
        let x = Tensor::from([[0.0; 3]; 0]);

        assert_eq!(*x.shape, [0, 3], "an empty array keeps its inner length");
        assert!(x.data.is_empty(), "an empty array has no elements");
    }
}
