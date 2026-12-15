use std::ops::Neg;

use super::Tensor;

impl Neg for &Tensor {
    type Output = Tensor;

    /// Negation of every element of the tensor
    fn neg(self) -> Self::Output {
        self.map(f32::neg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neg() {
        let x = Tensor::from([[1.0, -2.0], [0.5, -4.0]]);

        assert_eq!(
            -&x,
            Tensor::from([[-1.0, 2.0], [-0.5, 4.0]]),
            "each element changes its sign"
        );
    }
}
