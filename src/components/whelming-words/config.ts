/**
 * Milliseconds between made-up words, tweaked by hand.
 *
 * Slow devices take longer to train for each word, so theirs come less often.
 */
export const wordInterval = 125

/**
 * Training steps before each made-up word.
 *
 * As many as a laptop takes in about half of `wordInterval`, which leaves room
 * for slower devices to keep up.
 */
export const stepsPerWord = 250

/**
 * Lines of words on each side of the panel, tweaked by hand
 */
export const lineCount = 12
