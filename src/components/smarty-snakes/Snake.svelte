<svelte:options namespace="svg" />

<script lang="ts">
  import { eyes } from './config.ts'
  import type { SnakeBody } from './messages.ts'
  import { drawSnake } from './snake-shape.ts'

  const { body }: { body: SnakeBody } = $props()
  const { head, tail, eyeTransform } = $derived(drawSnake(body))
</script>

<g class={['snake', body.isPlayer ? 'player' : 'bot']}>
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

<style>
  .player {
    color: var(--player);
    filter: var(--glow);
  }

  .bot {
    color: var(--bot);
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
   */
  .snake > path:not(.head) {
    color: color-mix(in oklab, currentColor 93%, var(--white));
  }

  /* Eyes sit on the snake rather than the page, so they keep their colors in dark mode */
  .eye {
    fill: var(--white);
  }

  .pupil {
    fill: var(--black);
  }
</style>
