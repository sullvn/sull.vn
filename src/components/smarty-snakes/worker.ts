import { Game, type Input } from '#rust/smarty-snakes'
import { moveInterval } from './config.ts'
import { toPoints } from './geometry.ts'
import type { FromWorker, SnakeBody, ToWorker } from './messages.ts'

let game: Game | undefined
let pending: Input | undefined
let clock: ReturnType<typeof setInterval> | undefined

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
      if (game && !game.parked) {
        startClock()
      }
      break
    case 'pause':
      stopClock()
      pending = undefined
      break
    case 'press':
      pending = message.input

      // A parked game has no clock running, so the press plays its move now
      if (game?.parked) {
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

  try {
    game.tick(pending)
  } catch (error) {
    // A bug that every later move would hit again, so stop rather than repeat it
    stopClock()
    throw error
  }
  pending = undefined
  sendFrame(game)

  if (game.parked) {
    stopClock()
  } else {
    startClock()
  }
}

function startClock(): void {
  clock ??= setInterval(tick, moveInterval)
}

function stopClock(): void {
  clearInterval(clock)
  clock = undefined
}

function sendFrame(game: Game): void {
  const bodies = game.bodies().map((body): SnakeBody => {
    const { cells, heading, player } = body
    body.free()

    return { cells: toPoints(cells), heading, player }
  })

  send({ type: 'frame', bodies, food: toPoints(game.food()), parked: game.parked })
}

function send(message: FromWorker): void {
  postMessage(message)
}
