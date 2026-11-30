---
name: rust-style
description: Rust coding standards to apply when writing or reviewing Rust. Builds on `code-quality`.
---

Apply `code-quality` first. These rules add to it for Rust.

## Tests

- Put unit tests in one `#[cfg(test)] mod tests` at the end of the file they test.
- Inside it, put the tests first and the helpers and fixtures they use below them.

## Naming

- Name a boolean function `is_` plus an adjective, like `is_empty`, or as a bare verb phrase, like `contains`.

## Structure

- Keep a closure inline only when it's a single expression with no closure inside it and no `?` or `return`. Otherwise give it a name.
- Keep `lib.rs`, and any `foo.rs` beside a `foo/` directory, to `mod` lines, re-exports and the top comment.

## Data

- Use `Box<[T]>` for an owned buffer that never grows. Pass an iterator along instead of collecting it when the consumer only picks or counts.
- For a small fixed set of values, use an enum with a `match` table instead of integer arithmetic, so the compiler checks every case.
- List every variant in a `match` rather than ending with `_`, so adding a variant flags each place that must decide what to do with it.

## Lints

- Write a lint exception as `#[expect(…, reason = "…")]`.
