/// Samples in each training step's batch, as in makemore
pub(crate) const BATCH_SAMPLES: usize = 32;

/// How far each training step moves the parameters at first, as in makemore
pub(crate) const LEARNING_RATE: f32 = 0.1;

///
/// How far each training step moves the parameters
/// after [`DECAY_STEPS`], as in makemore.
///
/// Small steps settle into a lower loss, where large
/// ones keep jumping over it.
///
pub(crate) const DECAYED_LEARNING_RATE: f32 = 0.01;

/// Training steps before the learning rate drops, as in makemore
pub(crate) const DECAY_STEPS: u64 = 100_000;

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
