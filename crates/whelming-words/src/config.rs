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

/// Bursts of 10,000 training steps before the learning rate drops, as in makemore
pub(crate) const DECAY_BURSTS: u32 = 10;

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
