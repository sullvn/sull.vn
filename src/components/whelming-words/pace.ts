import { firstSteps, maxSteps, stepsGrowth } from './config.ts'

/**
 * How many training steps to take in a frame, counting frames from 0.
 *
 * The network improves fastest at the start, so the first frames take only a few
 * steps each. That makes the progress slow enough to watch.
 *
 * Later steps improve it less and less. Each frame takes more of them than the
 * one before, up to `maxSteps`, so training doesn't drag on.
 */
export function frameSteps(frame: number): number {
  return Math.min(maxSteps, Math.round(firstSteps * stepsGrowth ** frame))
}
