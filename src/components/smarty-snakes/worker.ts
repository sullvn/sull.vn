import { Game, Input } from '#rust/smarty-snakes'
import type { FromWorker, SnakeBody, ToWorker } from './messages.ts'

let game: Game | undefined
let pending = Input.None
let clock: ReturnType<typeof setInterval> | undefined

addEventListener('message', ({ data }: MessageEvent<ToWorker>) => {
  switch (data.type) {
    case 'create':
      game = new Game(data.width, data.height)
      sendFrame(game)
      break
    case 'play':
      if (game && !game.parked) startClock()
      break
    case 'pause':
      stopClock()
      pending = Input.None
      break
    case 'press':
      pending = Input[data.input]

      // A parked game has no clock running, so a press that wakes it plays its move now
      if (game?.parked) tick()
      break
  }
})

send({ type: 'ready' })

/**
 * Plays a move with the latest input, keeping the clock running only while
 * the player moves
 *
 */
function tick(): void {
  if (!game) return

  game.tick(pending)
  pending = Input.None
  sendFrame(game)

  if (game.parked) stopClock()
  else startClock()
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

    return { cells, heading, player }
  })

  send({ type: 'frame', bodies, food: game.food(), parked: game.parked })
}

function send(message: FromWorker): void {
  postMessage(message)
}

/**
 * Milliseconds between moves, tweaked by hand
 */
const moveInterval = 125
