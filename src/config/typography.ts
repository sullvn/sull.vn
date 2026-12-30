import { fontScale } from '../utils/typography'
import { GOLDEN_RATIO } from '../utils/math'
import { space } from './spacing'

/**
 * Base font size (px).
 *
 * Directly used for:
 *
 * - Prose text size
 *
 * - Definition of `rem`, for various text-relative sizing
 *
 * Should be the default browser size (16px) or something
 * super close.
 *
 * In this instance, we use 17px as it's what Apple uses
 * for the same font stack and I'm a talentless sheep.
 */
export const baseFontSizePx = 17

/**
 * Root font size (in non-adjusted rem).
 *
 * There's a problem if you just set the root font size to
 * the base font size, in pixels. This tends to override
 * user font preferences, if they've set their browser to
 * display larger or smaller text.
 *
 * A way around this is to set it in em, rem, or percent.
 *
 * Setting it using `rem` feels kinda weird, but I like it,
 * as it's basically saying "define the current rem in the
 * old rem".
 */
export const rootFontSize = `${baseFontSizePx / 16}rem`

/**
 * Base font size when printing (px).
 *
 * Paper is read closer than a screen, so a smaller base
 * size reads comfortably and fits more on a page.
 */
export const printFontSizePx = 13

/**
 * Root font size when printing (in non-adjusted rem).
 *
 * Same approach as `rootFontSize`, to respect user font
 * preferences.
 */
export const printRootFontSize = `${printFontSizePx / 16}rem`

/**
 * System font stack
 *
 * @see https://systemfontstack.com
 */
export const fontFamily =
  '-apple-system, BlinkMacSystemFont, avenir next, avenir, segoe ui, helvetica neue, helvetica, Cantarell, Ubuntu, roboto, noto, arial, sans-serif'

export const codeFontFamily =
  "Menlo, Consolas, Monaco, 'Adwaita Mono', 'Liberation Mono', 'Lucida Console', monospace"

interface Typography {
  fontSize: string
  lineHeight: string
  lineGap: string
  maxWidth: string
  headingMaxWidth: string
  paragraphGap: string
  listGap: string
  listIndent: string
  listMarginBlock: string
  headingGap: string
  headingGapTop: string
  codeFontSize: string
  blockGap: string
  codeBlockPadding: string
}

export const headings = {
  h1: { fontSize: fontScale(5) },
  h2: { fontSize: fontScale(4) },
  h3: { fontSize: fontScale(3) },
  h4: { fontSize: fontScale(2) },
  h5: { fontSize: fontScale(1) },
  h6: { fontSize: fontScale(0) },
}

const paragraphGapEm = 2
const lineHeight = 'calc(1em + 0.5rem)'

/**
 * Empty space between two lines of text, from the bottom of one line's letters
 * to the top of the next line's capitals.
 *
 *     First line   ───────────── baseline ────────┐
 *                    ↕ lineGap                    │
 *                  ───────────── top of capitals  │ lineHeight
 *     Second line    ↕ 1cap                       │
 *                  ───────────── baseline ────────┘
 *
 * Use it as a `gap` to make two elements look like lines of the same text. That
 * works because the CSS reset trims the space above and below text.
 */
const lineGap = `calc(${lineHeight} - 1cap)`

/**
 * Empty space between list items. It's larger than the space between lines, so
 * a wrapped line looks closer to its own item than to the next one.
 *
 *     • A long item that
 *                              ↕ lineGap
 *       wraps onto a new line
 *
 *                              ↕ listGap = lineGap + space.xs
 *
 *     • The next item
 */
const listGap = `calc(${lineGap} + ${space.xs})`

const headingGapEm = paragraphGapEm
const headingGapTopEm = 2 * GOLDEN_RATIO

export const prose: Typography = {
  fontSize: fontScale(0),
  lineHeight,
  lineGap,
  maxWidth: '60rch',

  // Wider than the text, so centered headings start to its left
  headingMaxWidth: '70rch',

  paragraphGap: `${paragraphGapEm}em`,
  listGap,
  listIndent: space.m,
  listMarginBlock: space.l,
  headingGap: `${headingGapEm}em`,
  headingGapTop: `${headingGapTopEm}em`,
  codeFontSize: fontScale(-1),
  blockGap: space.xl,
  codeBlockPadding: space.m,
}

export const backArrow = {
  fontSize: headings.h1.fontSize,
}

export const resume = {
  nameFontSize: '8cqi',
  narrowNameFontSize: '12cqi',
}

export const notFound = {
  fontSize: fontScale(8),
}

/**
 * Light-on-dark is punchier. Reduce weight a bit to compensate.
 */
export const headingFontWeight = {
  light: 900,
  dark: 800,
}
