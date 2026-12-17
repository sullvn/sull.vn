//!
//! Tensors and the math on them, for writing a
//! neural network by hand.
//!
//! Takes inspiration from `PyTorch` where it can.
//!

mod error;
pub mod functional;
pub mod math;
mod tensor;

pub use error::TensorError;
pub use tensor::Tensor;
