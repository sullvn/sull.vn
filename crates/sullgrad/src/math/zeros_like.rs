use super::Tensor;

impl Tensor {
    /// A tensor of zeros in this tensor's shape, as `torch.zeros_like(x)` gives in `PyTorch`
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn zeros_like(&self) -> Self {
        self.map(|_| 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeros_like() {
        let x = Tensor::from([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);

        assert_eq!(
            x.zeros_like(),
            Tensor::from([[0.0; 3]; 2]),
            "every element is zero, under the same shape"
        );
    }
}
