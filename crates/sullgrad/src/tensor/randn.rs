use rand::Rng;

use super::Tensor;
use crate::math;

impl Tensor {
    ///
    /// A tensor of the given shape, with each element
    /// drawn from the normal distribution with mean 0
    /// and variance 1.
    ///
    /// `Tensor::randn([27, 10], &mut rng)` is
    /// `torch.randn((27, 10), generator=g)` in `PyTorch`.
    ///
    pub fn randn(shape: impl Into<Box<[usize]>>, rng: &mut impl Rng) -> Self {
        math::Tensor::randn(shape, rng).into()
    }
}
