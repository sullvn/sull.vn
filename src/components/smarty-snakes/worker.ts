import { Game, Heading, Input, type SnakeBody } from '#rust/smarty-snakes'
import type { Direction, FromWorker, Snake, ToWorker } from './messages.ts'

/**
 * Milliseconds between moves, for eight moves a second
 */
const moveInterval = 125

let game: Game | undefined
let playing = false
let pending = Input.None
let timer: ReturnType<typeof setInterval> | undefined

addEventListener('message', ({ data }: MessageEvent<ToWorker>) => {
  switch (data.type) {
    case 'create':
      game = new Game(data.width, data.height)
      sendFrame(game)
      break
    case 'play':
      playing = true
      if (game && !game.parked) startClock()
      break
    case 'pause':
      playing = false
      stopClock()
      break
    case 'press':
      if (!playing) break
      pending = Input[data.input]

      // Waking up shouldn't wait for the next move
      if (game?.parked) tick()
      break
  }
})

send({ type: 'ready' })

/**
 * Plays a move with the latest input, keeping the clock running only while
 * the player moves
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
  timer ??= setInterval(tick, moveInterval)
}

function stopClock(): void {
  clearInterval(timer)
  timer = undefined
}

function sendFrame(game: Game): void {
  send({
    type: 'frame',
    snakes: game.snakes().map(toSnake),
    food: game.food(),
    parked: game.parked,
  })
}

/**
 * The snake as plain data the page can receive, freeing its WASM memory
 */
function toSnake(body: SnakeBody): Snake {
  const { cells, heading, player } = body
  body.free()

  return { cells, heading: Heading[heading] as Direction, player }
}

function send(message: FromWorker): void {
  postMessage(message)
}
