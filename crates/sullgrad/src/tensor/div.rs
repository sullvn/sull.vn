use std::ops::Div;

use super::Tensor;
use crate::error::TensorError;

impl Div<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn div(self, rhs: &Tensor) -> Self::Output {
        self.broadcast(rhs, f32::div)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn div() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[10.0, 20.0], [30.0, 40.0]]);

        assert_eq!(
            &left / &right,
            Ok(Tensor::from([[0.1, 0.1], [0.1, 0.1]])),
            "each element is the quotient of the elements at its position"
        );
    }
}
