import { describe, it } from 'node:test'
import assert from 'node:assert'
import { frameSteps } from './pace.ts'

describe('frameSteps', () => {
  it('starts slowly', () => {
    assert.strictEqual(frameSteps(0), 2)
  })

  it('speeds up by a tenth each frame', () => {
    assert.strictEqual(frameSteps(30), 35)
    assert.strictEqual(frameSteps(31), 38)
  })

  it('levels off', () => {
    assert.strictEqual(frameSteps(100), 250)
    assert.strictEqual(frameSteps(100_000), 250)
  })
})
