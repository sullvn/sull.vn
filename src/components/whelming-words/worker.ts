import { Trainer } from '#rust/whelming-words'
import { Clock } from '../../utils/clock.ts'
import { frameInterval, lineCount } from './config.ts'
import type { FromWorker, ToWorker } from './messages.ts'
import { frameSteps } from './pace.ts'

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
      let frame = 0
      clock = new Clock(() => train(trainer, frameSteps(frame++)), frameInterval)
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
 * Trains a little, then shows what the network makes up now.
 *
 * Every word comes from the same network, so together they show how much it
 * has learned.
 */
function train(trainer: Trainer, steps: number): void {
  const loss = trainer.train(steps)
  const words = Array.from({ length: lineCount }, () => trainer.generate())

  send({ type: 'frame', words, loss })
}

function send(message: FromWorker): void {
  postMessage(message)
}
