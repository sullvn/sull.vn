import { describe, it } from 'node:test'
import assert from 'node:assert'
import { spaceScale } from './spacing.ts'

describe('spaceScale', () => {
  it('returns the base size at position 0', () => {
    assert.strictEqual(spaceScale(0), '1rem')
  })

  it('doubles with each step up', () => {
    assert.strictEqual(spaceScale(3), '8rem')
  })

  it('halves with each step down', () => {
    assert.strictEqual(spaceScale(-1), '0.5rem')
  })
})
