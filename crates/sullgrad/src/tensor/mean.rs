use num_traits::AsPrimitive;

use super::Tensor;

impl Tensor {
    ///
    /// The mean of every element, as `x.mean()` gives in
    /// `PyTorch`
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn mean(&self) -> Self {
        let sum: f32 = self.data.iter().sum();
        let elements_n: f32 = self.data.len().as_();

        Self::from(sum / elements_n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector() {
        assert_eq!(
            Tensor::from([1.0, 2.0, 6.0]).mean(),
            Tensor::from(3.0),
            "the mean of a vector is a single number"
        );
    }

    #[test]
    fn matrix() {
        assert_eq!(
            Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 9.0]]).mean(),
            Tensor::from(4.0),
            "every element counts, whatever the shape"
        );
    }

    #[test]
    fn no_elements() {
        let mean = Tensor::from([0.0; 0]).mean();

        assert_eq!(*mean.shape, [], "the mean is still a single number");
        assert!(
            mean.data.iter().all(|x| x.is_nan()),
            "the mean of no elements is NaN"
        );
    }
}
