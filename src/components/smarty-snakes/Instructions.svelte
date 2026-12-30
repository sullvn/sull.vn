<script lang="ts">
  import { instructions, type Progress } from './instructions.ts'

  const progress: Progress = $props()
  const help = $derived(instructions(progress))
</script>

{#each ['mouse', 'touch'] as const as device}
  {const { action, hint } = $derived(help[device])}
  <span class={device}>
    <span>{action}</span>
    {#if hint}
      <span class="hint">{hint}</span>
    {/if}
  </span>
{/each}

<style>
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

  .hint {
    color: color-mix(in oklab, var(--ink) var(--secondaryTextOpacity), var(--panel));
  }
</style>
