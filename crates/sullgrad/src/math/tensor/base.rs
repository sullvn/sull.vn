///
/// A grid of numbers with any number of axes.
///
/// `data` holds them row by row, so its length is
/// always the product of `shape`.
///
/// ## Definitions
///
/// - Axis: An orthogonal direction along which
///   elements may be arranged. Some examples:
///     - Scalar = 0 axes
///     - Vector = 1 axis
///     - Matrix = 2 axes
///
/// - Rank: Number of axes.
///
/// - Dimension: Position along an axis.
///
#[derive(Clone, Debug, PartialEq)]
pub struct Tensor {
    pub(super) data: Box<[f32]>,
    pub(super) shape: Box<[usize]>,
}

impl Tensor {
    /// The length of each axis, as `x.shape` gives in `PyTorch`
    #[must_use]
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }

    /// Applies `f` to each element
    pub(super) fn map(&self, mut f: impl FnMut(f32) -> f32) -> Self {
        Self {
            data: self.data.iter().map(|x| f(*x)).collect(),
            shape: self.shape.clone(),
        }
    }
}
