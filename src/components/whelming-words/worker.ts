import { Trainer } from '#rust/whelming-words'
import { Clock } from '../../utils/clock.ts'
import { stepsPerWord, wordInterval } from './config.ts'
import type { FromWorker, ToWorker } from './messages.ts'

let clock: Clock | undefined

main()

function main(): void {
  addEventListener('message', ({ data }: MessageEvent<ToWorker>) => receive(data))
  send({ type: 'ready' })
}

function receive(message: ToWorker): void {
  switch (message.type) {
    case 'create': {
      const trainer = new Trainer(message.text)
      clock = new Clock(() => train(trainer), wordInterval)
      break
    }
    case 'play':
      clock?.start()
      break
    case 'pause':
      clock?.stop()
      break
  }
}

/**
 * Trains a little, then shows what the network makes up now
 */
function train(trainer: Trainer): void {
  const loss = trainer.train(stepsPerWord)
  const word = trainer.generate()

  send({ type: 'frame', word, loss })
}

function send(message: FromWorker): void {
  postMessage(message)
}
