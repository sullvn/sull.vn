///
/// The axis a reduction runs along, and whether it
/// stays afterwards.
///
/// A reduction takes anything that converts to one. A
/// plain index drops the axis, as `x.sum(1)` does in
/// `PyTorch`.
///
#[derive(Clone, Copy, Debug)]
pub(crate) struct Axis {
    pub(super) index: usize,
    pub(super) keep: bool,
}

///
/// Lets an axis index ask to stay after a reduction.
///
/// `x.sum(1.keep())` is `x.sum(1, keepdim=True)` in
/// `PyTorch`.
///
#[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
pub(crate) trait Keep {
    /// This axis, kept with length 1
    fn keep(self) -> Axis;
}

impl From<usize> for Axis {
    fn from(index: usize) -> Self {
        Self { index, keep: false }
    }
}

impl Keep for usize {
    fn keep(self) -> Axis {
        Axis {
            index: self,
            keep: true,
        }
    }
}
