use crate::error::TensorError;
use crate::tensor::{Keep, Tensor};

///
/// How wrong a model's guesses are, as
/// `F.cross_entropy(input, target)` gives in `PyTorch`.
///
/// Each row of `input` scores every class for one
/// sample, and `target` holds each sample's correct
/// class. A row's scores become probabilities that
/// add up to 1, and the loss is the mean of `-ln` of
/// the probability each sample gave its correct
/// class:
///
/// ```text
/// probability  1    0.5   0.1   0.01
/// -ln of it    0    0.69  2.3   4.6
/// ```
///
#[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
pub(crate) fn cross_entropy(input: &Tensor, target: &Tensor) -> Result<Tensor, TensorError> {
    let [samples_n, classes_n] = *input.shape() else {
        return Err(TensorError::Shape);
    };

    if *target.shape() != [samples_n] {
        return Err(TensorError::Shape);
    }

    //
    // `exp` of a score past 88 is too large for an
    // `f32`. Taking each row's largest score off the
    // whole row makes the largest 0, and changes no
    // probability, as those depend only on the gaps
    // between a row's scores:
    //
    //     input    1000  1001  1002
    //     shifted    -2    -1     0
    //
    let shifted = (input - &input.max(1.keep()))?;

    //
    // A probability is `exp(score) / sum`, where `sum`
    // adds up `exp` of every score in the row. Its
    // logarithm is `score - ln(sum)`, which stays
    // finite where the probability itself would round
    // to 0 and give `ln(0)`.
    //
    let sums = shifted.exp().sum(1.keep());
    let log_probs = (&shifted - &sums.log())?;

    // Multiplying by a one-hot row leaves only the correct class to sum
    let correct = (&log_probs * &one_hot(target, classes_n)?)?.sum(1);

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
#[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
pub(crate) fn one_hot(tensor: &Tensor, classes_n: usize) -> Result<Tensor, TensorError> {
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
    let rows = Tensor::from_fn([classes_n, classes_n], on_diagonal);

    rows.get(tensor)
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
            one_hot(&Tensor::from([2.0, 0.0]), 3),
            Ok(Tensor::from([[0.0, 0.0, 1.0], [1.0, 0.0, 0.0]])),
            "each class becomes a row holding a single 1"
        );
    }

    #[test]
    fn one_hot_single() {
        assert_eq!(
            one_hot(&Tensor::from(1.0), 3),
            Ok(Tensor::from([0.0, 1.0, 0.0])),
            "a single class becomes a single row"
        );
    }

    #[test]
    fn one_hot_not_a_class() {
        for class in [3.0, 1.5, -1.0] {
            assert_eq!(
                one_hot(&Tensor::from([0.0, class]), 3),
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
