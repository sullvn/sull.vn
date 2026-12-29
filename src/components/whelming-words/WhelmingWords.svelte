<script lang="ts">
  import { onDestroy } from 'svelte'
  import { whenHidden } from '#src/utils/visibility.ts'
  import { lineCount } from './config.ts'
  import LossPill from './LossPill.svelte'
  import { TrainerWorker } from './trainer-worker.svelte.ts'

  let trainingText = $state('')
  let trainer = $state.raw<TrainerWorker>()

  onDestroy(() => trainer?.terminate())

  function pause(): void {
    trainer?.pause()
  }

  /**
   * Pauses, continues, or starts over when the words have changed
   */
  function onclick(): void {
    if (trainer?.isTraining) {
      trainer.pause()
      return
    }
    if (trainingText.trim() === '') return

    if (trainer?.trainingText === trainingText) {
      trainer.play()
    } else {
      trainer?.terminate()
      trainer = new TrainerWorker(trainingText)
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

  <div class="generated-words">{trainer?.generatedWords.join('\n')}</div>

  <button type="button" {onclick}>{trainer?.isTraining ? 'Pause' : 'Imaginate →'}</button>

  {#if trainer?.losses.length}
    <div class="loss">
      <LossPill losses={trainer.losses} />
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
    color: color-mix(in oklab, var(--bg) 70%, var(--fg));
  }

  .generated-words {
    grid-column: 2;
    overflow: hidden;
    white-space: pre;
    text-overflow: ellipsis;
    border-inline-start-style: dashed;
  }

  button {
    grid-column: 1 / -1;
    place-self: center;
    padding: var(--controlPadding);
    color: var(--black);
    background: var(--purple);
    border: none;
    border-radius: var(--corner);
    cursor: pointer;
  }

  .loss {
    grid-column: 2;
    align-self: end;
    padding: var(--controlPadding);
  }
</style>
