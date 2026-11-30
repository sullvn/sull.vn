---
name: svelte-style
description: Svelte 5 component standards to apply when writing or reviewing Svelte components. Builds on `code-quality`, `typescript-style` and `css-style`.
---

Apply `code-quality`, `typescript-style` and `css-style` first. These rules add to them for Svelte components.

## State

- Use `$state.raw` for a value that's only ever replaced whole, such as a message from a worker. Deep `$state` proxies every nested object, and a proxy can't be sent with `postMessage`.
- Use `$derived` for anything computed from state, rather than calling a function inline in the template. It names the value and runs it only when its inputs change, which matters when the function is costly or random.

## Elements

- Reach an element one way. If it's bound with `bind:this`, use that reference in handlers too, rather than also reading `event.currentTarget`.

## Templates

- Set classes with the `class` attribute's object or array form, such as `class={{ stopped }}`, rather than the `class:` directive.
- Give an `#each` block a key only when its items have an identity that outlives a render. Keying by index, or by a constant item, does nothing.
