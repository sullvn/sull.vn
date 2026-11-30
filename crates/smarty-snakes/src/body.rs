use wasm_bindgen::prelude::*;

use crate::direction::Direction;

///
/// A living snake, as the page draws it.
///
/// Its cells are in order, so the page can tell which
/// piece follows which even where a snake coils against
/// itself.
///
#[wasm_bindgen]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnakeBody {
    /// Its cells from head to tail, as `x, y` pairs
    #[wasm_bindgen(getter_with_clone)]
    pub cells: Box<[i32]>,

    /// The way its head faces
    pub heading: Direction,

    /// Whether it's the player's snake
    pub player: bool,
}
