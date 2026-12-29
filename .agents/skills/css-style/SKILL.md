---
name: css-style
description: CSS coding standards to apply when writing or reviewing styles. Builds on `code-quality` and `web-style`.
---

Apply `code-quality` and `web-style` first. These rules add to them for CSS.

## Theming

Consider both light and dark mode when defining colors and styles.

## Values

Avoid hardcoding values. Reference defined constants or CSS variables instead.

When choosing values, prefer in this order:
1. Reuse or reference existing values
2. Use values that fit into the design system
3. Hardcode a new value only as a last resort

Don't add a custom property that only renames another, such as `--tint: var(--white)` read in one place and never overridden. Reference the original.

## Layout

Define layouts via flexbox or grid on the container. Use `gap` and `padding` for spacing. Avoid margins on layout items.

Leave out what the layout already implies. A grid item is already block-level, so it needs no `display: block`.

## Stacking

Before adding or removing a `z-index`, check what creates each stacking context. A `filter`, `opacity` or `transform` on one sibling paints it above later siblings that aren't positioned. Say which property makes the `z-index` necessary.

## Units

Use text-relative units (`em`, `ex`, `ch`, etc.) when the value should scale with the surrounding text.

Use root units (`rem`, `rch`, etc.) when the value should remain consistent regardless of surrounding content.
