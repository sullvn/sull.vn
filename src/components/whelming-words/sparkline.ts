/**
 * A line through `values`, as the points of an SVG polyline.
 *
 * It fills a box 1 wide and 1 high. Values run from left to right, with the
 * largest at the top and the smallest at the bottom:
 *
 *     sparkline([5, 2, 1]) // '0,0 0.5,0.75 1,1'
 *
 * Values that are all the same run along the top.
 */
export function sparkline(values: number[]): string {
  const max = Math.max(...values)
  const min = Math.min(...values)

  // Without a second value, or a different one, there's nothing to scale by
  const width = values.length - 1 || 1
  const height = max - min || 1

  return values.map((value, index) => `${index / width},${(max - value) / height}`).join(' ')
}
