/**
 * Calls a function at a regular interval, while running
 */
export class Clock {
  readonly #tick: VoidFunction
  readonly #interval: number
  readonly #env: ClockEnv
  #timer: number | undefined

  /**
   * A stopped clock, which calls `tick` every `interval` milliseconds once
   * started
   */
  public constructor(tick: VoidFunction, interval: number, env: ClockEnv) {
    this.#tick = tick
    this.#interval = interval
    this.#env = env
  }

  /**
   * Starts the clock, with its first tick one interval away.
   *
   * Does nothing while it's running, so the next tick stays on time.
   */
  public start(): void {
    // Browsers reject their timer functions when called as `env`'s methods
    const { setInterval } = this.#env
    this.#timer ??= setInterval(() => this.#run(), this.#interval)
  }

  public stop(): void {
    const { clearInterval } = this.#env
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

/**
 * The timer functions a clock runs on, as browsers provide them
 */
export interface ClockEnv {
  setInterval: (callback: VoidFunction, interval: number) => number
  clearInterval: (timer: number | undefined) => void
}
