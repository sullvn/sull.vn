use rand::{Rng, RngExt};
use rand_distr::StandardNormal;

use super::Tensor;

impl Tensor {
    ///
    /// A tensor of the given shape, with each element
    /// drawn from the normal distribution with mean 0
    /// and variance 1.
    ///
    /// `Tensor::randn([27, 10], &mut rng)` is
    /// `torch.randn((27, 10), generator=g)` in `PyTorch`.
    ///
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(crate) fn randn<const N: usize>(shape: [usize; N], rng: &mut impl Rng) -> Self {
        Self::from_fn(shape, |_| rng.sample(StandardNormal))
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;

    #[test]
    fn shape() {
        let x = Tensor::randn([2, 3], &mut seeded(1));

        assert_eq!(*x.shape, [2, 3], "the shape is the one asked for");
        assert_eq!(x.data.len(), 6, "every position gets an element");
    }

    #[test]
    fn repeatable() {
        assert_eq!(
            Tensor::randn([2, 3], &mut seeded(1)),
            Tensor::randn([2, 3], &mut seeded(1)),
            "the same seed gives the same tensor"
        );
    }

    #[test]
    fn continues() {
        let mut rng = seeded(1);

        assert_ne!(
            Tensor::randn([2, 3], &mut rng),
            Tensor::randn([2, 3], &mut rng),
            "a second tensor continues where the first stopped"
        );
    }

    /// A source of chance that repeats for each `seed`
    fn seeded(seed: u64) -> SmallRng {
        SmallRng::seed_from_u64(seed)
    }
}
