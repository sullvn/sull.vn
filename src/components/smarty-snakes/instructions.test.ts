import { describe, it } from 'node:test'
import assert from 'node:assert'
import { instructions } from './instructions.ts'

describe('instructions', () => {
  it('says how to start and turn before the first move', () => {
    assert.deepStrictEqual(instructions({ played: false, focused: false }), {
      mouse: ['Click here to start', 'Use arrow keys to turn'],
      touch: ['Tap here to start', 'Tap left or right to turn'],
    })
  })

  it('points to the arrow keys once they reach the board', () => {
    assert.deepStrictEqual(instructions({ played: false, focused: true }).mouse, [
      'Press an arrow key to start',
    ])
  })

  it('only says how to resume after the first move', () => {
    assert.deepStrictEqual(instructions({ played: true, focused: false }), {
      mouse: ['Click here to resume'],
      touch: ['Tap here to resume'],
    })
    assert.deepStrictEqual(instructions({ played: true, focused: true }).mouse, [
      'Press an arrow key to resume',
    ])
  })
})
