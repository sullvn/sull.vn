use std::ops::Sub;

use super::Tensor;
use crate::error::TensorError;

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
    fn sub() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[10.0, 20.0], [30.0, 40.0]]);

        assert_eq!(
            &left - &right,
            Ok(Tensor::from([[-9.0, -18.0], [-27.0, -36.0]])),
            "each value is the difference of the values at its position"
        );
    }
}
