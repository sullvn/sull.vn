import { describe, it } from 'node:test'
import assert from 'node:assert'
import { type Keys, keyInput, tapInput } from './controls.ts'

describe('keyInput', () => {
  it('presses the arrow keys by their direction', () => {
    assert.deepStrictEqual(
      ['ArrowUp', 'ArrowRight', 'ArrowDown', 'ArrowLeft'].map((key) => keyInput(keys(key))),
      ['Up', 'Right', 'Down', 'Left'],
    )
  })

  it('ignores other keys', () => {
    assert.strictEqual(keyInput(keys('a')), undefined)
  })

  it('leaves arrows with a modifier to the browser', () => {
    assert.deepStrictEqual(
      [{ altKey: true }, { ctrlKey: true }, { metaKey: true }].map((modifier) =>
        keyInput({ ...keys('ArrowLeft'), ...modifier }),
      ),
      [undefined, undefined, undefined],
    )
  })
})

describe('tapInput', () => {
  it('turns by the half of the screen tapped', () => {
    assert.deepStrictEqual([tapInput(99, 200), tapInput(100, 200)], ['TapLeft', 'TapRight'])
  })
})

/**
 * `key` pressed without modifiers
 */
function keys(key: string): Keys {
  return { key, altKey: false, ctrlKey: false, metaKey: false }
}
