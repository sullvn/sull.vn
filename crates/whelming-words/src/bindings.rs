use rand::SeedableRng;
use rand::rngs::SmallRng;
use wasm_bindgen::prelude::*;

use crate::config::LEARNING_RATE;
use crate::model;

///
/// A network that learns from a list of words, and makes
/// up new ones.
///
/// Seeds its chance from `Math.random`.
///
#[wasm_bindgen]
#[derive(Debug)]
pub struct Model {
    model: model::Model,
    rng: SmallRng,
}

#[wasm_bindgen]
impl Model {
    ///
    /// An untrained network for a list of words, one per
    /// line.
    ///
    /// # Errors
    ///
    /// [`JsError`] if there are no words, or more different
    /// characters than the network can tell apart.
    ///
    #[wasm_bindgen(constructor)]
    pub fn new(text: &str) -> Result<Self, JsError> {
        let mut rng = SmallRng::seed_from_u64(js_sys::Math::random().to_bits());
        let model = model::Model::new(text, &mut rng)?;

        Ok(Self { model, rng })
    }

    ///
    /// Takes some training steps, returning their mean loss.
    ///
    /// # Errors
    ///
    /// [`JsError`] if the network's shapes don't fit
    /// together, which is a bug.
    ///
    pub fn train(&mut self, steps_n: u32) -> Result<f32, JsError> {
        let loss = self.model.train(steps_n, LEARNING_RATE, &mut self.rng)?;

        Ok(loss)
    }

    ///
    /// Makes up a word, which can be empty.
    ///
    /// # Errors
    ///
    /// [`JsError`] if training went wrong and left the
    /// network without usable scores.
    ///
    pub fn generate(&mut self) -> Result<String, JsError> {
        let word = self.model.generate(&mut self.rng)?;

        Ok(word)
    }
}
