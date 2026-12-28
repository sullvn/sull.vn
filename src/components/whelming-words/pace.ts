import { firstSteps, maxSteps, stepsGrowth } from './config.ts'

/**
 * Training steps to take in a frame, counting frames from 0.
 *
 * A network learns the most in its first steps, so they're spread over many
 * frames. Later steps change less, so frames take more and more of them, up to
 * `maxSteps`.
 */
export function frameSteps(frame: number): number {
  return Math.min(maxSteps, Math.round(firstSteps * stepsGrowth ** frame))
}
