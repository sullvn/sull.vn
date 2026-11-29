/**
 * Lines telling the player how to get the game moving, for each way of
 * playing
 *
 * The first line says what to do. Before the first move, a second line says
 * how to turn, unless the first already did.
 *
 */
export function instructions({ played, focused }: Progress): Instructions {
  const verb = played ? 'resume' : 'start'
  const mouse = focused ? `Press an arrow key to ${verb}` : `Click here to ${verb}`
  const touch = `Tap here to ${verb}`

  if (played) return { mouse: [mouse], touch: [touch] }

  return {
    mouse: focused ? [mouse] : [mouse, 'Use arrow keys to turn'],
    touch: [touch, 'Tap left or right to turn'],
  }
}

/**
 * Where the player is with the game
 */
export interface Progress {
  /**
   * Whether they've moved yet
   */
  played: boolean

  /**
   * Whether the board has focus, so arrow keys reach it
   */
  focused: boolean
}

/**
 * Lines for players with a mouse and keyboard, and for touch screens
 */
export interface Instructions {
  mouse: string[]
  touch: string[]
}
