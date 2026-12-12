use super::Tensor;

impl Tensor {
    ///
    /// Sum a tensor along an axis, removing that axis.
    ///
    /// Supports tensors of any dimension.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn sum(&self, axis: usize) -> Result<Self, ()> {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_axis() {
        assert_eq!(
            tensor_2x3x2().sum(0),
            Ok(Tensor::from([[8.0, 10.0], [12.0, 14.0], [16.0, 18.0]])),
            "each value is the sum along the first axis"
        );
    }

    #[test]
    fn middle_axis() {
        assert_eq!(
            tensor_2x3x2().sum(1),
            Ok(Tensor::from([[9.0, 12.0], [27.0, 30.0]])),
            "each value is the sum along the middle axis"
        );
    }

    #[test]
    fn last_axis() {
        assert_eq!(
            tensor_2x3x2().sum(2),
            Ok(Tensor::from([[3.0, 7.0, 11.0], [15.0, 19.0, 23.0]])),
            "each value is the sum along the last axis"
        );
    }

    #[test]
    fn missing_axis() {
        assert_eq!(
            tensor_2x3x2().sum(3),
            Err(()),
            "sum rejects an axis the tensor doesn't have"
        );
    }

    fn tensor_2x3x2() -> Tensor {
        Tensor::from([
            [[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]],
            [[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]],
        ])
    }
}
