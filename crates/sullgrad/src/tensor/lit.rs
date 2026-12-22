use super::Tensor;
use crate::math;

impl<T: Into<math::Tensor>> From<T> for Tensor {
    fn from(data: T) -> Self {
        Self::new(data.into(), None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            *x.grad(),
            math::Tensor::from([0.0, 0.0]),
            "a tensor starts with a gradient of zero"
        );
    }
}
