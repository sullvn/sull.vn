import type * as Wasm from '#rust/smarty-snakes'
import type { Point } from './geometry.ts'

/**
 * Messages the game sends its worker
 */
export type ToWorker = Create | Play | Pause | Press

/**
 * Messages the worker sends the game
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
 * The board has focus, so moves play
 */
export interface Play {
  type: 'play'
}

/**
 * The board lost focus, so the game holds still
 */
export interface Pause {
  type: 'pause'
}

/**
 * A key press, tap or click, by its name in `Input`.
 *
 * Names rather than codes keep the game from loading its WASM outside the
 * worker.
 */
export interface Press {
  type: 'press'
  input: Exclude<keyof typeof Wasm.Input, 'None'>
}

/**
 * The worker has loaded the game and is listening.
 *
 * Messages sent before this are lost, as the worker only starts listening
 * once its WASM loads.
 */
export interface Ready {
  type: 'ready'
}

/**
 * The board as it stands
 */
export interface Frame {
  type: 'frame'
  bodies: SnakeBody[]
  food: Point[]

  /**
   * Whether the player waits to be woken
   */
  parked: boolean
}

/**
 * A living snake, copied out of the game's WASM memory
 */
export interface SnakeBody {
  /**
   * Its cells from head to tail
   */
  cells: Point[]

  heading: Wasm.Direction
  player: boolean
}
