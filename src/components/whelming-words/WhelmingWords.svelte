<script lang="ts">
  import { onDestroy } from 'svelte'
  import Button from '#src/components/Button.svelte'
  import { whenHidden } from '#src/utils/visibility.ts'
  import { lineCount } from './config.ts'
  import LossPill from './LossPill.svelte'
  import { ModelWorker } from './model-worker.svelte.ts'

  let trainingText = $state('')
  let worker = $state.raw<ModelWorker>()
  const isTraining = $derived(worker?.isTraining ?? false)

  onDestroy(() => worker?.terminate())

  function pause(): void {
    worker?.pause()
  }

  /**
   * Pauses, continues, or starts over when the words have changed
   */
  function onclick(): void {
    if (worker?.isTraining) {
      worker.pause()
      return
    }
    if (trainingText.trim() === '') return

    if (worker?.trainingText === trainingText) {
      worker.play()
    } else {
      worker?.terminate()
      worker = new ModelWorker(trainingText)
    }
  }
</script>

<svelte:window onblur={pause} />

<div class="panel" {@attach whenHidden(pause)}>
  <textarea
    bind:value={trainingText}
    rows={lineCount}
    aria-label="Words to learn from"
    placeholder="One word per line"
    autocapitalize="off"
    autocomplete="off"
    autocorrect="off"
    spellcheck="false"
  ></textarea>

  <div class="generated-words">{worker?.generatedWords.join('\n')}</div>

  <div class="action">
    <Button isPressed={isTraining} {onclick}>
      <span class="action-label">
        <span class={{ hidden: isTraining }}>Imaginate</span>
        <span class={{ hidden: !isTraining }}>Thinking</span>
      </span>
      {#snippet icon()}
        {#if isTraining}
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3v10M11 3v10" /></svg>
        {:else}
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5.5 2.5 11 8l-5.5 5.5" /></svg>
        {/if}
      {/snippet}
    </Button>
  </div>

  {#if worker?.losses.length}
    <div class="loss">
      <LossPill losses={worker.losses} />
    </div>
  {/if}
</div>

<style>
  /* Swaps the page's colors, so the panel stands out in light and dark mode */
  .panel {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    font-size: var(--proseFontSize);
    line-height: var(--proseLineHeight);
    color: var(--bg);
    background: var(--fg);
    border-radius: var(--corner);
  }

  /* Everything shares one row, with the button and loss on top of the words */
  .panel > * {
    grid-row: 1;
  }

  textarea,
  .generated-words {
    padding: var(--panelPadding);
  }

  textarea {
    grid-column: 1;
    color: inherit;
    background: none;
    border: none;
    resize: none;
  }

  textarea::placeholder {
    color: color-mix(in oklab, var(--bg) var(--secondaryTextOpacity), var(--fg));
  }

  .generated-words {
    grid-column: 2;
    overflow: hidden;
    white-space: pre;
    text-overflow: ellipsis;
    border-inline-start-style: dashed;
  }

  .action {
    grid-column: 1 / -1;
    place-self: center;
  }

  /* Both labels share one cell so the wider one sets the button's width */
  .action-label {
    display: grid;
    justify-items: start;
  }

  .action-label > * {
    grid-area: 1 / 1;
  }

  .hidden {
    visibility: hidden;
  }

  svg {
    inline-size: 1em;
    block-size: 1em;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.8;
  }

  .loss {
    grid-column: 2;
    align-self: end;
    padding: var(--controlPadding);
  }
</style>
