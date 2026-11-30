use super::{PLAYER, Point, SnakeTail, World};
use crate::body::SnakeBody;
use crate::cell::Cell;

impl World {
    /// The board as one cell code per cell, row by row
    pub(crate) fn cells(&self) -> Box<[u8]> {
        let mut cells: Box<[u8]> = self
            .tails
            .iter()
            .map(|&tail| tail_cell(tail).into())
            .collect();
        let food = self.food.iter().map(|&food| (food, Cell::Food));
        let heads = self
            .living_indexed()
            .map(|(index, snake)| (snake.head, head_cell(index)));

        for (point, cell) in food.chain(heads) {
            let code = self
                .size
                .index(point)
                .and_then(|index| cells.get_mut(index));
            if let Some(code) = code {
                *code = cell.into();
            }
        }

        cells
    }

    /// Each living snake, in order, as the page draws it
    pub(crate) fn bodies(&self) -> Vec<SnakeBody> {
        self.living_indexed()
            .map(|(index, snake)| SnakeBody {
                cells: pairs(&self.snake_cells(index)),
                heading: snake.heading.into(),
                player: index == PLAYER,
            })
            .collect()
    }

    /// Where the food is, as `x, y` pairs
    pub(crate) fn food_cells(&self) -> Box<[i32]> {
        pairs(&self.food)
    }
}

/// The cell for a piece of tail, or for no tail
const fn tail_cell(tail: Option<SnakeTail>) -> Cell {
    match tail {
        None => Cell::Empty,
        Some(SnakeTail { snake: PLAYER, .. }) => Cell::PlayerTail,
        Some(_) => Cell::BotTail,
    }
}

/// The cell for the head of snake `index`
const fn head_cell(index: usize) -> Cell {
    if index == PLAYER {
        Cell::PlayerHead
    } else {
        Cell::BotHead
    }
}

/// `points` as `x, y` pairs
fn pairs(points: &[Point]) -> Box<[i32]> {
    points.iter().flat_map(|&Point { x, y }| [x, y]).collect()
}

#[cfg(test)]
mod tests {
    use crate::body::SnakeBody;
    use crate::heading::Heading;
    use crate::testing::{points, snake, world};
    use crate::world::Direction;

    #[test]
    fn cells() {
        let mut world = world(
            9,
            9,
            vec![
                snake(&[(1, 0), (0, 0)], Direction::East),
                snake(&[(3, 0), (4, 0)], Direction::West),
            ],
        );
        world.food = points(&[(6, 0)]);
        let cells = world.cells();

        assert_eq!(cells.len(), 81, "cells has one code per cell");
        assert_eq!(
            cells.get(..9),
            Some([2, 3, 0, 5, 4, 0, 1, 0, 0].as_slice()),
            "cells marks food, and each snake's head and tail"
        );
    }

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
            world.bodies(),
            [
                SnakeBody {
                    cells: [1, 1, 1, 0, 0, 0].into(),
                    heading: Heading::South,
                    player: true,
                },
                SnakeBody {
                    cells: [3, 0].into(),
                    heading: Heading::West,
                    player: false,
                },
            ],
            "bodies lists each snake's cells from head to tail, its heading, and whether it's the player"
        );
    }

    #[test]
    fn food_cells() {
        let mut world = world(9, 9, vec![]);
        world.food = points(&[(6, 0), (2, 3)]);

        assert_eq!(
            world.food_cells(),
            [6, 0, 2, 3].into(),
            "food_cells lists each piece of food as an x, y pair"
        );
    }
}
