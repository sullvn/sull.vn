import { cellSize, minHeight, minWidth } from './config.ts'

/**
 * Board size in cells, filling a column's width and up to a maximum height.
 *
 * Cells are square and close to `cellSize`, but shrink on narrow columns to
 * fit `minWidth` cells across. Rows never drop below the fewest a snake can
 * spawn in.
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
