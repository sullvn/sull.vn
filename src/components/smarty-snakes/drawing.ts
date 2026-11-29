import { cellNames, type Frame, type HeadingName, headingNames } from './messages.ts'

/**
 * Radius of food, of heads and tail ends, and of the board's corners, in cells
 *
 * Half a cell, so food and the ends of snakes are fully round.
 *
 */
export const radius = 0.5

/**
 * The parts of a frame that show where snakes are
 */
export type Snakes = Pick<Frame, 'cells' | 'headings'>

/**
 * A heading on the board, rather than none
 */
export type Direction = Exclude<HeadingName, 'none'>

/**
 * How far each corner of a cell is rounded, in cells
 */
export type Corners = Record<Corner, number>

/**
 * Degrees to turn something drawn facing east so it faces each way
 */
export const angles: Record<Direction, number> = {
  north: 270,
  east: 0,
  south: 90,
  west: 180,
}

/**
 * Eyes on a head facing east, measured in cells from the cell's center
 *
 * Pupils sit toward the front, so the snake looks where it's going.
 *
 */
export const eyes = {
  ahead: 0.1,
  apart: 0.2,
  radius: 0.14,
  pupilAhead: 0.04,
  pupilRadius: 0.07,
}

/**
 * Rounding for the snake on cell `index`
 *
 * Heads round fully at the front, and tail ends at the back. A tail that
 * turns rounds the outside of its turn, partly.
 *
 */
export function snakeCorners(snakes: Snakes, width: number, index: number): Corners {
  const front = direction(snakes, index)
  if (!front) return { ...square }

  const corners = { ...square }
  const round = (corner: Corner, by: number) => {
    corners[corner] = Math.max(corners[corner], by)
  }
  const back = behind(snakes, width, index)

  if (part(snakes, index) === 'head') {
    for (const corner of sides[front]) round(corner, radius)
  }
  if (!back) {
    for (const corner of sides[opposite[front]]) round(corner, radius)
  } else if (back !== opposite[front]) {
    round(outside(front, back), turnRadius)
  }

  return corners
}

/**
 * A path for cell (`x`, `y`) with its corners rounded
 */
export function cellPath(x: number, y: number, corners: Corners): string {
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
 * A corner of a cell, named like a map
 */
type Corner = 'northWest' | 'northEast' | 'southEast' | 'southWest'

/**
 * Radius of the outside of a turn in a tail
 *
 * Less than `radius`, so a turning tail keeps some of its corner and stays as
 * wide as the snake.
 *
 */
const turnRadius = 0.3

const square: Corners = { northWest: 0, northEast: 0, southEast: 0, southWest: 0 }

/**
 * The corners at each end of each side of a cell
 */
const sides: Record<Direction, readonly [Corner, Corner]> = {
  north: ['northWest', 'northEast'],
  east: ['northEast', 'southEast'],
  south: ['southEast', 'southWest'],
  west: ['southWest', 'northWest'],
}

const opposite: Record<Direction, Direction> = {
  north: 'south',
  east: 'west',
  south: 'north',
  west: 'east',
}

/**
 * One step each way, with `y` growing downward like the board's rows
 */
const steps: Record<Direction, readonly [number, number]> = {
  north: [0, -1],
  east: [1, 0],
  south: [0, 1],
  west: [-1, 0],
}

/**
 * The way to the previous cell of the snake on cell `index`, if it has one
 *
 * That's the piece of tail pointing at this cell. Only a tail counts, as a
 * head pointing here is another snake about to run into it.
 *
 */
function behind(snakes: Snakes, width: number, index: number): Direction | undefined {
  return (Object.keys(steps) as Direction[]).find((way) => {
    const next = neighbor(snakes, width, index, way)

    return (
      next !== undefined &&
      part(snakes, next) === 'tail' &&
      direction(snakes, next) === opposite[way]
    )
  })
}

/**
 * The corner on the outside of a turn, where the sides a snake doesn't pass
 * through meet
 */
function outside(front: Direction, back: Direction): Corner {
  const [first, second] = sides[opposite[front]]

  return sides[opposite[back]].includes(first) ? first : second
}

/**
 * The cell one step `way` from cell `index`, unless that's off the board
 */
function neighbor(
  snakes: Snakes,
  width: number,
  index: number,
  way: Direction,
): number | undefined {
  const [dx, dy] = steps[way]
  const x = (index % width) + dx
  const next = index + dy * width + dx

  return x >= 0 && x < width && next >= 0 && next < snakes.cells.length ? next : undefined
}

/**
 * Whether cell `index` holds a snake's head or a piece of its tail
 */
function part(snakes: Snakes, index: number): 'head' | 'tail' | undefined {
  const name = cellNames[snakes.cells[index] ?? 0]

  if (name?.endsWith('-head')) return 'head'
  if (name?.endsWith('-tail')) return 'tail'
  return undefined
}

/**
 * The way the snake on cell `index` goes on, if a snake is there
 */
function direction(snakes: Snakes, index: number): Direction | undefined {
  const heading = headingNames[snakes.headings[index] ?? 0]

  return heading === 'none' ? undefined : heading
}
