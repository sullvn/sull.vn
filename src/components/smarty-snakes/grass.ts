import { tuftDensity } from './config.ts'

/**
 * Tufts of grass for a board `width` by `height` cells, as a path.
 *
 * One tuft sits at a random spot in each square of a grid laid over the
 * board, so tufts spread evenly without lining up in rows. They cover the
 * whole board rather than repeating a tile, so there are no tile edges to
 * spot.
 */
export function grass(width: number, height: number): string {
  const columns = Math.ceil(width / tuftSpacing)
  const rows = Math.ceil(height / tuftSpacing)

  return Array.from({ length: columns * rows }, (_, square) =>
    tuft(
      ((square % columns) + Math.random()) * tuftSpacing,
      (Math.floor(square / columns) + Math.random()) * tuftSpacing,
    ),
  ).join(' ')
}

/**
 * Cells between tufts each way, for `tuftDensity` tufts per cell
 */
const tuftSpacing = Math.sqrt(1 / tuftDensity)

/**
 * Three blades of grass growing up from (`x`, `y`)
 */
function tuft(x: number, y: number): string {
  return `M ${x - 0.12} ${y} l -0.06 -0.22 M ${x} ${y} l 0 -0.3 M ${x + 0.12} ${y} l 0.06 -0.22`
}
