use super::{PLAYER, SnakeTail, World};
use crate::cell::Cell;
use crate::heading::Heading;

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

    ///
    /// The way a snake goes on from each cell, as one
    /// heading code per cell, row by row
    ///
    pub(crate) fn headings(&self) -> Box<[u8]> {
        let mut headings: Box<[u8]> = self
            .tails
            .iter()
            .map(|&tail| Heading::from(tail.map(|tail| tail.toward_head)).into())
            .collect();

        for snake in self.living() {
            let code = self
                .size
                .index(snake.head)
                .and_then(|index| headings.get_mut(index));
            if let Some(code) = code {
                *code = Heading::from(Some(snake.heading)).into();
            }
        }

        headings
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

#[cfg(test)]
mod tests {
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
    fn headings() {
        let world = world(
            9,
            9,
            vec![
                snake(&[(1, 1), (1, 0), (0, 0)], Direction::South),
                snake(&[(3, 0), (4, 0)], Direction::West),
            ],
        );
        let headings = world.headings();

        assert_eq!(headings.len(), 81, "headings has one code per cell");
        assert_eq!(
            [headings.get(..5), headings.get(9..11)],
            [Some([2, 3, 0, 4, 4].as_slice()), Some([0, 3].as_slice())],
            "headings points each tail toward its head, and each head the way it faces"
        );
    }
}
