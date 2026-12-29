import { describe, it } from 'node:test'
import assert from 'node:assert'
import { instructions } from './instructions.ts'

describe('instructions', () => {
  it('says how to start and turn before the first press', () => {
    assert.deepStrictEqual(instructions({ isStarted: false, isFocused: false }), {
      mouse: { action: 'Click here to start', hint: 'Use arrow keys to turn' },
      touch: { action: 'Tap here to start', hint: 'Tap left or right to turn' },
    })
  })

  it('points to the arrow keys once they reach the board', () => {
    assert.deepStrictEqual(instructions({ isStarted: false, isFocused: true }).mouse, {
      action: 'Press an arrow key to start',
    })
  })

  it('only says how to resume after the first press', () => {
    assert.deepStrictEqual(instructions({ isStarted: true, isFocused: false }), {
      mouse: { action: 'Click here to resume' },
      touch: { action: 'Tap here to resume' },
    })
    assert.deepStrictEqual(instructions({ isStarted: true, isFocused: true }).mouse, {
      action: 'Press an arrow key to resume',
    })
  })
})
