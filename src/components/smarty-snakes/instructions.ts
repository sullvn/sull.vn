/**
 * What to tell the player to get the game moving, for each way of playing
 *
 * Until the player first presses anything, a hint says how to turn, unless
 * the action already did.
 *
 */
export function instructions({ played, focused }: Progress): Instructions {
  const verb = played ? 'resume' : 'start'
  const mouseAction = focused ? `Press an arrow key to ${verb}` : `Click here to ${verb}`
  const touchAction = `Tap here to ${verb}`

  if (played) return { mouse: { action: mouseAction }, touch: { action: touchAction } }

  return {
    mouse: focused
      ? { action: mouseAction }
      : { action: mouseAction, hint: 'Use arrow keys to turn' },
    touch: { action: touchAction, hint: 'Tap left or right to turn' },
  }
}

/**
 * Where the player is with the game
 */
export interface Progress {
  /**
   * Whether they've pressed anything yet
   */
  played: boolean

  /**
   * Whether the board has focus, so arrow keys reach it
   */
  focused: boolean
}

/**
 * Instructions for players with a mouse and keyboard, and for touch screens
 */
export interface Instructions {
  mouse: Instruction
  touch: Instruction
}

/**
 * What to do now, and maybe a reminder of how to turn
 */
export interface Instruction {
  action: string
  hint?: string
}
