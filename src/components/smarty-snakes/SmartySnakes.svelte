<script lang="ts">
  import { onMount } from 'svelte'
  import { type BoardSize, boardSize } from './board-size.ts'
  import { angles, cellPath, eyes, radius, snakeCorners } from './drawing.ts'
  import { grass } from './grass.ts'
  import { instructions } from './instructions.ts'
  import {
    cellNames,
    type Frame,
    type FromWorker,
    headingNames,
    type Press,
    type ToWorker,
  } from './messages.ts'

  /**
   * Share of the viewport's height the board may fill
   */
  const maxViewportHeight = 0.7

  /**
   * Share of the board that must be on screen to keep playing
   *
   * Below half, too much of the board is hidden to steer safely.
   *
   */
  const minVisible = 0.5

  const id = $props.id()
  let board: HTMLButtonElement
  let worker: Worker | undefined
  let size = $state<BoardSize>()
  let frame = $state<Frame>()

  /**
   * Whether the board has focus, which is when the game plays
   */
  let playing = $state(false)

  /**
   * Whether the player has pressed anything while playing, to tell starting
   * from resuming
   *
   * Frames can't tell, as a snake that crashes on its first move is parked
   * again before the page sees it move.
   *
   */
  let played = $state(false)

  /**
   * Whether a press went out while the player was parked, and the frame
   * showing whether it woke them hasn't come back yet
   *
   * Hiding the instructions meanwhile keeps them from flashing new wording as
   * the game starts.
   *
   */
  let waking = $state(false)

  /**
   * Whether the game is standing still, so the board blurs behind the
   * instructions
   */
  const stopped = $derived(!playing || ((frame?.parked ?? true) && !waking))

  onMount(() => {
    const measured = boardSize(board.clientWidth, innerHeight * maxViewportHeight)
    size = measured

    worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })
    worker.addEventListener('message', ({ data }: MessageEvent<FromWorker>) => {
      switch (data.type) {
        case 'ready':
          send({ type: 'start', ...measured })
          break
        case 'frame':
          frame = data
          waking = false
          break
      }
    })

    const visibility = new IntersectionObserver(
      ([entry]) => {
        if (entry && entry.intersectionRatio < minVisible) board.blur()
      },
      { threshold: minVisible },
    )
    visibility.observe(board)

    return () => {
      visibility.disconnect()
      worker?.terminate()
    }
  })

  function onfocus(): void {
    playing = true
    send({ type: 'play' })
  }

  /**
   * Pauses until the player clicks the board again
   *
   * Leaving the window keeps the board focused, so it would otherwise resume
   * by itself when the player comes back.
   *
   */
  function onblur(event: FocusEvent & { currentTarget: HTMLButtonElement }): void {
    playing = false
    send({ type: 'pause' })
    event.currentTarget.blur()
  }

  function onkeydown(event: KeyboardEvent & { currentTarget: HTMLButtonElement }): void {
    if (event.key === 'Escape') {
      event.currentTarget.blur()
      return
    }

    const input = arrows[event.key]
    if (!input) return

    // Arrows steer instead of scrolling while the board has focus
    event.preventDefault()
    press(input)
  }

  /**
   * Keeps a press on the board from moving focus, which would pause the game
   * until the click lands
   *
   * Safari moves focus off a button pressed with the mouse, and Chrome would
   * focus the board early, rewording the instructions under the pointer. The
   * click focuses the board instead.
   *
   */
  function onmousedown(event: MouseEvent): void {
    event.preventDefault()
  }

  /**
   * Clicks focus the board, which plays the game, and set a parked snake off
   *
   * Pressing the mouse doesn't focus the board, as `onmousedown` holds focus
   * still, and Safari never does.
   *
   */
  function onclick(event: MouseEvent & { currentTarget: HTMLButtonElement }): void {
    event.currentTarget.focus()
    if (frame?.parked) press('Go')
  }

  /**
   * Taps anywhere on the screen turn toward their side of it, while the game
   * moves
   *
   * A stopped game starts again only from a tap on the board, so stray taps
   * can't wake it. A touch that scrolls the page ends without a `pointerup`,
   * so swipes don't steer.
   *
   */
  function steer(event: PointerEvent): void {
    if (event.pointerType !== 'touch' || stopped) return

    press(event.clientX < innerWidth / 2 ? 'TapLeft' : 'TapRight')
  }

  /**
   * Keeps taps off the board from taking its focus, which would pause the game
   *
   * Cancelling a touch's end cancels the click it would make, so a tap on a
   * link steers rather than following it while the game moves.
   *
   */
  function holdFocus(event: TouchEvent): void {
    if (!stopped) event.preventDefault()
  }

  function press(input: Press['input']): void {
    played ||= playing
    waking ||= frame?.parked ?? false
    send({ type: 'press', input })
  }

  function send(message: ToWorker): void {
    worker?.postMessage(message)
  }

  const arrows: Partial<Record<string, Press['input']>> = {
    ArrowUp: 'Up',
    ArrowRight: 'Right',
    ArrowDown: 'Down',
    ArrowLeft: 'Left',
  }
</script>

<svelte:window onpointerup={steer} ontouchend={holdFocus} />

<button
  type="button"
  bind:this={board}
  class:stopped
  class:paused={!playing}
  aria-label="Smarty Snakes"
  aria-describedby={stopped ? `${id}-instructions` : undefined}
  style:--columns={size?.width}
  style:--radius={radius}
  style:border-radius={size && `${(100 * radius) / size.width}% / ${(100 * radius) / size.height}%`}
  {onfocus}
  {onblur}
  {onkeydown}
  {onmousedown}
  {onclick}
>
  {#if size && frame}
    <svg viewBox="0 0 {size.width} {size.height}" aria-hidden="true">
      <path class="grass" d={grass(size.width, size.height)} />

      {#each frame.cells as cell, index (index)}
        {@const name = cellNames[cell]}
        {@const x = index % size.width}
        {@const y = Math.floor(index / size.width)}
        {@const heading = headingNames[frame.headings[index] ?? 0]}
        {#if name === 'food'}
          <circle class="food" cx={x + 0.5} cy={y + 0.5} r={radius} />
        {:else if name && name !== 'empty'}
          <path class="snake {name}" d={cellPath(x, y, snakeCorners(frame, size.width, index))} />
          {#if name.endsWith('-head') && heading && heading !== 'none'}
            <g transform="rotate({angles[heading]} {x + 0.5} {y + 0.5}) translate({x + 0.5 + eyes.ahead} {y + 0.5})">
              {#each [-1, 1] as side (side)}
                <circle class="eye" cy={side * eyes.apart} r={eyes.radius} />
                <circle class="pupil" cx={eyes.pupilAhead} cy={side * eyes.apart} r={eyes.pupilRadius} />
              {/each}
            </g>
          {/if}
        {/if}
      {/each}
    </svg>

    {#if stopped}
      {@const lines = instructions({ played, focused: playing })}
      <span class="instructions" id="{id}-instructions">
        {#each ['mouse', 'touch'] as const as device (device)}
          <span class={device}>
            {#each lines[device] as line (line)}
              <span>{line}</span>
            {/each}
          </span>
        {/each}
      </span>
    {/if}
  {/if}
</button>

<style>
  button {
    /*
     * The game's own colors, apart from the site's: a temple of carved jade,
     * where the player is gold leaf among stone serpents, chasing rubies.
     *
     * The player is the most saturated color and stands furthest from the
     * field in lightness. Bots are muted and sit near the field, so they read
     * clearly but never outshine the player. `--tint` is what tails pale
     * toward, and `--glow` lights the player and food in their own colors.
     */
    --field: oklch(0.3 0.05 165);
    --grass: oklch(0.35 0.06 165);
    --player: oklch(0.86 0.16 88);
    --bot: oklch(0.46 0.03 165);
    --food: oklch(0.6 0.22 20);
    --panel: oklch(0.18 0.03 165);
    --ink: oklch(0.95 0.06 88);
    --tint: var(--white);
    --glow: drop-shadow(0 0 0.15rem currentColor);

    display: grid;
    container-type: inline-size;
    inline-size: 100%;
    padding: 0;
    border: none;
    overflow: hidden;
    font: inherit;
    color: var(--ink);
    background: var(--field);
    touch-action: manipulation;

    /* The instructions show whether the board is in play */
    outline: none;
  }

  /* The board and its instructions share one spot, the instructions on top */
  button > * {
    grid-area: 1 / 1;
  }

  svg {
    display: block;
    inline-size: 100%;
    transition: filter 0.2s;
  }

  .stopped svg {
    filter: blur(0.375rem);
  }

  /* A paused board waits for a click to play */
  .paused {
    cursor: pointer;
  }

  /* Rounded like the board, by its radius in cells */
  .instructions {
    z-index: 1;
    place-self: center;
    padding: 1em 1.5em;
    border-radius: calc(var(--radius) * 100cqi / var(--columns));
    text-align: center;
    background: var(--panel);
  }

  .mouse,
  .touch {
    display: flex;
    flex-direction: column;
    gap: 1em;
  }

  /* How to turn is a reminder, quieter than what to do now */
  .mouse > :nth-child(2),
  .touch > :nth-child(2) {
    color: color-mix(in oklab, var(--ink) 70%, var(--panel));
  }

  .touch {
    display: none;
  }

  @media (pointer: coarse) {
    .mouse {
      display: none;
    }

    .touch {
      display: flex;
    }
  }

  .grass {
    fill: none;
    stroke: var(--grass);
    stroke-width: 0.06;
    stroke-linecap: round;
  }

  /* A hairline of overlap hides antialiased seams between a snake's cells */
  .snake {
    fill: currentColor;
    stroke: currentColor;
    stroke-width: 0.04;
  }

  /*
   * Tails are a touch paler than heads, marking where the head ends. They
   * pale toward white, as mixing toward the field muddies them.
   */
  .player-tail {
    color: color-mix(in oklab, var(--player) 93%, var(--tint));
  }

  .player-head {
    color: var(--player);
  }

  .player-head,
  .player-tail,
  .food {
    filter: var(--glow);
  }

  .bot-tail {
    color: color-mix(in oklab, var(--bot) 93%, var(--tint));
  }

  .bot-head {
    color: var(--bot);
  }

  .food {
    color: var(--food);
    fill: currentColor;
  }

  /* Eyes sit on the snake rather than the page, so they keep their colors in dark mode */
  .eye {
    fill: var(--white);
  }

  .pupil {
    fill: var(--black);
  }

  /*
   * In dark mode, desert sand: a turquoise sidewinder among dusty rattlers,
   * after prickly pears. The light board stands out on the dark page.
   */
  @media (prefers-color-scheme: dark) {
    button {
      --field: oklch(0.86 0.06 80);
      --grass: oklch(0.79 0.07 70);
      --player: oklch(0.52 0.15 200);
      --bot: oklch(0.7 0.05 65);
      --food: oklch(0.58 0.22 350);
      --panel: oklch(0.32 0.05 55);
      --ink: oklch(0.95 0.03 80);
      --glow: none;
    }
  }
</style>
