import { describe, it } from 'node:test'
import assert from 'node:assert'
import { cellPath, centers, drawSnake, pieceCorners } from './drawing.ts'

describe('pieceCorners', () => {
  it('rounds the back of a tail end fully', () => {
    assert.deepStrictEqual(pieceCorners('East', undefined, false), {
      northWest: 0.5,
      northEast: 0,
      southEast: 0,
      southWest: 0.5,
    })
  })

  it('leaves a straight piece of tail square', () => {
    assert.deepStrictEqual(pieceCorners('East', 'West', false), {
      northWest: 0,
      northEast: 0,
      southEast: 0,
      southWest: 0,
    })
  })

  it('rounds the outside of a turn partly', () => {
    assert.deepStrictEqual(pieceCorners('South', 'West', false), {
      northWest: 0,
      northEast: 0.3,
      southEast: 0,
      southWest: 0,
    })
  })

  it('rounds the front of a head fully', () => {
    assert.deepStrictEqual(pieceCorners('South', 'North', true), {
      northWest: 0,
      northEast: 0,
      southEast: 0.5,
      southWest: 0.5,
    })
  })

  it('rounds a head with no tail into a circle', () => {
    assert.deepStrictEqual(pieceCorners('North', undefined, true), {
      northWest: 0.5,
      northEast: 0.5,
      southEast: 0.5,
      southWest: 0.5,
    })
  })
})

describe('drawSnake', () => {
  //
  // A snake on a 3 by 2 board, turning from east to south:
  //
  // tail end → tail → (turns)
  //                   head
  //
  const drawn = drawSnake({
    cells: new Int32Array([2, 1, 2, 0, 1, 0, 0, 0]),
    heading: 'South',
    player: true,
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

describe('centers', () => {
  it('finds the middle of each cell', () => {
    assert.deepStrictEqual(centers(new Int32Array([1, 2, 0, 0])), [
      { x: 1.5, y: 2.5 },
      { x: 0.5, y: 0.5 },
    ])
  })
})

describe('cellPath', () => {
  it('traces a square cell clockwise from its top-left corner', () => {
    assert.strictEqual(
      cellPath({ x: 1, y: 2 }, { northWest: 0, northEast: 0, southEast: 0, southWest: 0 }),
      'M 1 2 H 2 A 0 0 0 0 1 2 2 V 3 A 0 0 0 0 1 2 3 H 1 A 0 0 0 0 1 1 3 V 2 A 0 0 0 0 1 1 2 Z',
    )
  })
})
