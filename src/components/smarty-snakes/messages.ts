import type { Heading, Input } from '#rust/smarty-snakes'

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
 * The player has looked away, so the game holds still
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
  bodies: SnakeBody[]
  food: Int32Array
  parked: boolean
}

/**
 * A living snake
 *
 * `cells` holds an `x, y` pair per cell, from head to tail.
 *
 */
export interface SnakeBody {
  cells: Int32Array
  heading: Heading
  player: boolean
}
