/**
 * Board size in cells, filling a column's width and up to a maximum height
 *
 * Cells are square and close to `cellSize`, but shrink on narrow columns to
 * fit `minWidth` cells across. Rows never drop below the fewest a snake can
 * spawn in.
 *
 */
export function boardSize(columnWidth: number, maxHeight: number): BoardSize {
  const width = Math.max(minWidth, Math.round(columnWidth / cellSize))
  const cellWidth = columnWidth / width
  const height = Math.max(minHeight, Math.floor(maxHeight / cellWidth))

  return { width, height }
}

/**
 * A board's size in cells
 */
export interface BoardSize {
  width: number
  height: number
}

/**
 * Target cell size in CSS pixels, big enough to see and tap, tweaked by hand
 */
const cellSize = 18

/**
 * Fewest cells across, so phones still have room to play, tweaked by hand
 */
const minWidth = 24

/**
 * Fewest rows, so a snake has room to spawn away from the walls
 *
 * The game's own minimum is `Size::MIN_SIDE` in the crate, kept here too so
 * the page needn't load the game's WASM. This must be at least that, or the
 * game can't start.
 *
 */
const minHeight = 9
