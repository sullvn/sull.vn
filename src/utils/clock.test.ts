import { describe, it } from 'node:test'
import assert from 'node:assert'
import { Clock, type ClockEnv } from './clock.ts'

describe('Clock', () => {
  it('ticks only while running', () => {
    const { env, advance } = testTime()
    let ticks = 0
    const clock = new Clock(() => ticks++, 100, env)

    advance(300)
    assert.strictEqual(ticks, 0)

    clock.start()
    advance(300)
    assert.strictEqual(ticks, 3)

    clock.stop()
    advance(300)
    assert.strictEqual(ticks, 3)
  })

  it('keeps its time when started again while running', () => {
    const { env, advance } = testTime()
    let ticks = 0
    const clock = new Clock(() => ticks++, 100, env)

    clock.start()
    advance(60)
    clock.start()
    advance(60)

    assert.strictEqual(ticks, 1)
  })

  it('stops after a tick that throws', () => {
    const { env, advance } = testTime()
    let ticks = 0
    const clock = new Clock(
      () => {
        ticks++
        throw new Error('broken')
      },
      100,
      env,
    )
    clock.start()

    assert.throws(() => advance(100), { message: 'broken' })
    advance(300)

    assert.strictEqual(ticks, 1)
  })
})

/**
 * Room for one timer, on a time that only moves when advanced
 */
function testTime(): { env: ClockEnv; advance: (duration: number) => void } {
  let timer: { callback: VoidFunction; interval: number; elapsed: number } | undefined

  function advance(duration: number): void {
    for (let passed = 0; passed < duration; passed++) {
      if (!timer) return

      timer.elapsed++
      if (timer.elapsed % timer.interval === 0) {
        timer.callback()
      }
    }
  }

  const env: ClockEnv = {
    setInterval: (callback, interval) => {
      timer = { callback, interval, elapsed: 0 }
      return 1
    },
    clearInterval: () => {
      timer = undefined
    },
  }

  return { env, advance }
}
