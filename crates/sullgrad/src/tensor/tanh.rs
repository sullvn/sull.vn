use super::Tensor;

impl Tensor {
    ///
    /// The hyperbolic tangent of each element.
    ///
    /// Mirrors the function signature of [`f32::tanh`].
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn tanh(&self) -> Self {
        self.map(f32::tanh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tanh() {
        let x = Tensor::from([1.0, 2.0]);

        assert_eq!(
            x.tanh(),
            Tensor::from([1.0_f32.tanh(), 2.0_f32.tanh()]),
            "each element is the hyperbolic tangent of the element at its position"
        );
    }
}
