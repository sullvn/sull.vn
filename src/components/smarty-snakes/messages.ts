import type { Cell, Heading, Input } from '#rust/smarty-snakes'

/**
 * Messages the page sends the game worker
 */
export type ToWorker = Start | Play | Pause | Press

/**
 * Messages the game worker sends the page
 */
export type FromWorker = Ready | Frame

/**
 * Starts a game on a board `width` by `height` cells
 */
export interface Start {
  type: 'start'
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
 * The board after a move, row by row
 *
 * `cells` holds a `Cell` code per cell, and `headings` a `Heading` code.
 * `parked` is whether the player waits to be woken.
 *
 */
export interface Frame {
  type: 'frame'
  cells: Uint8Array
  headings: Uint8Array
  parked: boolean
}

/**
 * Names for each `Cell` code, in code order
 *
 * They double as CSS classes. The type ties each name to its code, so
 * renaming or reordering a `Cell` in the crate fails to compile here.
 *
 */
export const cellNames = [
  'empty',
  'food',
  'player-tail',
  'player-head',
  'bot-tail',
  'bot-head',
] as const satisfies CodeNames<typeof Cell>

/**
 * Names for each `Heading` code, in code order, tied to the crate like `cellNames`
 */
export const headingNames = ['none', 'north', 'east', 'south', 'west'] as const satisfies CodeNames<
  typeof Heading
>

/**
 * A heading's name in `headingNames`
 */
export type HeadingName = (typeof headingNames)[number]

/**
 * Each code of a crate's enum paired with its name in kebab case
 */
type CodeNames<Enum> = {
  readonly [Name in keyof Enum & string as Enum[Name] & number]: KebabCase<Name>
}

/**
 * `PlayerTail` as `player-tail`
 */
type KebabCase<Name extends string> = Name extends `${infer First}${infer Rest}`
  ? Rest extends Uncapitalize<Rest>
    ? `${Lowercase<First>}${KebabCase<Rest>}`
    : `${Lowercase<First>}-${KebabCase<Rest>}`
  : Name
