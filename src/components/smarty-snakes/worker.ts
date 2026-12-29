import { Game, type Input } from '#rust/smarty-snakes'
import { Clock } from '#src/utils/clock.ts'
import { moveInterval } from './config.ts'
import { toPoints } from './geometry.ts'
import type { FromWorker, SnakeBody, ToWorker } from './messages.ts'

let game: Game | undefined
let pending: Input | undefined
const clock = new Clock(tick, moveInterval, { setInterval, clearInterval })

main()

function main(): void {
  addEventListener('message', ({ data }: MessageEvent<ToWorker>) => receive(data))
  send({ type: 'ready' })
}

function receive(message: ToWorker): void {
  switch (message.type) {
    case 'create':
      game = new Game(message.width, message.height)
      sendFrame(game)
      break
    case 'play':
      if (game && !game.isParked) {
        clock.start()
      }
      break
    case 'pause':
      clock.stop()
      pending = undefined
      break
    case 'press':
      pending = message.input

      // A parked game has no clock running, so the press plays its move now
      if (game?.isParked) {
        tick()
      }
      break
  }
}

/**
 * Plays a move with the latest input, keeping the clock running only while
 * the player moves
 */
function tick(): void {
  if (!game) return

  game.tick(pending)
  pending = undefined
  sendFrame(game)

  if (game.isParked) {
    clock.stop()
  } else {
    clock.start()
  }
}

function sendFrame(game: Game): void {
  const bodies = game.bodies().map((body): SnakeBody => {
    const { cells, heading, isPlayer } = body
    body.free()

    return { cells: toPoints(cells), heading, isPlayer }
  })

  send({ type: 'frame', bodies, food: toPoints(game.food()), isParked: game.isParked })
}

function send(message: FromWorker): void {
  postMessage(message)
}
