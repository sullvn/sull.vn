/**
 * Messages the page sends its worker
 */
export type ToWorker = Create | Play | Pause

/**
 * Messages the worker sends the page
 */
export type FromWorker = Ready | Frame

/**
 * Creates an untrained network for the words in `trainingText`, one per line
 */
export interface Create {
  type: 'create'
  trainingText: string
}

/**
 * Trains until paused
 */
export interface Play {
  type: 'play'
}

/**
 * Holds training where it is
 */
export interface Pause {
  type: 'pause'
}

/**
 * The worker has loaded the network's code and is listening.
 *
 * Messages sent before this are lost, as the worker only starts listening
 * once its WASM loads.
 */
export interface Ready {
  type: 'ready'
}

/**
 * How training is going
 */
export interface Frame {
  type: 'frame'

  /**
   * Words the network just made up, any of which can be empty
   */
  generatedWords: string[]

  /**
   * Mean loss since the last frame
   */
  loss: number
}
