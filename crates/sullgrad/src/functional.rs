//! Functions on tensors, as `torch.nn.functional` holds in `PyTorch`

use crate::Tensor;
use crate::error::TensorError;
use crate::math::{self, Keep};

///
/// How wrong a model's guesses are, as
/// `F.cross_entropy(input, target)` gives in `PyTorch`.
///
/// Uses softmax.
///
/// Each row of `input` logits scores every class for one
/// sample, and `target` holds each sample's correct
/// class.
///
/// # Errors
///
/// - [`TensorError::Shape`] if `input` isn't a matrix,
///   or `target` doesn't hold one class for each of
///   its rows.
///
/// - [`TensorError::Index`] if `target` holds
///   something that isn't one of the classes.
///
pub fn cross_entropy(input: &Tensor, target: &Tensor) -> Result<Tensor, TensorError> {
    let [samples_n, classes_n] = *input.shape() else {
        return Err(TensorError::Shape);
    };

    if *target.shape() != [samples_n] {
        return Err(TensorError::Shape);
    }

    //
    // Shift logits so largest logit is 0, with the
    // rest being negative.
    //
    //     input    1000  1001  1002
    //     shifted    -2    -1     0
    //
    // This avoids floating-point overflowing later,
    // such as using `exp` on a logit above 88 in value.
    //
    // And importantly, it doesn't change the end loss
    // via the following exponential property:
    //
    //     exp(logit - shift) = exp(logit) / exp(shift)
    //
    // Later on when we compute probabilities via
    // dividing each `exp` by the sum of its row's
    // `exp`s, the shift cancels out:
    //
    //          exp(logit)       / exp(shift)
    //     -----------------------------------
    //      sum(exp(logit), ...) / exp(shift)
    //
    let shifted = (input - &input.max(1.keep()))?;

    //
    // Compute the log of each logit's probability,
    // where a probability is `exp(shifted) / sum`.
    //
    //     shifted       -2     -1      0
    //     exp(shifted)   0.14   0.37   1      sum 1.50
    //     probability    0.09   0.24   0.67
    //     log_probs     -2.41  -1.41  -0.41
    //
    // This avoids computing the probability itself, as
    // `exp` of a shifted logit below -104 rounds to 0,
    // and the log of 0 is negative infinity.
    //
    // Instead, we skip straight to the log via the
    // following logarithm properties:
    //
    //     ln(a / b)  = ln(a) - ln(b)
    //     ln(exp(a)) = a
    //
    // The division becomes a subtraction, and the `exp`
    // cancels out:
    //
    //     ln(exp(shifted) / sum) = shifted - ln(sum)
    //
    let sums = shifted.exp().sum(1.keep());
    let log_probs = (&shifted - &sums.ln())?;

    //
    // Pick out the log probability of each sample's
    // correct class. Multiplying by a one-hot row zeros
    // out the other classes, so the row's sum is the
    // one that's left.
    //
    // For two samples, with correct classes 1 and 2:
    //
    //     log_probs  -2.41  -1.41  -0.41
    //                -2.41  -1.41  -0.41
    //
    //     one_hot     0      1      0
    //                 0      0      1
    //
    //     product     0     -1.41   0      sum -1.41
    //                 0      0     -0.41   sum -0.41
    //
    let one_hot_target = one_hot(target.clone(), classes_n)?;
    let correct = (&log_probs * &one_hot_target)?.sum(1);

    //
    // The log of a probability is never above 0, so
    // negate the mean to get a loss that shrinks toward
    // 0 as guesses improve:
    //
    //     correct  -1.41  -0.41
    //     mean     -0.91
    //     loss      0.91
    //
    Ok(-&correct.mean())
}

///
/// `tensor` with each class replaced by a row of zeros
/// holding a single 1 at that class, as
/// `F.one_hot(tensor, num_classes)` gives in `PyTorch`:
///
/// ```text
/// tensor               2 0
///
/// one_hot(&tensor, 3)  0 0 1
///                      1 0 0
/// ```
///
pub(crate) fn one_hot(tensor: impl Into<Tensor>, classes_n: usize) -> Result<Tensor, TensorError> {
    //
    // Row `i` of this matrix is the row for class `i`.
    // Counting row by row, its ones are every element
    // whose index is a multiple of `classes_n + 1`:
    //
    //     0 1 2      1 0 0
    //     3 4 5      0 1 0
    //     6 7 8      0 0 1
    //
    let on_diagonal = |i| f32::from(i % (classes_n + 1) == 0);
    let rows = math::Tensor::from_fn([classes_n, classes_n], on_diagonal);

    let tensor = tensor.into();
    let classes = rows.get(tensor.data())?;

    Ok(Tensor::from(classes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_probabilities() {
        let input = Tensor::from([[0.0, 3.0_f32.ln()], [4.0_f32.ln(), 0.0]]);
        let target = Tensor::from([1.0, 0.0]);
        let loss = -(0.75_f32.ln() + 0.8_f32.ln()) / 2.0;

        assert_close(
            cross_entropy(&input, &target),
            loss,
            "the loss is the mean of -ln of each correct class's probability",
        );
    }

    #[test]
    fn no_preference() {
        let input = Tensor::from([[0.0; 27]; 2]);
        let target = Tensor::from([5.0, 26.0]);

        assert_close(
            cross_entropy(&input, &target),
            27.0_f32.ln(),
            "equal scores give every class the same probability",
        );
    }

    #[test]
    fn large_scores() {
        let input = Tensor::from([[1000.0, 1000.0]]);
        let target = Tensor::from([0.0]);

        assert_close(
            cross_entropy(&input, &target),
            2.0_f32.ln(),
            "scores too large for `exp` still give a loss",
        );
    }

    #[test]
    fn hopeless_guess() {
        let input = Tensor::from([[0.0, 200.0]]);
        let target = Tensor::from([0.0]);

        assert_close(
            cross_entropy(&input, &target),
            200.0,
            "a probability too small for an `f32` still gives a finite loss",
        );
    }

    #[test]
    fn gradient() {
        let input = Tensor::from([[0.0; 4]; 2]);
        let target = Tensor::from([1.0, 3.0]);
        let loss = cross_entropy(&input, &target).unwrap();
        loss.backward().unwrap();

        assert_eq!(
            *input.grad(),
            math::Tensor::from([[0.125, -0.375, 0.125, 0.125], [0.125, 0.125, 0.125, -0.375]]),
            "each gradient is a probability, less 1 at the correct class, over 2 samples"
        );
    }

    #[test]
    fn not_a_class() {
        let input = Tensor::from([[0.0; 3]; 2]);

        assert_eq!(
            cross_entropy(&input, &Tensor::from([0.0, 3.0])),
            Err(TensorError::Index),
            "cross_entropy rejects a target that isn't one of the classes"
        );
    }

    #[test]
    fn target_mismatch() {
        let input = Tensor::from([[0.0; 3]; 2]);
        let targets = [
            Tensor::from([0.0; 3]),
            Tensor::from([[0.0], [0.0]]),
            Tensor::from(0.0),
        ];

        for target in targets {
            assert_eq!(
                cross_entropy(&input, &target),
                Err(TensorError::Shape),
                "cross_entropy rejects targets of shape {:?} for 2 samples",
                target.shape()
            );
        }
    }

    #[test]
    fn not_a_matrix() {
        assert_eq!(
            cross_entropy(&Tensor::from([0.0; 3]), &Tensor::from(0.0)),
            Err(TensorError::Shape),
            "cross_entropy rejects scores without a row for each sample"
        );
    }

    #[test]
    fn no_samples() {
        let loss = cross_entropy(&Tensor::from([[0.0; 3]; 0]), &Tensor::from([0.0; 0]));

        assert!(
            loss.and_then(|loss| loss.item()).unwrap().is_nan(),
            "the mean over no samples is NaN"
        );
    }

    #[test]
    fn one_hot_vector() {
        assert_eq!(
            one_hot([2.0, 0.0], 3),
            Ok(Tensor::from([[0.0, 0.0, 1.0], [1.0, 0.0, 0.0]])),
            "each class becomes a row holding a single 1"
        );
    }

    #[test]
    fn one_hot_single() {
        assert_eq!(
            one_hot(1.0, 3),
            Ok(Tensor::from([0.0, 1.0, 0.0])),
            "a single class becomes a single row"
        );
    }

    #[test]
    fn one_hot_not_a_class() {
        for class in [3.0, 1.5, -1.0] {
            assert_eq!(
                one_hot([0.0, class], 3),
                Err(TensorError::Index),
                "one_hot rejects {class}, which isn't one of 3 classes"
            );
        }
    }

    /// Asserts `loss` is nearly `expected`, as `exp` and `ln` round
    #[track_caller]
    fn assert_close(loss: Result<Tensor, TensorError>, expected: f32, message: &str) {
        const TOLERANCE: f32 = 1e-5;

        let actual = loss.and_then(|loss| loss.item()).unwrap();
        let close = (actual - expected).abs() <= TOLERANCE * expected.abs().max(1.0);

        assert!(close, "{message}: {actual} is not close to {expected}");
    }
}
