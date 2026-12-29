import type { FromWorker, ToWorker } from './messages.ts'

/**
 * Trains a network in a worker, and keeps its latest results for the page to
 * show.
 *
 * It only ever learns from one text. To train on another, terminate it and make
 * a new one, so leftover messages can't mix old results with new.
 */
export class ModelWorker {
  public readonly trainingText: string

  /**
   * Whether the network trains, or will once the worker is ready
   */
  public isTraining = $state(true)

  /**
   * The loss in every frame so far
   */
  public losses = $state.raw<number[]>([])

  /**
   * The words the network made up in the latest frame
   */
  public generatedWords = $state.raw<string[]>([])

  #worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })

  public constructor(trainingText: string) {
    this.trainingText = trainingText
    this.#worker.addEventListener('message', ({ data }: MessageEvent<FromWorker>) =>
      this.#receive(data),
    )
  }

  public play(): void {
    this.isTraining = true
    this.#send({ type: 'play' })
  }

  public pause(): void {
    this.isTraining = false
    this.#send({ type: 'pause' })
  }

  public terminate(): void {
    this.#worker.terminate()
  }

  #receive(message: FromWorker): void {
    switch (message.type) {
      case 'ready':
        this.#send({ type: 'create', trainingText: this.trainingText })

        // It can be paused before the worker is ready to hear of it
        if (this.isTraining) {
          this.#send({ type: 'play' })
        }
        break
      case 'frame':
        this.generatedWords = message.generatedWords
        this.losses = [...this.losses, message.loss]
        break
    }
  }

  #send(message: ToWorker): void {
    this.#worker.postMessage(message)
  }
}
