import { describe, it } from 'node:test'
import assert from 'node:assert'
import { sparkline } from './sparkline.ts'

describe('sparkline', () => {
  it('fills the box, with the largest value at the top', () => {
    assert.strictEqual(sparkline([5, 2, 1]), '0,0 0.5,0.75 1,1')
  })

  it('starts at the left with a single value', () => {
    assert.strictEqual(sparkline([3]), '0,0')
  })

  it('stays flat when every value is the same', () => {
    assert.strictEqual(sparkline([3, 3, 3]), '0,0 0.5,0 1,0')
  })
})
