import type { EnvironmentVariable, LengthValue, TokenOrValue } from 'lightningcss'

/**
 * Fills in breakpoints, as a Lightning CSS visitor.
 *
 * Takes over every environment variable starting with `--`. The browser's own,
 * such as `safe-area-inset-top`, are left as they are.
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
