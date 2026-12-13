use crate::error::TensorError;
use crate::tensor::Tensor;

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
}
