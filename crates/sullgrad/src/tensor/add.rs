use std::ops::Add;

use super::Tensor;
use crate::error::TensorError;

impl Add<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn add(self, rhs: &Tensor) -> Self::Output {
        self.broadcast(rhs, |s, r| s + r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() {
        let left = Tensor::from([[1.0, 2.0], [3.0, 4.0]]);
        let right = Tensor::from([[10.0, 20.0], [30.0, 40.0]]);

        assert_eq!(
            &left + &right,
            Ok(Tensor::from([[11.0, 22.0], [33.0, 44.0]])),
            "each value is the sum of the values at its position"
        );
    }
}
