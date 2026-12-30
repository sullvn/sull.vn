import { space } from './spacing'

export const bodyMaxWidth = '80rem'
export const bodyGap = space.xl
export const bodyPaddingBlockStart = `max(${space.m}, env(safe-area-inset-top))`
export const bodyPaddingBlockEnd = `max(${space.m}, env(safe-area-inset-bottom))`
export const bodyPaddingInlineStart = `max(${space.m}, env(safe-area-inset-left))`
export const bodyPaddingInlineEnd = `max(${space.m}, env(safe-area-inset-right))`
export const printBodyPaddingBlockStart = space.l

/**
 * Thickness of the line under links, tweaked by hand
 */
export const linkLineThickness = '0.2em'

/**
 * Corner radius of panels and controls, tweaked by hand
 */
export const corner = '0.5rem'

/**
 * Space between a panel's edges and its content
 */
export const panelPadding = space.s

/**
 * Space inside and around controls that sit on a panel
 */
export const controlPadding = space.xs

export const homeRowGap = '3rem'

/**
 * Space between a babble's title and date in the list of babbles
 */
export const babbleLinkGap = '4ch'

export const resume = {
  curveSize: '12cqi',

  /**
   * Space between a company and the time spent there
   */
  roleGap: '0.6em',

  /**
   * Space below the name on narrow screens
   */
  nameGap: '1em',
}
