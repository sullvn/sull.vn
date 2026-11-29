import { describe, it } from 'node:test'
import assert from 'node:assert'
import { grass } from './grass.ts'

describe('grass', () => {
  it('grows about 0.3 tufts per cell', () => {
    const tufts = tuftCount(grass(100, 100))

    assert.ok(Math.abs(tufts / (100 * 100) - 0.3) < 0.01)
  })

  it('draws the same grass every time for a board size', () => {
    assert.strictEqual(grass(24, 9), grass(24, 9))
  })
})

/**
 * Tufts in a grass path, each drawn as three blades
 */
function tuftCount(path: string): number {
  return (path.match(/M/g) ?? []).length / 3
}
