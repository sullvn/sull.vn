import type { EnvironmentVariable, LengthValue, TokenOrValue } from 'lightningcss'

/**
 * Lightning CSS visitor that replaces breakpoint names with their widths.
 *
 * For example, if `narrow` is 640px, then this:
 *
 *     @container (inline-size < env(--narrow))
 *
 * Becomes this:
 *
 *     @container (inline-size < 640px)
 *
 * Every `env()` name starting with `--` must be a breakpoint. Browsers have
 * names of their own, such as `safe-area-inset-top`. Those never start with
 * `--`, so they're left alone.
 */
export function breakpointVisitor(breakpoints: Record<string, LengthValue>): {
  EnvironmentVariable(variable: EnvironmentVariable): TokenOrValue | undefined
} {
  return {
    EnvironmentVariable({ name }) {
      if (name.type !== 'custom') return

      const breakpoint = breakpoints[name.ident.slice(2)]
      if (!breakpoint) throw new Error(`There's no breakpoint called ${name.ident}`)

      return { type: 'length', value: breakpoint }
    },
  }
}
