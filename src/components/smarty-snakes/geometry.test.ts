import { describe, it } from 'node:test'
import assert from 'node:assert'
import { center, toPoints, way } from './geometry.ts'

describe('toPoints', () => {
  it('pairs up x and y', () => {
    assert.deepStrictEqual(toPoints(new Int32Array([1, 2, 0, 0])), [
      { x: 1, y: 2 },
      { x: 0, y: 0 },
    ])
  })
})

describe('center', () => {
  it('finds the middle of a cell', () => {
    assert.deepStrictEqual(center({ x: 1, y: 2 }), { x: 1.5, y: 2.5 })
  })
})

describe('way', () => {
  it('names the way to each neighbor', () => {
    const from = { x: 1, y: 1 }

    assert.deepStrictEqual(
      [
        { x: 1, y: 0 },
        { x: 2, y: 1 },
        { x: 1, y: 2 },
        { x: 0, y: 1 },
      ].map((to) => way(from, to)),
      ['North', 'East', 'South', 'West'],
    )
  })
})
