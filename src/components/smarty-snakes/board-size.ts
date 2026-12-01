import { cellSize, minHeight, minWidth } from './config.ts'

/**
 * Board size in cells, filling a box's width and as many whole rows as fit
 * its height.
 *
 * Cells are square and close to `cellSize`, but shrink on narrow boxes to
 * fit `minWidth` cells across. Rows never drop below the fewest a snake can
 * spawn in.
 */
export function boardSize(boxWidth: number, boxHeight: number): BoardSize {
  const width = Math.max(minWidth, Math.round(boxWidth / cellSize))
  const cellWidth = boxWidth / width
  const height = Math.max(minHeight, Math.floor(boxHeight / cellWidth))

  return { width, height }
}

/**
 * A board's size in cells
 */
export interface BoardSize {
  width: number
  height: number
}
