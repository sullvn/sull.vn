use rand::Rng;
use sullgrad::{Tensor, TensorError};

///
/// A multilayer perceptron that reads 3 characters
/// and scores each character as the next one.
///
/// Each sample is 3 characters and the one that
/// follows, with `.` marking both ends of a word.
/// The word "emma" makes 5 samples:
///
/// ```text
/// reads     ...  ..e  .em  emm  mma
/// follows   e    m    m    a    .
/// ```
///
/// There are 27 characters, the 26 letters and `.`.
/// `c` holds 10 numbers for each, so 3 characters
/// make 30 inputs to a hidden layer of 200 neurons,
/// `w1` and `b1`. An output layer, `w2` and `b2`,
/// gives the 27 scores.
///
#[derive(Debug)]
pub(crate) struct Mlp {
    c: Tensor,
    w1: Tensor,
    b1: Tensor,
    w2: Tensor,
    b2: Tensor,
}

impl Mlp {
    /// Creates a network with every parameter drawn from `rng`
    pub(crate) fn new(rng: &mut impl Rng) -> Self {
        Self {
            c: Tensor::randn([27, 10], rng),
            w1: Tensor::randn([30, 200], rng),
            b1: Tensor::randn([200], rng),
            w2: Tensor::randn([200, 27], rng),
            b2: Tensor::randn([27], rng),
        }
    }

    ///
    /// The network's scores for a batch, as `model(Xb)`
    /// gives in `PyTorch`.
    ///
    /// Each row of `xb` holds the 3 characters of one
    /// sample. Each row of the result holds that
    /// sample's 27 scores.
    ///
    pub(crate) fn forward(&self, xb: &Tensor) -> Result<Tensor, TensorError> {
        let [batch_n, _] = *xb.shape() else {
            return Err(TensorError::Shape);
        };

        let emb = self.c.get(xb)?;
        let embcat = emb.into_shape([batch_n, 30])?;
        let hpreact = (&embcat.matmul(&self.w1)? + &self.b1)?;
        let h = hpreact.tanh();
        let logits = (&h.matmul(&self.w2)? + &self.b2)?;

        Ok(logits)
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::SmallRng;

    use super::*;

    #[test]
    fn forward() {
        let mlp = Mlp {
            c: Tensor::from([[0.5; 10], [-0.5; 10]]),
            w1: Tensor::from([[0.25]; 30]),
            b1: Tensor::from([0.25]),
            w2: Tensor::from([[1.0, -1.0]]),
            b2: Tensor::from([0.0, 0.5]),
        };
        let xb = Tensor::from([[0.0, 0.0, 1.0]]);

        //
        // Each character adds 10 products of 0.5 and
        // 0.25 to the hidden neuron, or takes them away.
        // Two add and one takes away, leaving 1.25.
        //
        // The numbers up to the `tanh` are halves,
        // quarters and eighths, which floats hold
        // exactly, so the scores can be compared with
        // `==`.
        //
        let h = (1.25_f32 + 0.25).tanh();

        assert_eq!(
            mlp.forward(&xb),
            Ok(Tensor::from([[h, 0.5 - h]])),
            "the scores follow from the parameters"
        );
    }

    #[test]
    fn not_a_batch() {
        let mlp = Mlp::new(&mut SmallRng::seed_from_u64(1));
        let batches = [Tensor::from([0.0; 3]), Tensor::from([[0.0; 2]])];

        for xb in batches {
            assert_eq!(
                mlp.forward(&xb),
                Err(TensorError::Shape),
                "forward rejects a batch of shape {:?}",
                xb.shape()
            );
        }
    }

    #[test]
    fn not_a_character() {
        let mlp = Mlp::new(&mut SmallRng::seed_from_u64(1));

        assert_eq!(
            mlp.forward(&Tensor::from([[0.0, 0.0, 27.0]])),
            Err(TensorError::Index),
            "forward rejects 27, as the last character is 26"
        );
    }
}
