import type { Direction } from '#rust/smarty-snakes'
import { eyes } from './config.ts'
import { cellPath, pieceCorners } from './corners.ts'
import { center, type Point, way } from './geometry.ts'
import type { SnakeBody } from './messages.ts'

/**
 * The shapes that draw a snake
 */
export function drawSnake({ cells, heading }: SnakeBody): DrawnSnake {
  const [head, ...tail] = cells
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
 */
export interface DrawnSnake {
  head: string
  tail: string[]
  eyeTransform: string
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
 * Degrees to turn something drawn facing east so it faces each way
 */
const angles: Record<Direction, number> = {
  North: 270,
  East: 0,
  South: 90,
  West: 180,
}
