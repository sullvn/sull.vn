import { lineCount } from './config.ts'
import type { FromWorker, ToWorker } from './messages.ts'

/**
 * A network training in its worker, as the page sees it.
 *
 * Each one learns from a single text. New text takes a new worker, so late
 * frames from an old network can't mix with the new one's.
 */
export class TrainerWorker {
  readonly text: string

  /**
   * Whether the network trains, or will once the worker is ready
   */
  training = $state(true)

  /**
   * The loss in every frame so far
   */
  losses = $state.raw<number[]>([])

  /**
   * The latest made-up words, one for each line.
   *
   * New words replace old ones from top to bottom, then start over.
   */
  words = $state.raw<string[]>(Array(lineCount).fill(''))

  #worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })

  constructor(text: string) {
    this.text = text
    this.#worker.addEventListener('message', ({ data }: MessageEvent<FromWorker>) => {
      switch (data.type) {
        case 'ready':
          this.#send({ type: 'create', text })

          // It can be paused before the worker is ready to hear of it
          if (this.training) {
            this.#send({ type: 'play' })
          }
          break
        case 'frame':
          this.words = this.words.with(this.losses.length % lineCount, data.word)
          this.losses = [...this.losses, data.loss]
          break
      }
    })
  }

  play(): void {
    this.training = true
    this.#send({ type: 'play' })
  }

  pause(): void {
    this.training = false
    this.#send({ type: 'pause' })
  }

  terminate(): void {
    this.#worker.terminate()
  }

  #send(message: ToWorker): void {
    this.#worker.postMessage(message)
  }
}
