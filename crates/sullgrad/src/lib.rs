//!
//! Tensors and the math on them, for writing a
//! neural network by hand.
//!
//! - `tensor` holds `Tensor`, with each operation in
//!   a file of its own, named after its `PyTorch`
//!   counterpart.
//!
//! - `error` holds the ways two tensors' shapes can
//!   fail to fit.
//!

mod error;
mod tensor;
