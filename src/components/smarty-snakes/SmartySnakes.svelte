<script lang="ts">
  import { onMount } from 'svelte'
  import { type BoardSize, boardSize } from './board-size.ts'
  import { radius } from './config.ts'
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
    size = boardSize(board.clientWidth, board.clientHeight)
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
   * Whether a tap on `target` landed on the board or the empty space around
   * it.
   *
   * Taps on anything else, such as links and prose, keep their usual
   * behavior.
   */
  function isAroundBoard(target: EventTarget | null): boolean {
    return target instanceof Node && (board.contains(target) || target.contains(board))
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
    if (event.pointerType !== 'touch' || stopped || !isAroundBoard(event.target)) return

    game?.press(tapInput(event.clientX, innerWidth))
  }

  /**
   * Keeps steering taps from taking the board's focus, which would pause the
   * game.
   *
   * Cancelling a touch's end cancels the click it would make, which the empty
   * space around the board has no use for.
   */
  function holdFocus(event: TouchEvent): void {
    if (!stopped && event.cancelable && isAroundBoard(event.target)) {
      event.preventDefault()
    }
  }
</script>

<svelte:window onpointerup={steer} ontouchend={holdFocus} />

<button
  type="button"
  bind:this={board}
  {@attach blurWhenHidden}
  disabled={!game}
  class={{ stopped }}
  aria-label="Smarty Snakes"
  aria-describedby={showInstructions ? `${id}-instructions` : undefined}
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

    /* Corners of the board and its instructions, tweaked by hand */
    --corner: 0.5rem;

    display: grid;
    inline-size: 100%;

    /*
     * Sized before the game loads, so the page never moves. The game then
     * fits whole cells into it. The height is a share of the screen's,
     * tweaked by hand.
     */
    block-size: 70svh;
    padding: 0;
    border: none;
    overflow: hidden;
    font: inherit;
    color: var(--ink);
    background: var(--field);
    border-radius: var(--corner);
    touch-action: manipulation;

    /* The instructions show whether the board is in play */
    outline: none;
  }

  /* The drawing and its instructions share one spot */
  button > * {
    grid-area: 1 / 1;
  }

  /* Fills the board, centering the cells in any space left over */
  svg {
    inline-size: 100%;
    block-size: 100%;
    transition: filter 0.2s;
  }

  .stopped svg {
    filter: blur(0.375rem);
  }

  /* A board without focus waits for a click to play, once the game loads */
  button:enabled:not(:focus) {
    cursor: pointer;
  }

  .instructions {
    /* Above the drawing, whose blur paints it in a stacking context of its own */
    z-index: 1;

    place-self: center;
    padding: 1em 1.5em;
    border-radius: var(--corner);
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
