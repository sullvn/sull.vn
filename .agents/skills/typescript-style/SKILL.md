---
name: typescript-style
description: TypeScript and JavaScript coding standards, including browser APIs, to apply when writing or reviewing them. Builds on `code-quality`.
---

Apply `code-quality` first. These rules add to it for TypeScript and JavaScript.

## Async

Don't wrap `await` expressions in parentheses to use their result. Assign the awaited value to a variable first:

```ts
const files = await readdir(dir)
return files.map((file) => `${dir}/${file}`)
```

## Types

Use the plainest type that fits: a built-in over your own, and a direct one over one derived with `ReturnType` or `typeof`.

Check what the compiler settings already imply before adding to a type. Under `noUncheckedIndexedAccess`, an index into a `Record` is already possibly `undefined`, so wrapping it in `Partial` adds nothing.

## Events

- Leave keys pressed with Alt, Ctrl or Meta to the browser, as they're its shortcuts, such as Back.
- Call `preventDefault()` only on an event that's `cancelable`. A touch that scrolls the page can't be cancelled, and trying logs a warning.
- Read the latest entry from a callback that can batch several, such as an `IntersectionObserver`'s. An earlier entry can be stale.

## Workers

Copy what a worker sends out of WASM memory into plain data, and free the original, as the page can't receive WASM objects.
