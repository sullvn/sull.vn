/**
 * Tufts of grass for a board `width` by `height` cells, as a path
 *
 * One tuft sits at a random spot in each square of a grid laid over the
 * board, so tufts spread evenly without lining up in rows. They cover the
 * whole board rather than repeating a tile, so there are no tile edges to
 * spot.
 *
 */
export function grass(width: number, height: number): string {
  const random = seededRandom(grassSeed)
  const columns = Math.ceil(width / tuftSpacing)
  const rows = Math.ceil(height / tuftSpacing)

  return Array.from({ length: columns * rows }, (_, square) =>
    tuft(
      ((square % columns) + random()) * tuftSpacing,
      (Math.floor(square / columns) + random()) * tuftSpacing,
    ),
  ).join(' ')
}

/**
 * Cells between tufts each way, for 0.3 tufts per cell
 */
const tuftSpacing = Math.sqrt(1 / 0.3)

/**
 * Seed for the grass, so it's the same on every visit
 */
const grassSeed = 7

/**
 * Three blades of grass growing up from (`x`, `y`)
 */
function tuft(x: number, y: number): string {
  return `M ${x - 0.12} ${y} l -0.06 -0.22 M ${x} ${y} l 0 -0.3 M ${x + 0.12} ${y} l 0.06 -0.22`
}

/**
 * A source of chance that repeats for each `seed`
 *
 * This is the Mulberry32 generator. JavaScript's own `Math.random` can't be
 * seeded.
 *
 */
function seededRandom(seed: number): () => number {
  let state = seed

  return () => {
    state = (state + 0x6d2b79f5) | 0
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state)
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed

    return ((mixed ^ (mixed >>> 14)) >>> 0) / 2 ** 32
  }
}
