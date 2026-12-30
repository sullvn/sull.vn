import { describe, it } from 'node:test'
import assert from 'node:assert'
import { transform } from 'lightningcss'
import { breakpointVisitor } from './breakpoints.ts'

describe('breakpointVisitor', () => {
  it('fills in breakpoints', () => {
    assert.strictEqual(
      compile('@container (inline-size < env(--small)) { a { top: 0 } }'),
      '@container (inline-size<20ch){a{top:0}}',
    )
  })

  it("leaves the browser's own variables", () => {
    assert.strictEqual(
      compile('a { top: env(safe-area-inset-top) }'),
      'a{top:env(safe-area-inset-top)}',
    )
  })

  it('rejects unknown breakpoints', () => {
    assert.throws(
      () => compile('@container (inline-size < env(--huge)) { a { top: 0 } }'),
      /--huge/,
    )
  })
})

function compile(css: string): string {
  const { code } = transform({
    filename: 'test.css',
    code: Buffer.from(css),
    minify: true,
    visitor: breakpointVisitor({ small: { value: 20, unit: 'ch' } }),
  })
  return code.toString()
}
