use super::Tensor;

impl Tensor {
    ///
    /// Element-wise `e`, raised to the power of each element.
    ///
    /// Mirrors the function signature of [`f32::exp`].
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn exp(&self) -> Self {
        self.map(f32::exp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.exp(),
            Tensor::from([1.0_f32.exp(), 2.0_f32.exp()]),
            "each element is the exponential of the element at its position"
        );
    }
}
