use super::op::Operation;
use super::{Op, Tensor};
use crate::error::TensorError;
use crate::math::{self, Axis, Keep};

impl Tensor {
    /// The largest element along an axis
    pub(crate) fn max(&self, axis: impl Into<Axis>) -> Self {
        let axis = axis.into();
        let result = self.data().max(axis);
        let op = Op::Max(MaxOp {
            operand: self.clone(),
            axis,
        });

        Self::new(result, op)
    }
}

#[derive(Debug)]
pub(super) struct MaxOp {
    operand: Tensor,
    axis: Axis,
}

impl Operation for MaxOp {
    fn operands(&self) -> (Option<&Tensor>, Option<&Tensor>) {
        (Some(&self.operand), None)
    }

    ///
    /// Gradient for the largest element along an axis.
    ///
    /// Only the largest element decides the result, so
    /// only it gets the result's `grad`. The others get
    /// 0.
    ///
    /// When several tie for largest, they share `grad`
    /// equally, as in `PyTorch`'s `x.amax(axis)`.
    /// `PyTorch`'s `x.max(axis)` gives all of it to the
    /// first.
    ///
    fn gradient(
        &self,
        grad: &math::Tensor,
        result: &math::Tensor,
    ) -> Result<(Option<math::Tensor>, Option<math::Tensor>), TensorError> {
        let operand = self.operand.data();

        let lengths = operand.shape().iter().enumerate();
        let aligned_shape: Box<[usize]> = lengths
            .map(|(index, &n)| if index == self.axis.index { 1 } else { n })
            .collect();
        let aligned_grad = grad.clone().into_shape(aligned_shape.clone())?;
        let aligned_result = result.clone().into_shape(aligned_shape)?;

        //
        // Mark the largest elements, and split `grad`
        // between them:
        //
        //     operand        1 5 5
        //     result         5
        //     grad           6
        //
        //     is_max         0 1 1
        //     maxes_n        2
        //     gradient       0 3 3
        //
        let is_max = operand.eq(&aligned_result)?;
        let maxes_n = is_max.sum(self.axis.index.keep());
        let shared_grad = (&aligned_grad / &maxes_n)?;

        Ok((Some((&is_max * &shared_grad)?), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max() {
        let x = Tensor::from([[1.0, 5.0, 3.0], [6.0, 2.0, 4.0]]);

        assert_eq!(
            x.max(1),
            Tensor::from([5.0, 6.0]),
            "each element is the largest of a row"
        );
    }

    #[test]
    fn gradient() {
        let x = Tensor::from([[1.0, 5.0, 3.0], [6.0, 2.0, 4.0]]);
        let weights = Tensor::from([7.0, 8.0]);
        let loss = (&x.max(1) * &weights).unwrap().sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[0.0, 7.0, 0.0], [8.0, 0.0, 0.0]]),
            "only the largest element of each row gets a gradient"
        );
    }

    #[test]
    fn keep_gradient() {
        let x = Tensor::from([[1.0, 5.0, 3.0], [6.0, 2.0, 4.0]]);
        let weights = Tensor::from([[7.0], [8.0]]);
        let loss = (&x.max(1.keep()) * &weights).unwrap().sum(0).sum(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([[0.0, 7.0, 0.0], [8.0, 0.0, 0.0]]),
            "keeping the axis doesn't change the gradient"
        );
    }

    #[test]
    fn tie_gradient() {
        let x = Tensor::from([1.0, 5.0, 5.0]);
        let loss = x.max(0);
        loss.backward().unwrap();

        assert_eq!(
            *x.grad(),
            math::Tensor::from([0.0, 0.5, 0.5]),
            "tied elements share the gradient equally"
        );
    }
}
