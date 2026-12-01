import type { Direction } from '#rust/smarty-snakes'
import { radius, turnRadius } from './config.ts'
import { opposite, type Point } from './geometry.ts'

/**
 * Rounding for a piece of snake going on `front` and coming from `back`.
 *
 * Heads round fully at the front, and tail ends at the back. A piece that
 * turns rounds the outside of its turn, partly.
 */
export function pieceCorners(
  front: Direction,
  back: Direction | undefined,
  isHead: boolean,
): Corners {
  const corners = { ...square }
  const isTailEnd = back === undefined
  const isTurn = back !== undefined && back !== opposite[front]

  if (isHead) {
    roundSide(corners, front, radius)
  }
  if (isTailEnd) {
    roundSide(corners, opposite[front], radius)
  }
  if (isTurn) {
    corners[outside(front, back)] = turnRadius
  }

  return corners
}

/**
 * A path for the cell at `point` with its corners rounded
 */
export function cellPath({ x, y }: Point, corners: Corners): string {
  const { northWest, northEast, southEast, southWest } = corners
  const arc = (by: number, toX: number, toY: number) => `A ${by} ${by} 0 0 1 ${toX} ${toY}`

  return [
    `M ${x + northWest} ${y}`,
    `H ${x + 1 - northEast}`,
    arc(northEast, x + 1, y + northEast),
    `V ${y + 1 - southEast}`,
    arc(southEast, x + 1 - southEast, y + 1),
    `H ${x + southWest}`,
    arc(southWest, x, y + 1 - southWest),
    `V ${y + northWest}`,
    arc(northWest, x + northWest, y),
    'Z',
  ].join(' ')
}

/**
 * How far each corner of a cell is rounded, in cells
 */
export type Corners = Record<Corner, number>

/**
 * Rounds both corners on `side` of a cell by `by`
 */
function roundSide(corners: Corners, side: Direction, by: number): void {
  for (const corner of sides[side]) {
    corners[corner] = by
  }
}

/**
 * The corner on the outside of a turn, where the sides a snake doesn't pass
 * through meet
 */
function outside(front: Direction, back: Direction): Corner {
  const [first, second] = sides[opposite[front]]

  return sides[opposite[back]].includes(first) ? first : second
}

const square: Corners = { northWest: 0, northEast: 0, southEast: 0, southWest: 0 }

/**
 * The corners at each end of each side of a cell
 */
const sides: Record<Direction, readonly [Corner, Corner]> = {
  North: ['northWest', 'northEast'],
  East: ['northEast', 'southEast'],
  South: ['southEast', 'southWest'],
  West: ['southWest', 'northWest'],
}

/**
 * A corner of a cell, named like a map
 */
type Corner = 'northWest' | 'northEast' | 'southEast' | 'southWest'
