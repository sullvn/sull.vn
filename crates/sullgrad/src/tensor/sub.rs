use std::ops::Sub;

use super::Tensor;
use crate::error::TensorError;

impl Sub<&Tensor> for &Tensor {
    type Output = Result<Tensor, TensorError>;

    fn sub(self, rhs: &Tensor) -> Self::Output {
        self + &-rhs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math;

    #[test]
    fn sub() {
        let left = Tensor::from([10.0, 20.0]);
        let right = Tensor::from([1.0, 2.0]);

        assert_eq!(
            &left - &right,
            Ok(Tensor::from([9.0, 18.0])),
            "each element is the difference of the elements at its position"
        );
    }

    #[test]
    fn gradient() {
        let left = Tensor::from([10.0, 20.0]);
        let right = Tensor::from([1.0, 2.0]);
        let weights = Tensor::from([7.0, 8.0]);
        let difference = (&left - &right).unwrap();
        let loss = (&difference * &weights).unwrap().sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *left.grad(),
            math::Tensor::from([7.0, 8.0]),
            "raising a left element raises the difference by as much"
        );
        assert_eq!(
            *right.grad(),
            math::Tensor::from([-7.0, -8.0]),
            "raising a right element lowers the difference by as much"
        );
    }
}
