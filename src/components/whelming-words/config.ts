/**
 * Milliseconds between frames, tweaked by hand.
 *
 * Slow devices take longer to train for each frame, so theirs come less often.
 */
export const frameInterval = 125

/**
 * Training steps in the first frame, few enough to show an untrained network
 */
export const firstSteps = 2

/**
 * How many times more steps each frame takes than the one before, tweaked by
 * hand
 */
export const stepsGrowth = 1.1

/**
 * Most training steps in a frame.
 *
 * As many as a laptop takes in about half of `frameInterval`, which leaves room
 * for slower devices to keep up.
 */
export const maxSteps = 250

/**
 * Lines of words on each side of the panel, tweaked by hand
 */
export const lineCount = 12
