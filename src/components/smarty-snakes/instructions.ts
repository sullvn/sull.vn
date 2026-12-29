/**
 * What to tell the player to get the game moving, for each way of playing
 */
export function instructions({ isStarted, isFocused }: Progress): Instructions {
  const verb = isStarted ? 'resume' : 'start'
  const mouseAction = isFocused ? `Press an arrow key to ${verb}` : `Click here to ${verb}`
  const touchAction = `Tap here to ${verb}`

  if (isStarted) return { mouse: { action: mouseAction }, touch: { action: touchAction } }

  return {
    mouse: isFocused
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
  isStarted: boolean

  /**
   * Whether the board has focus, so arrow keys reach it
   */
  isFocused: boolean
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
