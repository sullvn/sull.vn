use rand::SeedableRng;
use rand::rngs::SmallRng;
use wasm_bindgen::prelude::*;

use crate::body::SnakeBody;
use crate::controls::Input;
use crate::game;
use crate::world::{PLAYER, Point, Size, World};

///
/// A game of Smarty Snakes.
///
/// Seeds its chance from `Math.random`.
///
#[wasm_bindgen]
#[derive(Debug)]
pub struct Game(game::Game<SmallRng>);

#[wasm_bindgen]
impl Game {
    ///
    /// A new game on a board `width` by `height` cells,
    /// with the player parked.
    ///
    /// # Errors
    ///
    /// [`JsError`] if the board is too small for snakes to
    /// spawn.
    ///
    #[wasm_bindgen(constructor)]
    pub fn new(width: u16, height: u16) -> Result<Self, JsError> {
        let size = Size::new(width, height)
            .ok_or_else(|| JsError::new("The board is too small for snakes to spawn"))?;
        let rng = SmallRng::seed_from_u64(js_sys::Math::random().to_bits());

        Ok(Self(game::Game::new(size, rng)))
    }

    ///
    /// Plays one move, with `input` steering the player.
    ///
    /// Does nothing if the player is parked and `input`
    /// doesn't wake them.
    ///
    /// # Errors
    ///
    /// [`JsError`] if the brain's shape doesn't fit what
    /// snakes sense, which is a bug.
    ///
    pub fn tick(&mut self, input: Option<Input>) -> Result<(), JsError> {
        let Self(game) = self;

        game.tick(input)
            .map_err(|error| JsError::new(&format!("Brain error: {error:?}")))
    }

    /// Whether the player is parked, so nothing moves until they do
    #[wasm_bindgen(getter, js_name = isParked)]
    #[must_use]
    #[expect(clippy::missing_const_for_fn, reason = "wasm-bindgen rejects const fn")]
    pub fn is_parked(&self) -> bool {
        let Self(game) = self;
        game.is_parked()
    }

    /// Each living snake
    #[must_use]
    pub fn bodies(&self) -> Box<[SnakeBody]> {
        let Self(game) = self;
        bodies(game.world())
    }

    /// Where the food is, as `x, y` pairs
    #[must_use]
    pub fn food(&self) -> Box<[i32]> {
        let Self(game) = self;
        pairs(game.world().food.iter().copied())
    }
}

/// Each living snake in `world`
fn bodies(world: &World) -> Box<[SnakeBody]> {
    world
        .living_indexed()
        .map(|(index, snake)| SnakeBody {
            cells: pairs(world.snake_cells(snake)),
            heading: snake.heading,
            is_player: index == PLAYER,
        })
        .collect()
}

/// `points` as `x, y` pairs
fn pairs(points: impl IntoIterator<Item = Point>) -> Box<[i32]> {
    points
        .into_iter()
        .flat_map(|Point { x, y }| [x, y])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{points, snake, world};
    use crate::world::Direction;

    #[test]
    fn bodies() {
        let world = world(
            9,
            9,
            vec![
                snake(&[(1, 1), (1, 0), (0, 0)], Direction::South),
                snake(&[(3, 0)], Direction::West),
            ],
        );

        assert_eq!(
            *super::bodies(&world),
            [
                SnakeBody {
                    cells: [1, 1, 1, 0, 0, 0].into(),
                    heading: Direction::South,
                    is_player: true,
                },
                SnakeBody {
                    cells: [3, 0].into(),
                    heading: Direction::West,
                    is_player: false,
                },
            ],
            "bodies lists each snake's cells from head to tail, its heading, and whether it's the player"
        );
    }

    #[test]
    fn pairs() {
        assert_eq!(
            super::pairs(points(&[(6, 0), (2, 3)])),
            [6, 0, 2, 3].into(),
            "pairs flattens points into x, y pairs"
        );
    }
}
