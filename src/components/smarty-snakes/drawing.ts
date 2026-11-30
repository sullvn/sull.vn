import type { Direction } from '#rust/smarty-snakes'
import type { SnakeBody } from './messages.ts'

/**
 * The shapes that draw a snake
 */
export function drawSnake({ cells, heading }: SnakeBody): DrawnSnake {
  const [head, ...tail] = toPoints(cells)
  if (!head) throw new Error('A living snake has at least one cell')
  const [neck] = tail

  return {
    head: piecePath(head, heading, neck, true),
    tail: tailPaths(head, tail),
    eyeTransform: eyeTransform(head, heading),
  }
}

/**
 * What to draw for a snake: a path for its head, one per cell of its tail
 * from the neck back, and a transform that puts eyes on its head
 *
 */
export interface DrawnSnake {
  head: string
  tail: string[]
  eyeTransform: string
}

/**
 * The center of each cell in `pairs`, which holds an `x, y` pair per cell
 */
export function centers(pairs: Int32Array): Point[] {
  return toPoints(pairs).map(center)
}

/**
 * Rounding for a piece of snake going on `front` and coming from `back`
 *
 * Heads round fully at the front, and tail ends at the back. A piece that
 * turns rounds the outside of its turn, partly.
 *
 */
export function pieceCorners(
  front: Direction,
  back: Direction | undefined,
  isHead: boolean,
): Corners {
  const corners = { ...square }

  if (isHead) {
    for (const corner of sides[front]) corners[corner] = radius
  }
  if (!back) {
    for (const corner of sides[opposite[front]]) corners[corner] = radius
  } else if (back !== opposite[front]) {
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
 * A spot on the board, in cells, with `y` growing downward like its rows
 */
export interface Point {
  x: number
  y: number
}

/**
 * Radius of food, of heads and tail ends, and of the board's corners, in cells
 *
 * Half a cell, so food and the ends of snakes are fully round.
 *
 */
export const radius = 0.5

/**
 * Eyes on a head facing east, in cells, tweaked by hand
 *
 * Each eye sits `ahead` of the cell's center and `aside` of the snake's middle.
 * Its pupil sits `pupilAhead` of the eye's center, so the snake looks where
 * it's going.
 *
 */
export const eyes = {
  ahead: 0.1,
  aside: 0.2,
  radius: 0.14,
  pupilAhead: 0.04,
  pupilRadius: 0.07,
}

/**
 * The path for each piece of a tail, from the piece just behind `ahead` back
 */
function tailPaths(ahead: Point, [point, ...rest]: Point[]): string[] {
  if (!point) return []
  const [behind] = rest

  return [piecePath(point, way(point, ahead), behind, false), ...tailPaths(point, rest)]
}

/**
 * The path for a piece of snake at `point`, going on `front` from the piece
 * `behind` it
 *
 */
function piecePath(
  point: Point,
  front: Direction,
  behind: Point | undefined,
  isHead: boolean,
): string {
  return cellPath(point, pieceCorners(front, behind && way(point, behind), isHead))
}

/**
 * Turns and moves eyes drawn facing east onto a head at `point`
 */
function eyeTransform(point: Point, heading: Direction): string {
  const { x, y } = center(point)

  return `rotate(${angles[heading]} ${x} ${y}) translate(${x + eyes.ahead} ${y})`
}

/**
 * The corner on the outside of a turn, where the sides a snake doesn't pass
 * through meet
 *
 */
function outside(front: Direction, back: Direction): Corner {
  const [first, second] = sides[opposite[front]]

  return sides[opposite[back]].includes(first) ? first : second
}

/**
 * The way from `from` to the cell next to it, `to`
 */
function way(from: Point, to: Point): Direction {
  if (to.x > from.x) return 'East'
  if (to.x < from.x) return 'West'
  return to.y < from.y ? 'North' : 'South'
}

function center({ x, y }: Point): Point {
  return { x: x + 0.5, y: y + 0.5 }
}

/**
 * Points from `x, y` pairs
 */
function toPoints(pairs: Int32Array): Point[] {
  const points: Point[] = []
  for (let rest = pairs; ; rest = rest.subarray(2)) {
    const [x, y] = rest
    if (x === undefined || y === undefined) return points
    points.push({ x, y })
  }
}

/**
 * Radius of the outside of a turn in a tail, tweaked by hand
 *
 * Less than `radius`, so a turning tail keeps some of its corner and stays as
 * wide as the snake.
 *
 */
const turnRadius = 0.3

const square: Corners = { northWest: 0, northEast: 0, southEast: 0, southWest: 0 }

/**
 * Degrees to turn something drawn facing east so it faces each way
 */
const angles: Record<Direction, number> = {
  North: 270,
  East: 0,
  South: 90,
  West: 180,
}

/**
 * The corners at each end of each side of a cell
 */
const sides: Record<Direction, readonly [Corner, Corner]> = {
  North: ['northWest', 'northEast'],
  East: ['northEast', 'southEast'],
  South: ['southEast', 'southWest'],
  West: ['southWest', 'northWest'],
}

const opposite: Record<Direction, Direction> = {
  North: 'South',
  East: 'West',
  South: 'North',
  West: 'East',
}

/**
 * A corner of a cell, named like a map
 */
type Corner = 'northWest' | 'northEast' | 'southEast' | 'southWest'
