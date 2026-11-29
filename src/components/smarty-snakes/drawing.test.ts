import { describe, it } from 'node:test'
import assert from 'node:assert'
import { cellPath, type Snakes, snakeCorners } from './drawing.ts'

describe('snakeCorners', () => {
  //
  // A player on a 3 by 2 board, turning from east to south:
  //
  // tail end → tail → (turns)
  //                   head
  //
  const snakes: Snakes = {
    cells: new Uint8Array([2, 2, 2, 0, 0, 3]),
    headings: new Uint8Array([2, 2, 3, 0, 0, 3]),
  }

  it('rounds the back of a tail end fully', () => {
    assert.deepStrictEqual(snakeCorners(snakes, 3, 0), {
      northWest: 0.5,
      northEast: 0,
      southEast: 0,
      southWest: 0.5,
    })
  })

  it('leaves a straight piece of tail square', () => {
    assert.deepStrictEqual(snakeCorners(snakes, 3, 1), {
      northWest: 0,
      northEast: 0,
      southEast: 0,
      southWest: 0,
    })
  })

  it('rounds the outside of a turn partly', () => {
    assert.deepStrictEqual(snakeCorners(snakes, 3, 2), {
      northWest: 0,
      northEast: 0.3,
      southEast: 0,
      southWest: 0,
    })
  })

  it('rounds the front of a head fully', () => {
    assert.deepStrictEqual(snakeCorners(snakes, 3, 5), {
      northWest: 0,
      northEast: 0,
      southEast: 0.5,
      southWest: 0.5,
    })
  })

  it('rounds a head with no tail into a circle', () => {
    const lone: Snakes = { cells: new Uint8Array([5]), headings: new Uint8Array([1]) }

    assert.deepStrictEqual(snakeCorners(lone, 1, 0), {
      northWest: 0.5,
      northEast: 0.5,
      southEast: 0.5,
      southWest: 0.5,
    })
  })

  it("ignores another snake's head pointing at a tail end", () => {
    const facing: Snakes = {
      cells: new Uint8Array([5, 4, 3]),
      headings: new Uint8Array([4, 4, 4]),
    }

    assert.strictEqual(snakeCorners(facing, 3, 1).northEast, 0.5)
  })
})

describe('cellPath', () => {
  it('traces a square cell clockwise from its top-left corner', () => {
    assert.strictEqual(
      cellPath(1, 2, { northWest: 0, northEast: 0, southEast: 0, southWest: 0 }),
      'M 1 2 H 2 A 0 0 0 0 1 2 2 V 3 A 0 0 0 0 1 2 3 H 1 A 0 0 0 0 1 1 3 V 2 A 0 0 0 0 1 1 2 Z',
    )
  })
})
