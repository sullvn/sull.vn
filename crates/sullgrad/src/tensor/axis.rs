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
    pub(super) keepdim: bool,
}

///
/// Lets an axis index ask to stay after a reduction.
///
/// `x.sum(1.keepdim())` is `x.sum(1, keepdim=True)` in
/// `PyTorch`.
///
#[cfg_attr(not(test), expect(dead_code, reason = "wip"))]
pub(crate) trait Keepdim {
    /// This axis, kept with length 1
    fn keepdim(self) -> Axis;
}

impl From<usize> for Axis {
    fn from(index: usize) -> Self {
        Self {
            index,
            keepdim: false,
        }
    }
}

impl Keepdim for usize {
    fn keepdim(self) -> Axis {
        Axis {
            index: self,
            keepdim: true,
        }
    }
}
