import type { BoardSize } from './board-size.ts'
import type { Frame, FromWorker, Press, ToWorker } from './messages.ts'

/**
 * The game running in its worker, as the board sees it
 */
export class GameWorker {
  /**
   * The board as it last stood, once the worker has made it
   */
  public frame = $state.raw<Frame>()

  /**
   * Whether the player has pressed anything yet, to tell starting from
   * resuming.
   *
   * Frames can't tell, as a snake that crashes on its first move is parked
   * again before the game draws it moving.
   */
  public isStarted = $state(false)

  /**
   * Whether a press went out while the player was parked, and the move it
   * plays hasn't come back yet.
   *
   * Counting the game as moving meanwhile keeps the instructions from flashing
   * new wording as the game starts.
   */
  #isWaking = $state(false)

  /**
   * Whether the game moves, or will once a waking press comes back
   */
  public isMoving = $derived(this.#isWaking || this.frame?.isParked === false)

  #worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })

  public constructor(size: BoardSize) {
    this.#worker.addEventListener('message', ({ data }: MessageEvent<FromWorker>) => {
      switch (data.type) {
        case 'ready':
          this.#send({ type: 'create', ...size })
          break
        case 'frame':
          this.frame = data
          this.#isWaking = false
          break
      }
    })
  }

  public play(): void {
    this.#send({ type: 'play' })
  }

  public pause(): void {
    this.#send({ type: 'pause' })
  }

  /**
   * Sends a press, once there's a game to receive it
   */
  public press(input: Press['input']): void {
    if (!this.frame) return

    this.isStarted = true
    this.#isWaking = this.frame.isParked
    this.#send({ type: 'press', input })
  }

  public terminate(): void {
    this.#worker.terminate()
  }

  #send(message: ToWorker): void {
    this.#worker.postMessage(message)
  }
}
