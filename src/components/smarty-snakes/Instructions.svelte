<script lang="ts">
  import { instructions, type Progress } from './instructions.ts'

  const { id, ...progress }: { id: string } & Progress = $props()
  const help = $derived(instructions(progress))
</script>

<span class="instructions" {id}>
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

<style>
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
</style>
