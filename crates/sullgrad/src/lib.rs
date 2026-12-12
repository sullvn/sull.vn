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
//! An operation never gives a different answer than
//! `PyTorch` does. It accepts fewer shapes, and gives
//! an error for the rest. Where `PyTorch` raises an
//! error, it may give a natural answer instead.
//!

mod error;
mod tensor;
