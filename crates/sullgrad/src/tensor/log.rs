use super::Tensor;

impl Tensor {
    ///
    /// Element-wise logarithm, base `e`, of each element.
    ///
    /// Named after `PyTorch`'s `Tensor.log`. Rust calls
    /// it [`f32::ln`].
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn log(&self) -> Self {
        self.map(f32::ln)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.log(),
            Tensor::from([1.0_f32.ln(), 2.0_f32.ln()]),
            "each element is the natural logarithm of the element at its position"
        );
    }
}
