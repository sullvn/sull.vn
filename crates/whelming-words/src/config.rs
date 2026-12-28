/// Samples in each training step's batch, as in makemore
pub(crate) const BATCH_SAMPLES: usize = 32;

/// How far each training step moves the parameters at first, as in makemore
pub(crate) const LEARNING_RATE: f32 = 0.1;

///
/// How far each training step moves the parameters
/// after [`DECAY_BURSTS`], as in makemore.
///
/// Small steps settle into a lower loss, where large
/// ones keep jumping over it.
///
pub(crate) const DECAYED_LEARNING_RATE: f32 = 0.01;

///
/// Training bursts before the learning rate drops.
///
/// Together they take as many steps as makemore does
/// before its drop.
///
pub(crate) const DECAY_BURSTS: u32 = 10;

/// Training steps between each look at the loss and some made-up words
pub(crate) const BURST_STEPS: u32 = 10_000;

///
/// Longest word the model makes up.
///
/// An untrained model can go on for a long time before
/// it ends a word. Twice the longest of makemore's
/// names, so that real words aren't cut short.
///
pub(crate) const MAX_CHARS: usize = 30;

/// One word in this many is for testing, as in makemore
pub(crate) const WORDS_PER_TEST_WORD: usize = 10;

///
/// Characters the network reads to score the next one,
/// as in makemore.
///
/// More would give it more to go on, but also more
/// parameters to train.
///
pub(crate) const CONTEXT_CHARS: usize = 3;

///
/// Dimensions of each character's embedding, as in
/// makemore.
///
/// An embedding is a list of numbers that stands for a
/// character. Training adjusts them, so characters that
/// are used alike can end up with similar numbers.
///
pub(crate) const EMBEDDING_DIMENSIONS: usize = 10;

///
/// Neurons in the hidden layer, as in makemore.
///
/// More can learn finer patterns, but take longer to
/// train.
///
pub(crate) const HIDDEN_NEURONS: usize = 200;

///
/// Shrinks the hidden layer's random starting weights,
/// as in part 3 of makemore.
///
/// Large weights push `tanh` to its flat ends, where
/// there's little gradient to learn from. This is near
/// the usual scale for `tanh`: 5/3 over the square root
/// of how many inputs a neuron has.
///
pub(crate) const HIDDEN_WEIGHT_SCALE: f32 = 0.3;

/// Shrinks the hidden layer's random starting biases, as in part 3 of makemore
pub(crate) const HIDDEN_BIAS_SCALE: f32 = 0.01;

///
/// Shrinks the output layer's random starting weights,
/// as in part 3 of makemore.
///
/// An untrained network then scores every character
/// about the same. With large weights it would start out
/// sure of random guesses, and spend its first steps
/// unlearning them.
///
pub(crate) const OUTPUT_WEIGHT_SCALE: f32 = 0.01;
