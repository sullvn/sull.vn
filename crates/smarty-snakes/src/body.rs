use wasm_bindgen::prelude::*;

use crate::world::Direction;

///
/// A living snake, as the game draws it.
///
/// Its cells are in order, so the game can tell which
/// piece follows which even where a snake coils against
/// itself.
///
#[wasm_bindgen]
#[derive(Debug, PartialEq, Eq)]
pub struct SnakeBody {
    /// Its cells from head to tail, as `x, y` pairs
    #[wasm_bindgen(readonly, getter_with_clone)]
    pub cells: Box<[i32]>,

    /// The way its head faces
    #[wasm_bindgen(readonly)]
    pub heading: Direction,

    /// Whether it's the player's snake
    #[wasm_bindgen(readonly, js_name = isPlayer)]
    pub is_player: bool,
}
