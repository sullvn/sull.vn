import type { Heading, Input, SnakeBody } from '#rust/smarty-snakes'

/**
 * Messages the page sends the game worker
 */
export type ToWorker = Create | Play | Pause | Press

/**
 * Messages the game worker sends the page
 */
export type FromWorker = Ready | Frame

/**
 * Creates a game on a board `width` by `height` cells
 */
export interface Create {
  type: 'create'
  width: number
  height: number
}

/**
 * The player is looking at the board, so presses count and moves play
 */
export interface Play {
  type: 'play'
}

/**
 * The player has looked away, so the game holds still and ignores presses
 */
export interface Pause {
  type: 'pause'
}

/**
 * A key press, tap or click, by its name in `Input`
 *
 * Names rather than codes keep the page from loading the game's WASM.
 *
 */
export interface Press {
  type: 'press'
  input: keyof typeof Input
}

/**
 * The worker has loaded the game and is listening
 *
 * Messages sent before this are lost, as the worker only starts listening
 * once its WASM loads.
 *
 */
export interface Ready {
  type: 'ready'
}

/**
 * The board after a move
 *
 * `food` holds an `x, y` pair per piece of food. `parked` is whether the
 * player waits to be woken.
 *
 */
export interface Frame {
  type: 'frame'
  snakes: Snake[]
  food: Int32Array
  parked: boolean
}

/**
 * A living snake, with its heading by name for the same reason as `Press`
 */
export interface Snake extends Pick<SnakeBody, 'cells' | 'player'> {
  heading: Direction
}

/**
 * The way a snake's head faces, by its name in `Heading`
 */
export type Direction = keyof typeof Heading
