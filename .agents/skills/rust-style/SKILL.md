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
- End a count in `_n`, like `cols_n`.

## Structure

- Keep a closure inline only when it's a single expression with no closure inside it and no `?` or `return`. Otherwise give it a name.
- Keep `lib.rs`, and any `foo.rs` beside a `foo/` directory, to `mod` lines, re-exports and the top comment.
- Put the definitions a directory is named after in its `base.rs`, as `expression/base.rs` holds `Expression`.
- Give each operation on a type a file of its own. Give an internal helper its own file only when it has unit tests.
- Match an enum's shape to its variants. Keep it plain, with the logic in its `match`, when there are few variants with little code of their own. When each has a lot of its own code and the list will grow, wrap a struct per variant and keep that code in the struct's module, as `Op::Add` wraps `AddOp`.
- Give a function the shape of the std function that does the same job, as a `fold` takes `Iterator::fold`'s arguments.
- Write a trait method's signature with the trait's associated types, as `add` returns `Self::Output`, rather than spelling the type out a second time.
- Let a caller opt in to a flag on the argument it belongs to, through an extension trait like `1.keep()`, rather than through a twin method or a bare `bool`.
- Declare a variable `mut` only when its data changes in place.
- Use the narrowest visibility that compiles. Import an item privately rather than re-exporting it when one directory is its only user.
- In an `# Errors` section, put the variant first and the condition after it, as in ``[`TensorError::Shape`] if the new shape holds a different number of elements.`` List the variants when there are two or more.

## Symbols

- Prefer a named method to a chain of symbols such as `&`, `*` and `-`. A reader has to decode a chain one symbol at a time, where a name says what the line does. A single symbol, such as `&x` or `-x`, is fine.
  - `x.as_slice()` over `&*x`
  - `x.iter_mut()` over `&mut *x`
  - `.copied().map(f)` over `.map(|x| f(*x))`

## Errors

- Return a `Result` rather than panic in runtime code. When an operator can fail but can't return an error, as with `+=`, write a method that can. Name it after the operator's method with a `try_` prefix, as `try_add_assign` is for `+=`.
- Use `unwrap` and the like freely in tests, where they keep the test short and clear.
- Keep a crate's error types in its `error.rs`. Describe each variant without naming the code that returns it.

## Data

- Use `Box<[T]>` for an owned buffer that never grows. Pass an iterator along instead of collecting it when the consumer only picks or counts.
- For a small fixed set of values, use an enum with a `match` table instead of integer arithmetic, so the compiler checks every case.
- List every variant in a `match` rather than ending with `_`, so adding a variant flags each place that must decide what to do with it.
- Read a structure's own data through iterators and slice patterns, which can't fail.

## Lints

- Write a lint exception as `#[expect(…, reason = "…")]`.
- Mark unused code one item at a time. A module-wide `expect(dead_code)` stays satisfied while any item is unused, so it hides new dead code.
