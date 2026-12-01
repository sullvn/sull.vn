import type { Direction } from '#rust/smarty-snakes'

/**
 * Points from `x, y` pairs, as the game's WASM hands them out
 */
export function toPoints(pairs: Int32Array): Point[] {
  const points: Point[] = []
  for (let rest = pairs; ; rest = rest.subarray(2)) {
    const [x, y] = rest
    if (x === undefined || y === undefined) return points
    points.push({ x, y })
  }
}

/**
 * The center of the cell at `point`
 */
export function center({ x, y }: Point): Point {
  return { x: x + 0.5, y: y + 0.5 }
}

/**
 * The way from `from` to the cell next to it, `to`
 */
export function way(from: Point, to: Point): Direction {
  if (to.x > from.x) return 'East'
  if (to.x < from.x) return 'West'
  return to.y < from.y ? 'North' : 'South'
}

/**
 * A spot on the board, in cells, with `y` growing downward like its rows
 */
export interface Point {
  x: number
  y: number
}

export const opposite: Record<Direction, Direction> = {
  North: 'South',
  East: 'West',
  South: 'North',
  West: 'East',
}
