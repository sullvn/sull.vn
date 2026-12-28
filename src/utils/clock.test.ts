import { afterEach, beforeEach, describe, it, mock } from 'node:test'
import assert from 'node:assert'
import { Clock } from './clock.ts'

describe('Clock', () => {
  beforeEach(() => mock.timers.enable({ apis: ['setInterval'] }))
  afterEach(() => mock.timers.reset())

  it('ticks only while running', () => {
    const tick = mock.fn()
    const clock = new Clock(tick, 100)

    mock.timers.tick(300)
    assert.strictEqual(tick.mock.callCount(), 0)

    clock.start()
    mock.timers.tick(300)
    assert.strictEqual(tick.mock.callCount(), 3)

    clock.stop()
    mock.timers.tick(300)
    assert.strictEqual(tick.mock.callCount(), 3)
  })

  it('keeps its time when started again while running', () => {
    const tick = mock.fn()
    const clock = new Clock(tick, 100)

    clock.start()
    mock.timers.tick(60)
    clock.start()
    mock.timers.tick(60)

    assert.strictEqual(tick.mock.callCount(), 1)
  })

  it('stops after a tick that throws', () => {
    const tick = mock.fn(() => {
      throw new Error('broken')
    })
    new Clock(tick, 100).start()

    assert.throws(() => mock.timers.tick(100), { message: 'broken' })
    mock.timers.tick(300)

    assert.strictEqual(tick.mock.callCount(), 1)
  })
})
