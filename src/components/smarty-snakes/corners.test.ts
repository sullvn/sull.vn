import { describe, it } from 'node:test'
import assert from 'node:assert'
import { cellPath, pieceCorners } from './corners.ts'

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

describe('cellPath', () => {
  it('traces a square cell clockwise from its top-left corner', () => {
    assert.strictEqual(
      cellPath({ x: 1, y: 2 }, { northWest: 0, northEast: 0, southEast: 0, southWest: 0 }),
      'M 1 2 H 2 A 0 0 0 0 1 2 2 V 3 A 0 0 0 0 1 2 3 H 1 A 0 0 0 0 1 1 3 V 2 A 0 0 0 0 1 1 2 Z',
    )
  })
})
