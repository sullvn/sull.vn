use super::{PLAYER, Point, World};
use crate::body::SnakeBody;

impl World {
    /// Each living snake
    pub(crate) fn bodies(&self) -> Box<[SnakeBody]> {
        self.living_indexed()
            .map(|(index, snake)| SnakeBody {
                cells: pairs(self.snake_cells(snake)),
                heading: snake.heading.into(),
                player: index == PLAYER,
            })
            .collect()
    }

    /// Where the food is, as `x, y` pairs
    pub(crate) fn food_pairs(&self) -> Box<[i32]> {
        pairs(self.food.iter().copied())
    }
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
    use crate::body::SnakeBody;
    use crate::heading::Heading;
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
            *world.bodies(),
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
    fn food_pairs() {
        let mut world = world(9, 9, vec![]);
        world.food = points(&[(6, 0), (2, 3)]);

        assert_eq!(
            world.food_pairs(),
            [6, 0, 2, 3].into(),
            "food_pairs lists each piece of food as an x, y pair"
        );
    }
}
