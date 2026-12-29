/**
 * Calls a function at a regular interval, while running
 */
export class Clock {
  readonly #tick: VoidFunction
  readonly #interval: number
  #timer: ReturnType<typeof setInterval> | undefined

  /**
   * A stopped clock, which calls `tick` every `interval` milliseconds once
   * started
   */
  constructor(tick: VoidFunction, interval: number) {
    this.#tick = tick
    this.#interval = interval
  }

  /**
   * Starts the clock, with its first tick one interval away.
   *
   * Does nothing while it's running, so the next tick stays on time.
   */
  start(): void {
    this.#timer ??= setInterval(() => this.#run(), this.#interval)
  }

  stop(): void {
    clearInterval(this.#timer)
    this.#timer = undefined
  }

  #run(): void {
    try {
      this.#tick()
    } catch (error) {
      // A bug that every later tick would hit again, so stop rather than repeat it
      this.stop()
      throw error
    }
  }
}
