import { describe, it } from 'node:test'
import assert from 'node:assert'
import { cellPath, pieceCorners } from './corners.ts'
import { drawSnake } from './snake-shape.ts'

describe('drawSnake', () => {
  //
  // A snake on a 3 by 2 board, turning from east to south:
  //
  // tail end → tail → (turns)
  //                   head
  //
  const drawn = drawSnake({
    cells: [
      { x: 2, y: 1 },
      { x: 2, y: 0 },
      { x: 1, y: 0 },
      { x: 0, y: 0 },
    ],
    heading: 'South',
    isPlayer: true,
  })

  it('draws the head facing its heading', () => {
    assert.strictEqual(drawn.head, cellPath({ x: 2, y: 1 }, pieceCorners('South', 'North', true)))
  })

  it('draws each cell of the tail, from the neck back, facing the way the snake goes', () => {
    assert.deepStrictEqual(drawn.tail, [
      cellPath({ x: 2, y: 0 }, pieceCorners('South', 'West', false)),
      cellPath({ x: 1, y: 0 }, pieceCorners('East', 'West', false)),
      cellPath({ x: 0, y: 0 }, pieceCorners('East', undefined, false)),
    ])
  })

  it('turns the eyes to face the heading, on the head', () => {
    assert.strictEqual(drawn.eyeTransform, 'rotate(90 2.5 1.5) translate(2.6 1.5)')
  })
})
