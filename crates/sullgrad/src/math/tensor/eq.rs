use super::Tensor;
use crate::error::TensorError;

impl Tensor {
    ///
    /// 1 where an element equals its partner in `other`,
    /// and 0 elsewhere, as `torch.eq(x, other)` gives in
    /// `PyTorch`.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn eq(&self, other: &Self) -> Result<Self, TensorError> {
        self.broadcast(other, |x, other_x| f32::from(x.total_cmp(&other_x).is_eq()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq() {
        let x = Tensor::from([[1.0, 5.0, 5.0], [6.0, 2.0, 4.0]]);
        let maxes = Tensor::from([[5.0], [6.0]]);

        assert_eq!(
            x.eq(&maxes),
            Ok(Tensor::from([[0.0, 1.0, 1.0], [1.0, 0.0, 0.0]])),
            "each element is compared with its partner"
        );
    }
}
