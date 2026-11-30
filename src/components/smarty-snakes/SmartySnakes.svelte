<script lang="ts">
  import { onMount } from 'svelte'
  import { type BoardSize, boardSize } from './board-size.ts'
  import { centers, drawSnake, eyes, radius } from './drawing.ts'
  import { grass } from './grass.ts'
  import { instructions } from './instructions.ts'
  import type { Frame, FromWorker, Press, ToWorker } from './messages.ts'

  const id = $props.id()
  let board: HTMLButtonElement
  let worker: Worker | undefined
  let size = $state.raw<BoardSize>()
  let frame = $state.raw<Frame>()

  /**
   * Whether the board has focus, which is when the game plays
   */
  let focused = $state(false)

  /**
   * Whether the player has pressed anything yet, to tell starting from
   * resuming
   *
   * Frames can't tell, as a snake that crashes on its first move is parked
   * again before the page sees it move.
   *
   */
  let played = $state(false)

  /**
   * Whether a press went out while the player was parked, and the move it
   * plays hasn't come back yet
   *
   * Hiding the instructions meanwhile keeps them from flashing new wording as
   * the game starts.
   *
   */
  let waking = $state(false)

  /**
   * Whether the game is standing still, so the drawing blurs behind the
   * instructions
   *
   */
  const stopped = $derived(!focused || ((frame?.parked ?? true) && !waking))

  /**
   * Whether the instructions are on the board, which waits for the first frame
   */
  const showInstructions = $derived(frame !== undefined && stopped)

  const grassPath = $derived(size && grass(size.width, size.height))
  const help = $derived(instructions({ played, focused }))

  onMount(() => {
    const measured = boardSize(board.clientWidth, innerHeight * maxViewportHeight)
    size = measured

    worker = new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })
    worker.addEventListener('message', ({ data }: MessageEvent<FromWorker>) => {
      switch (data.type) {
        case 'ready':
          send({ type: 'create', ...measured })
          break
        case 'frame':
          frame = data
          waking = false
          break
      }
    })

    const visibility = new IntersectionObserver(
      (entries) => {
        const latest = entries.at(-1)
        if (latest && latest.intersectionRatio < minVisible) board.blur()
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
    focused = true
    send({ type: 'play' })
  }

  /**
   * Pauses until the player clicks the board again
   *
   * Leaving the window keeps the board focused, so it would otherwise resume
   * by itself when the player comes back.
   *
   */
  function onblur(): void {
    focused = false
    send({ type: 'pause' })
    board.blur()
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      board.blur()
      return
    }

    // Arrows with a modifier are the browser's shortcuts, such as Back
    if (event.altKey || event.ctrlKey || event.metaKey) return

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
   */
  function onclick(): void {
    board.focus()
    if (frame?.parked) press('Click')
  }

  /**
   * Taps anywhere on the screen turn toward their side of it, while the game
   * moves
   *
   * A stopped game ignores them: while paused, one would steer the first move
   * after resuming, and a parked snake wakes only from a tap on the board, as
   * its click. A touch that scrolls the page ends without a `pointerup`, so
   * swipes don't steer.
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
    if (!stopped && event.cancelable) event.preventDefault()
  }

  /**
   * Sends a press, once the game is there to receive it
   */
  function press(input: Press['input']): void {
    if (!frame) return

    played = true
    waking = frame.parked
    send({ type: 'press', input })
  }

  function send(message: ToWorker): void {
    worker?.postMessage(message)
  }

  const arrows: Record<string, Press['input']> = {
    ArrowUp: 'Up',
    ArrowRight: 'Right',
    ArrowDown: 'Down',
    ArrowLeft: 'Left',
  }

  /**
   * Share of the viewport's height the board may fill, tweaked by hand
   */
  const maxViewportHeight = 0.7

  /**
   * Share of the board that must be on screen to keep playing
   *
   * Below half, too much of the board is hidden to steer safely.
   *
   */
  const minVisible = 0.5
</script>

<svelte:window onpointerup={steer} ontouchend={holdFocus} />

<button
  type="button"
  bind:this={board}
  class={{ stopped }}
  aria-label="Smarty Snakes"
  aria-describedby={showInstructions ? `${id}-instructions` : undefined}
  style:--columns={size?.width}
  style:--rows={size?.height}
  style:--radius={radius}
  {onfocus}
  {onblur}
  {onkeydown}
  {onmousedown}
  {onclick}
>
  {#if size && frame}
    <svg viewBox="0 0 {size.width} {size.height}" aria-hidden="true">
      <path class="grass" d={grassPath} />

      {#each centers(frame.food) as { x, y }}
        <circle class="food" cx={x} cy={y} r={radius} />
      {/each}

      {#each frame.bodies as body}
        {@const { head, tail, eyeTransform } = drawSnake(body)}
        <g class={['snake', body.player ? 'player' : 'bot']}>
          <path class="head" d={head} />
          {#each tail as piece}
            <path d={piece} />
          {/each}
          <g transform={eyeTransform}>
            {#each [-1, 1] as side}
              <circle class="eye" cy={side * eyes.aside} r={eyes.radius} />
              <circle class="pupil" cx={eyes.pupilAhead} cy={side * eyes.aside} r={eyes.pupilRadius} />
            {/each}
          </g>
        </g>
      {/each}
    </svg>

    {#if showInstructions}
      <span class="instructions" id="{id}-instructions">
        {#each ['mouse', 'touch'] as const as device}
          {@const { action, hint } = help[device]}
          <span class={device}>
            <span>{action}</span>
            {#if hint}
              <span class="hint">{hint}</span>
            {/if}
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
     * clearly but never outshine the player. `--glow` lights the player and
     * food in their own colors.
     *
     */
    --field: oklch(0.3 0.05 165);
    --grass: oklch(0.35 0.06 165);
    --player: oklch(0.86 0.16 88);
    --bot: oklch(0.46 0.03 165);
    --food: oklch(0.6 0.22 20);
    --panel: oklch(0.18 0.03 165);
    --ink: oklch(0.95 0.06 88);
    --glow: drop-shadow(0 0 0.15rem currentColor);

    display: grid;
    container-type: inline-size;
    inline-size: 100%;

    /* Holds the board's space while the game loads */
    aspect-ratio: var(--columns) / var(--rows);
    padding: 0;
    border: none;
    overflow: hidden;
    font: inherit;
    color: var(--ink);
    background: var(--field);

    /*
     * Rounded by the board's radius in cells. Percentages measure each axis
     * on its own, so each gets its own share.
     *
     */
    border-radius: calc(100% * var(--radius) / var(--columns)) / calc(100% * var(--radius) / var(--rows));
    touch-action: manipulation;

    /* The instructions show whether the board is in play */
    outline: none;
  }

  /* The drawing and its instructions share one spot */
  button > * {
    grid-area: 1 / 1;
  }

  svg {
    inline-size: 100%;
    transition: filter 0.2s;
  }

  .stopped svg {
    filter: blur(0.375rem);
  }

  /* A board without focus waits for a click to play */
  button:not(:focus) {
    cursor: pointer;
  }

  .instructions {
    /* Above the drawing, whose blur paints it in a stacking context of its own */
    z-index: 1;

    place-self: center;
    padding: 1em 1.5em;

    /* Rounded like the board, by its radius in cells */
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

  @media (pointer: coarse) {
    .mouse {
      display: none;
    }
  }

  @media not (pointer: coarse) {
    .touch {
      display: none;
    }
  }

  /* How to turn is a reminder, quieter than what to do now */
  .hint {
    color: color-mix(in oklab, var(--ink) 70%, var(--panel));
  }

  .grass {
    fill: none;
    stroke: var(--grass);
    stroke-width: 0.06;
    stroke-linecap: round;
  }

  .player {
    color: var(--player);
  }

  .bot {
    color: var(--bot);
  }

  .player,
  .food {
    filter: var(--glow);
  }

  /* A hairline of overlap hides antialiased seams between a snake's cells */
  .snake > path {
    fill: currentColor;
    stroke: currentColor;
    stroke-width: 0.04;
  }

  /*
   * Tails are a touch paler than heads, marking where the head ends. They
   * pale toward white, as mixing toward the field muddies them.
   *
   */
  .snake > path:not(.head) {
    color: color-mix(in oklab, currentColor 93%, var(--white));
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
   *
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
