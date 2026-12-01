<script lang="ts">
  import { onMount } from 'svelte'
  import { type BoardSize, boardSize } from './board-size.ts'
  import { maxViewportHeight, radius } from './config.ts'
  import { keyInput, tapInput } from './controls.ts'
  import { GameWorker } from './game-worker.svelte.ts'
  import { center } from './geometry.ts'
  import { grass } from './grass.ts'
  import Instructions from './Instructions.svelte'
  import Snake from './Snake.svelte'
  import { blurWhenHidden } from './visibility.ts'

  const id = $props.id()
  let board: HTMLButtonElement
  let size = $state.raw<BoardSize>()
  let game = $state.raw<GameWorker>()

  /**
   * Whether the board has focus, which is when the game plays
   */
  let focused = $state(false)

  /**
   * Whether the game is standing still, so the drawing blurs behind the
   * instructions
   */
  const stopped = $derived(!focused || !game?.moving)

  const frame = $derived(game?.frame)

  /**
   * Whether the instructions are on the board, which waits for the first frame
   */
  const showInstructions = $derived(frame !== undefined && stopped)

  const foodCenters = $derived(frame ? frame.food.map(center) : [])
  const grassPath = $derived(size && grass(size.width, size.height))

  onMount(() => {
    size = boardSize(board.clientWidth, innerHeight * maxViewportHeight)
    const started = new GameWorker(size)
    game = started

    return () => started.terminate()
  })

  function onfocus(): void {
    focused = true
    game?.play()
  }

  /**
   * Pauses until the player clicks the board again.
   *
   * Leaving the window keeps the board focused, so it would otherwise resume
   * by itself when the player comes back.
   */
  function onblur(): void {
    focused = false
    game?.pause()
    board.blur()
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key === 'Escape') {
      board.blur()
      return
    }

    const input = keyInput(event)
    if (!input) return

    // Arrows steer instead of scrolling while the board has focus
    event.preventDefault()
    game?.press(input)
  }

  /**
   * Keeps a press on the board from moving focus, which would pause the game
   * until the click lands.
   *
   * Safari moves focus off a button pressed with the mouse, and Chrome would
   * focus the board early, rewording the instructions under the pointer. The
   * click focuses the board instead.
   */
  function onmousedown(event: MouseEvent): void {
    event.preventDefault()
  }

  /**
   * Clicks focus the board, which plays the game, and set a parked snake off
   */
  function onclick(): void {
    board.focus()
    if (frame?.parked) {
      game?.press('Click')
    }
  }

  /**
   * Taps on the left or right half of the screen turn the snake to its own
   * left or right, while the game moves.
   *
   * A stopped game starts again only from a tap on the board, so stray taps
   * can't wake it. A touch that scrolls the page ends without a `pointerup`,
   * so swipes don't steer.
   */
  function steer(event: PointerEvent): void {
    if (event.pointerType !== 'touch' || stopped) return

    game?.press(tapInput(event.clientX, innerWidth))
  }

  /**
   * Keeps taps off the board from taking its focus, which would pause the
   * game.
   *
   * Cancelling a touch's end cancels the click it would make, so a tap on a
   * link steers rather than following it while the game moves.
   */
  function holdFocus(event: TouchEvent): void {
    if (!stopped && event.cancelable) {
      event.preventDefault()
    }
  }
</script>

<svelte:window onpointerup={steer} ontouchend={holdFocus} />

<button
  type="button"
  bind:this={board}
  {@attach blurWhenHidden}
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
  {#if size && game && frame}
    <svg viewBox="0 0 {size.width} {size.height}" aria-hidden="true">
      <path class="grass" d={grassPath} />

      {#each foodCenters as { x, y }}
        <circle class="food" cx={x} cy={y} r={radius} />
      {/each}

      {#each frame.bodies as body}
        <Snake {body} />
      {/each}
    </svg>

    {#if showInstructions}
      <span class="instructions" id="{id}-instructions">
        <Instructions played={game.played} {focused} />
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

  .grass {
    fill: none;
    stroke: var(--grass);
    stroke-width: 0.06;
    stroke-linecap: round;
  }

  .food {
    color: var(--food);
    fill: currentColor;
    filter: var(--glow);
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
