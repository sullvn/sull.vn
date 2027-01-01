<script lang="ts">
  import type { Snippet } from 'svelte'
  import type { HTMLButtonAttributes } from 'svelte/elements'

  interface Props extends HTMLButtonAttributes {
    children: Snippet

    /**
     * Decorative glyph shown inside the circular badge on the trailing end
     */
    icon?: Snippet

    /**
     * Keeps the face pressed down, for controls that stay active while on
     */
    isPressed?: boolean

    /**
     * Shows the focus ring statically, for design-system previews
     */
    isFocused?: boolean

    /**
     * Base CSS color for the face, from which ink, edge, hover and focus ring
     * are derived
     */
    color?: string
  }

  const {
    children,
    icon,
    isPressed = false,
    isFocused = false,
    color,
    type = 'button',
    class: className,
    ...attrs
  }: Props = $props()
</script>

<button
  {type}
  class={[{ pressed: isPressed, focused: isFocused }, className]}
  style:--button-color={color}
  {...attrs}
>
  <span class="face">
    {@render children()}
    {#if icon}
      <span class="icon" aria-hidden="true">
        {@render icon()}
      </span>
    {/if}
  </span>
</button>

<style>
  /*
   * The button stays put so the hit target never shifts under the pointer.
   * Its face lifts up to reveal the darker edge underneath.
   */
  button {
    --color: var(--button-color, var(--purple));

    /* Near-black with a hint of the button's hue, tuned by hand */
    --ink: oklch(from var(--color) calc(l * 0.3) calc(c * 0.22) h);

    /*
     * Opposite hue for the focus ring so it stands apart from the button.
     * Light mode fixes lightness to clear 3:1 against the page; dark mode sits
     * halfway between the button and white.
     */
    --ring: light-dark(
      oklch(from var(--color) 0.58 min(c, 0.14) calc(h + 180)),
      oklch(from var(--color) calc((l + 1) / 2) min(c, 0.14) calc(h + 180))
    );

    --depth: 3px;
    --lift: var(--depth);

    position: relative;
    flex: none;
    padding: 0;
    border: 0;
    font: inherit;
    color: var(--ink);
    background: color-mix(in oklab, var(--color), black 38%);
    border-radius: 999px;
    cursor: pointer;
    touch-action: manipulation;
    -webkit-tap-highlight-color: transparent;

    /* Replaced by `::after` so the ring hugs the lifted face and edge together */
    outline: none;
  }

  /* Hugs the lifted face and edge together, shrinking with them on press */
  button::after {
    content: '';
    position: absolute;
    inset: calc(-3px - var(--lift)) -3px -3px;
    border: 3px solid var(--ring);
    border-radius: inherit;
    opacity: 0;
    pointer-events: none;

    @media (prefers-reduced-motion: no-preference) {
      transition: inset 0.1s ease-out;
    }
  }

  button:disabled {
    --color: oklch(from var(--button-color, var(--purple)) l calc(c * 0.5) h);
    cursor: default;
  }

  button.pressed {
    --lift: calc(var(--depth) * 0.2);
  }

  button:focus-visible::after,
  button.focused::after {
    opacity: 1;
  }

  .face {
    --surface: var(--color);

    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.9rem;

    /* Fits the 2rem icon badge with 0.35rem concentric breathing room */
    min-block-size: 2.7rem;
    padding: 0.35rem 1.4rem;

    font-size: 0.8rem;
    font-weight: 900;
    letter-spacing: 0.06em;
    line-height: 1;
    text-transform: uppercase;
    white-space: nowrap;

    background: var(--surface);
    border-radius: inherit;
    translate: 0 calc(var(--lift) * -1);
    transition: background 0.1s;

    @media (prefers-reduced-motion: no-preference) {
      transition: translate 0.1s ease-out, background 0.1s;
    }
  }

  .face:has(.icon) {
    padding-inline-end: 0.35rem;
  }

  .icon {
    display: grid;
    place-items: center;
    inline-size: var(--spaceM);
    block-size: var(--spaceM);
    font-size: 1.05rem;
    letter-spacing: 0;
    color: var(--surface);
    background: var(--ink);
    border-radius: 50%;
    transition: color 0.1s;
  }

  @media (hover: hover) {
    button:enabled:not(.pressed):hover {
      --lift: calc(var(--depth) * 1.5);
    }

    button:enabled:hover .face {
      --surface: color-mix(in oklab, var(--color), white 8%);
    }
  }

  button:enabled:not(.pressed):active {
    --lift: calc(var(--depth) * 0.2);
  }

  button.pressed:enabled:active {
    --lift: 0px;
  }

  /* Keep the button boundary and focus ring visible when system colors replace fills */
  @media (forced-colors: active) {
    .face {
      border: 1px solid ButtonBorder;
    }

    button::after {
      border-color: Highlight;
    }
  }
</style>
