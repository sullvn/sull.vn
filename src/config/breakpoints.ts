import type { LengthValue } from 'lightningcss'

/**
 * Widths where layouts change.
 *
 * Container queries can't read CSS variables, so styles refer to these as
 * environment variables, which are filled in when the site builds:
 *
 *     @container (inline-size < env(--narrow))
 */
export const breakpoints: Record<string, LengthValue> = {
  narrow: { value: 640, unit: 'px' },
  wide: { value: 900, unit: 'px' },

  /**
   * Where a babble's date moves below its title, in the list of babbles
   */
  babbleLink: { value: 40, unit: 'ch' },
}
