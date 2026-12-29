import { Trainer } from '#rust/whelming-words'
import { Clock } from '#src/utils/clock.ts'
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
      const trainer = new Trainer(message.trainingText)
      let frame = 0
      const tick = () => train(trainer, frameSteps(frame++))
      clock = new Clock(tick, frameInterval, { setInterval, clearInterval })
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
  const generatedWords = Array.from({ length: lineCount }, () => trainer.generate())

  send({ type: 'frame', generatedWords, loss })
}

function send(message: FromWorker): void {
  postMessage(message)
}
