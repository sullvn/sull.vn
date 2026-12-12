///
/// A grid of numbers with any number of dimensions.
///
/// `data` holds them row by row, so its length is
/// always the product of `shape`.
///
#[derive(Debug, PartialEq)]
pub(crate) struct Tensor {
    pub(super) data: Box<[f32]>,
    pub(super) shape: Box<[usize]>,
}

impl Tensor {
    /// Map over the tensor elements
    #[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
    pub(super) fn map(&self, mut f: impl FnMut(f32) -> f32) -> Self {
        Self {
            data: self.data.iter().map(|x| f(*x)).collect(),
            shape: self.shape.clone(),
        }
    }
}
