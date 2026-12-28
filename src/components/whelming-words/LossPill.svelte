<script lang="ts">
  import { sparkline } from './sparkline.ts'

  const { losses }: { losses: number[] } = $props()
  const line = $derived(sparkline(losses))
  const latest = $derived(losses.at(-1)?.toFixed(2))
</script>

<div>
  <span>Loss</span>
  <svg viewBox="0 0 1 1" preserveAspectRatio="none" aria-hidden="true">
    <polyline points={line} />
  </svg>
  <span class="latest">{latest}</span>
</div>

<style>
  div {
    display: flex;
    align-items: center;
    gap: var(--controlPadding);
    padding: var(--controlPadding);
    color: var(--white);
    background: var(--black);
    border-style: solid;
    border-radius: var(--corner);
  }

  /* Stretches the line to fill the space between the words */
  svg {
    flex: 1;
    min-inline-size: 0;
    block-size: 1em;

    /* Half of the line's thickness falls outside the box at its peaks */
    overflow: visible;
  }

  polyline {
    fill: none;
    stroke: var(--green);

    /* Keeps the line as thick everywhere, however the box stretches */
    vector-effect: non-scaling-stroke;
  }

  /* Keeps the graph from moving as digits change */
  .latest {
    font-variant-numeric: tabular-nums;
  }
</style>
