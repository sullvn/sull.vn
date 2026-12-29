/**
 * Share of a live element that must be on screen to keep it running.
 *
 * A live element computes as it goes, such as a game, or a network in training.
 * Browsers don't pause that work when it scrolls away, so it has to pause itself.
 *
 * Below half, too much is hidden to follow what it's doing, or to steer a game
 * safely.
 */
export const minVisible = 0.5
