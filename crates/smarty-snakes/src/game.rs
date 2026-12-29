use rand::Rng;
use sullgrad_scalar::error::LengthError;

use crate::brain::{Brain, PlayerSample};
use crate::controls::{Input, steer, wake};
use crate::senses::sense;
use crate::turn::Turn;
use crate::world::{Direction, Move, PLAYER, Size, Snake, World};

///
/// Snakes on a shared board, where every bot learns
/// from the player.
///
/// The world only moves while the player does. They
/// start parked, and park again whenever they die.
///
/// `rng` is the game's only source of chance.
///
#[derive(Debug)]
pub(crate) struct Game<R> {
    world: World,
    brain: Brain,
    is_parked: bool,
    rng: R,
}

impl<R: Rng> Game<R> {
    /// A new game, with the player parked
    pub(crate) fn new(size: Size, mut rng: R) -> Self {
        let world = World::new(size, &mut rng);
        let brain = Brain::new(&mut rng);

        Self {
            world,
            brain,
            is_parked: true,
            rng,
        }
    }

    /// Whether the player is parked, so nothing moves
    pub(crate) const fn is_parked(&self) -> bool {
        self.is_parked
    }

    /// The board, its snakes, and their food
    pub(crate) const fn world(&self) -> &World {
        &self.world
    }

    ///
    /// Plays one move, with `input` steering the player.
    ///
    /// Does nothing if the player is parked and `input`
    /// doesn't wake them.
    ///
    pub(crate) fn tick(&mut self, input: Option<Input>) -> Result<(), LengthError> {
        let Some(&player) = self.world.snake(PLAYER) else {
            self.revive_player();
            return Ok(());
        };
        let Some(player_turn) = self.player_turn(input, player.heading) else {
            return Ok(());
        };

        self.world.count_down(&mut self.rng);
        self.brain.record(PlayerSample {
            inputs: sense(&self.world, &player),
            target: player_turn,
        });

        let moves = self.moves(player_turn)?;
        self.world.step(&moves, &mut self.rng);
        if self.world.snake(PLAYER).is_none() {
            self.revive_player();
        }

        self.brain.train(&mut self.rng)
    }

    ///
    /// The player's turn for `input`, or `None` if they
    /// stay parked.
    ///
    /// A turn that wakes them ends the parking.
    ///
    fn player_turn(&mut self, input: Option<Input>, heading: Direction) -> Option<Turn> {
        if !self.is_parked {
            return Some(input.map_or(Turn::Straight, |input| steer(input, heading)));
        }
        let turn = wake(input?, heading);
        self.is_parked = false;

        Some(turn)
    }

    /// Respawns the player, parked until an input wakes them
    fn revive_player(&mut self) {
        self.world.respawn(PLAYER, &mut self.rng);
        self.is_parked = true;
    }

    /// Every living snake's next move
    fn moves(&self, player_turn: Turn) -> Result<Vec<Move>, LengthError> {
        self.world
            .living_indexed()
            .map(|(index, snake)| self.next_move(index, snake, player_turn))
            .collect()
    }

    ///
    /// Snake `index`'s next move.
    ///
    /// The player makes `player_turn`. A bot makes the
    /// turn the brain predicts.
    ///
    fn next_move(
        &self,
        index: usize,
        snake: &Snake,
        player_turn: Turn,
    ) -> Result<Move, LengthError> {
        let turn = if index == PLAYER {
            player_turn
        } else {
            self.brain.predict(&sense(&self.world, snake))?
        };

        Ok(snake.next(index, turn))
    }
}

#[cfg(test)]
mod tests {
    use rand::rngs::SmallRng;

    use super::*;
    use crate::testing::{self, SnakeCells, food_seeker, seeded, snake};
    use crate::world::{Direction, Point, SnakeState};

    #[test]
    fn starts_parked() {
        let game = Game::new(Size::new(20, 20).unwrap(), seeded(1));

        assert!(game.is_parked(), "new games start parked");
    }

    #[test]
    fn parked() {
        let mut game = game(vec![
            snake(&[(5, 5), (5, 6)], Direction::North),
            snake(&[(2, 2), (2, 3)], Direction::North),
        ]);
        let before = game.world.snakes.clone();
        game.tick(None).unwrap();

        assert_eq!(
            (
                game.is_parked(),
                game.world.snakes,
                game.brain.samples.len()
            ),
            (true, before, 0),
            "tick does nothing while parked, without an input that wakes the player"
        );
    }

    #[test]
    fn reverse_wakes() {
        let mut game = game(vec![snake(&[(5, 5), (5, 6)], Direction::North)]);
        game.tick(Some(Input::Down)).unwrap();

        assert_eq!(
            head(&game, PLAYER),
            Some(Point { x: 5, y: 4 }),
            "tick wakes the player with the arrow behind them, which sets off straight"
        );
    }

    #[test]
    fn wakes() {
        let mut game = game(vec![snake(&[(5, 5), (5, 6)], Direction::North)]);
        game.tick(Some(Input::Left)).unwrap();

        assert_eq!(
            (game.is_parked(), head(&game, PLAYER)),
            (false, Some(Point { x: 4, y: 5 })),
            "tick wakes the player with an arrow, and makes that move"
        );
    }

    #[test]
    fn tap_wakes() {
        let mut game = game(vec![snake(&[(5, 5), (5, 6)], Direction::North)]);
        game.tick(Some(Input::TapLeft)).unwrap();

        assert_eq!(
            head(&game, PLAYER),
            Some(Point { x: 5, y: 4 }),
            "tick wakes the player with a tap, which sets off straight"
        );
    }

    #[test]
    fn bots_move() {
        let mut game = game(vec![
            snake(&[(5, 5), (5, 6)], Direction::North),
            snake(&[(2, 2), (2, 3)], Direction::North),
        ]);
        game.tick(Some(Input::Up)).unwrap();

        assert_ne!(
            head(&game, 1),
            Some(Point { x: 2, y: 2 }),
            "tick moves bots as the player moves"
        );
    }

    #[test]
    fn samples() {
        let mut game = game(vec![snake(&[(5, 5), (5, 6)], Direction::North)]);
        game.tick(Some(Input::Up)).unwrap();
        game.tick(None).unwrap();
        game.tick(Some(Input::Right)).unwrap();
        let turns: Vec<_> = game
            .brain
            .samples
            .iter()
            .map(|sample| sample.target)
            .collect();

        assert_eq!(
            turns,
            [Turn::Straight, Turn::Straight, Turn::Right],
            "tick records each of the player's moves, including not steering"
        );
    }

    #[test]
    fn dies() {
        let mut game = game(vec![snake(&[(5, 0), (5, 1)], Direction::North)]);
        game.tick(Some(Input::Up)).unwrap();

        assert_eq!(
            (game.is_parked(), game.world.snake(PLAYER).is_some()),
            (true, true),
            "tick respawns the player at once when they die, parked"
        );
        assert_eq!(
            game.brain.samples.len(),
            1,
            "tick records the move that killed the player"
        );
    }

    #[test]
    fn bot_respawns() {
        let mut game = game(vec![snake(&[(8, 8), (8, 9)], Direction::North)]);
        game.world.snakes.push(SnakeState::Respawning(1));
        game.tick(Some(Input::Up)).unwrap();

        assert!(
            game.world.snake(1).is_some(),
            "tick respawns bots whose wait is over"
        );
    }

    #[test]
    fn bots_learn() {
        let trained = simulate_bot_meals(true);
        let untrained = simulate_bot_meals(false);

        assert!(
            trained > 3 * untrained,
            "bots that train on a player who chases food eat far more than bots that never \
             train, but ate {trained} to {untrained}"
        );
    }

    fn game(snakes: Vec<SnakeCells>) -> Game<SmallRng> {
        Game {
            world: testing::world(10, 10, snakes),
            brain: Brain::new(&mut seeded(1)),
            is_parked: true,
            rng: seeded(2),
        }
    }

    fn head(game: &Game<SmallRng>, index: usize) -> Option<Point> {
        game.world.snake(index).map(|snake| snake.head)
    }

    ///
    /// Simulates a game and returns how much food its
    /// bots ate.
    ///
    /// A scripted player chases the nearest food for 300
    /// moves. With `training` off, the brain's samples are
    /// wiped before every move so it never trains, which
    /// gives the baseline that trained bots are measured
    /// against.
    ///
    fn simulate_bot_meals(is_training: bool) -> usize {
        /// Moves played in each game, enough for bots to learn
        const MOVES: usize = 300;

        let mut game = Game::new(Size::new(40, 30).unwrap(), seeded(1));
        let mut player = seeded(2);
        let mut meals = 0;

        for _ in 0..MOVES {
            if !is_training {
                game.brain.samples.clear();
            }
            let food = game.world.food.clone();
            let input = food_seeker(&game.world, &mut player);
            game.tick(Some(input)).unwrap();

            meals += fed_bots(&game.world, &food);
        }

        meals
    }

    /// Bots whose head is on a cell that held `food` before the move
    fn fed_bots(world: &World, food: &[Point]) -> usize {
        world
            .snakes
            .iter()
            .skip(1)
            .filter_map(SnakeState::alive)
            .filter(|bot| food.contains(&bot.head))
            .count()
    }
}
