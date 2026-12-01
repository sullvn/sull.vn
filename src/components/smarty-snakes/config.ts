/**
 * Milliseconds between moves, tweaked by hand
 */
export const moveInterval = 125

/**
 * Share of the viewport's height the board may fill, tweaked by hand
 */
export const maxViewportHeight = 0.7

/**
 * Share of the board that must be on screen to keep playing.
 *
 * Below half, too much of the board is hidden to steer safely.
 */
export const minVisible = 0.5

/**
 * Target cell size in CSS pixels, big enough to see and tap, tweaked by hand
 */
export const cellSize = 18

/**
 * Fewest cells across, so phones still have room to play, tweaked by hand
 */
export const minWidth = 24

/**
 * Fewest rows, so a snake has room to spawn away from the walls.
 *
 * The game's own minimum is `Size::MIN_SIDE` in the crate, kept here too so
 * the game needn't load its WASM outside the worker. This must be at least
 * that, or the game can't start.
 */
export const minHeight = 9

/**
 * Tufts of grass per cell, tweaked by hand
 */
export const tuftDensity = 0.3

/**
 * Radius of food, of heads and tail ends, and of the board's corners, in cells.
 *
 * Half a cell, so food and the ends of snakes are fully round.
 */
export const radius = 0.5

/**
 * Radius of the outside of a turn in a tail, tweaked by hand.
 *
 * Less than `radius`, so a turning tail keeps some of its corner and stays as
 * wide as the snake.
 */
export const turnRadius = 0.3

/**
 * Eyes on a head facing east, in cells, tweaked by hand.
 *
 * Each eye sits `ahead` of the cell's center and `aside` of the snake's middle.
 * Its pupil sits `pupilAhead` of the eye's center, so the snake looks where
 * it's going.
 */
export const eyes = {
  ahead: 0.1,
  aside: 0.2,
  radius: 0.14,
  pupilAhead: 0.04,
  pupilRadius: 0.07,
}
