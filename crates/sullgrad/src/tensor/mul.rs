use std::ops::Mul;

use super::Tensor;
use crate::error::TensorError;

impl Mul<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn mul(self, rhs: &Tensor) -> Self::Output {
        self.broadcast(rhs, f32::mul)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[10.0, 20.0], [30.0, 40.0]]);

        assert_eq!(
            &left * &right,
            Ok(Tensor::from([[10.0, 40.0], [90.0, 160.0]])),
            "each element is the product of the elements at its position"
        );
    }
}
