import type { Press } from './messages.ts'

/**
 * The press an arrow key makes, if `key` is one.
 *
 * Arrows with a modifier are the browser's shortcuts, such as Back, so they
 * make no press.
 */
export function keyInput({ key, altKey, ctrlKey, metaKey }: Keys): Press['input'] | undefined {
  if (altKey || ctrlKey || metaKey) return undefined

  return arrows[key]
}

/**
 * The press a tap at `x` makes, on the left or right half of a screen `width`
 * wide
 */
export function tapInput(x: number, width: number): 'TapLeft' | 'TapRight' {
  return x < width / 2 ? 'TapLeft' : 'TapRight'
}

/**
 * What a key press says about which keys are down
 */
export type Keys = Pick<KeyboardEvent, 'key' | 'altKey' | 'ctrlKey' | 'metaKey'>

const arrows: Record<string, Press['input']> = {
  ArrowUp: 'Up',
  ArrowRight: 'Right',
  ArrowDown: 'Down',
  ArrowLeft: 'Left',
}
