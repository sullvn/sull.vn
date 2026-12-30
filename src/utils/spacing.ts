/**
 * Compute a space from a scale where each step doubles the last.
 *
 *     i   |  size
 *    -----+--------
 *     -1  |  0.5rem
 *      0  |  1rem  ← base
 *      1  |  2rem
 *      2  |  4rem
 *      3  |  8rem
 */
export function spaceScale(position: number): string {
  return `${2 ** position}rem`
}
