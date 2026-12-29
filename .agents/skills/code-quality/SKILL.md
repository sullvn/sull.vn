---
name: code-quality
description: Code quality standards to apply when writing or reviewing code.
---

## Priorities

Put simplicity, understandability, readability and documentation far ahead of performance and development speed. When they pull apart, choose the simpler, clearer code. Remove a branch that exists only for speed.

Protect code that already reads well. When a change makes existing lines harder to read, question the design behind the change before tidying the lines.

## Naming

Name things for what they mean to the reader. Use the word someone in the field already knows, and name a thing for what it is in the problem, not for how it's stored, what type it has, or the story around it.

- Prefer the standard term, such as `Sample` over `Lesson`. Add a qualifier only when the plain term collides with one already in scope.
- Prefer a word the code already uses over a new one, even when the new one is more precise. Each new term is one more for the reader to learn.
- Avoid storage words such as slot, entry, item and holder.
- Name a field for its role, not its type: `target: Turn`, not `turn: Turn`.
- Keep second person out of identifiers, and don't reuse a name from the standard library.
- Give one concept one name, and one name one concept. Keep it the same across boundaries such as a worker, a binding or an API, and in identifiers, comments and tests alike.
- Name a part of the program for what it is, not where it runs. Code moves between a page, a worker and a server, but it stays the same game.
- Name a value for what it holds. Destructure an array element into a named variable rather than reading it by index, as `const [head, ...tail] = cells` reads better than `cells[0]`. An index relative to another, such as `index + 1`, usually wants a named neighbor instead.
- Give two things in one scope names that differ in plain English. `repeated` and `expanded` read as the same thing, where `repeated` and `tiled` don't. When two things are alike, name each for its role, as in `trainingText` and `generatedWords`.
- Name a boolean as a yes-or-no question, starting with `is` where it fits, such as `isTraining`.

## Reading Order

Let the reader go from top to bottom. Deal with the exceptional cases first and return early, then let the main path read as a short list of steps.

Give a name to anything that needs a second look: a step with branches, a formula, or a non-trivial inline function. Put it at module scope or in a method, rather than nesting it in another function.

Name intermediate values rather than nesting calls, so each step reads on its own.

Let the shape of the code show its control flow. Write a branch or loop that does work as an indented block, even when it would fit on one line. Lines saved by packing branches together cost the reader more. An early return can stay on one line, as that shape is familiar at a glance.

## Data

Shape data for the questions asked of it.

- Keep each fact in one place, in the form it's most often read.
- Hand a function data that's already in the form it needs. If a function is mostly unpacking its input, change the input.
- Don't build a collection only to throw it away.
- Choose types that can hold only what's valid.
- Look for a design with fewer types, fields and optional values. Each one is another case for the reader to keep in mind and the code to handle.
- Keep two types apart when they mean different things, even if they look alike. Merge two types that mean the same thing, even if a tool makes that a little awkward. A mirrored type has to be kept in step with its original for as long as both exist.
- Convert data to its structured form where it enters the program, so the code past that boundary never sees the wire format, such as flat number arrays or numeric codes.
- Let an empty result, such as `None` or `undefined`, mean one thing. If it can mean two, such as "not found" and "not allowed", split them.

## Reasons

Everything earns its place. For every constant, mechanic, dependency, allocation and exception to a rule, be able to state why it's there.

Where the reason is "it works better", measure it. If no reason can be found, remove the thing.

Prefer what the ecosystem already provides to a hand-written version, after checking what it costs.

Use an existing general function over a new helper for one special case. Leave short logic duplicated until it appears a third time.

Take a library's default, or the choice the repo already makes, over a specialized one. A specialized choice has to buy something the program needs today.

Treat a lint exception as a prompt to find another formulation. Add one only when a tool leaves no alternative.

Don't guard against a state that can't happen. Before keeping a defensive check, such as `Math.max`, `??` or a wrapper type, work out whether any input can reach it. If none can, remove it.

Assertions are guards too. Check an invariant in a test, where a failure points at its cause, rather than in the code that relies on it.

Size a solution to the problem the program has today. Start from the smallest change that solves it, which can be a sentence in the docs.

## Comments

Write comments that explain unusual logic or provide high-level summaries. Avoid low-value comments that merely restate what the code does, the types, or a library's own documentation.

Prefer comments that explain why over ones that explain what: the reason for a choice, the constraint it works around, or what would break otherwise. The code already shows what it does.

Before keeping a comment, ask whether a reader would miss it if it were gone. A comment that names an intent the code already makes plain, like a muted color being quieter, would not be missed.

Keep the why evergreen. A comment must make sense to someone reading the code long after it was written, so never describe the change that introduced it or the discussion behind it. That belongs in the commit message or pull request.

Explain a thing once, where it's defined, and refer to it by name everywhere else. A copied value or detail goes stale when the original changes.

Don't repeat names or lists that live in the code, such as parameters or a crate's modules. Use plain words, and let each part document itself.

A declaration's comment says what the thing is for and what it promises. Notes on how it works go inside the body.

Name and describe a thing for what it is, not for what one caller does with it. `operands` gives "the operation's inputs", not "the tensors that get a gradient".

On a type or trait, say how it fits the larger design, as the code only shows its parts. `Op` is "stored for use during backpropagation", where listing its methods would repeat the code.

Put the reason for a choice where a reader will ask about it:

- On a type, why its data has that shape.
- On a tuning constant, why it exists and what evidence chose its value. If it was tuned by eye, say so, such as "tweaked by hand".
- On the line it explains, rather than above a block it only partly describes.

Give the reason the code at hand actually has. A guard on one side of a boundary needs its own reason, not the reason a check on the other side has.

When behavior changes, update everything that describes it: comments, docs, test names and test messages.

Write sentences a reader takes in on the first pass. If one needs a second read, split it, or cut it when the code already says it. Don't explain what a conventional name already promises, such as `main`.

Check a comment's formulas, numbers and claims as carefully as code, since no test will catch a mistake in them.

Explain an algorithm with one worked example, and carry it through every step. Label its rows with the code's variable names, pick values that make each step do something, and line up the parts that correspond. Use different values throughout, so none looks like a copy of another. If the output is random, show the chances behind it.

Build a longer comment from short paragraphs: what the step does, an example, the problem it avoids, then why it works. Put a formula on its own line rather than describing it in prose.

### Punctuation

A comment is either a label or prose. A single sentence is a label, so it ends without a period. Two or more sentences are prose, so every sentence ends with one, the summary line included. These rules hold in every language and comment style.

### Spacing

Empty lines in a comment are visual spacing for readability. They follow what the reader sees, not the comment's syntax.

A comment that takes more than one line, even a single wrapped sentence, is set apart from the code by a visually empty line above and below it. Its paragraphs and list items are set apart from each other the same way.

A delimiter line with no text on it, such as `/**` or `*/`, already looks empty, so it supplies that space. Comment styles without delimiters, such as `///` and `//`, need an empty comment line to make it:

```ts
/**
 * Root font size.
 *
 * Set in `rem` to respect user font preferences.
 */
```

```rust
///
/// Counts down each dead snake's wait, respawning
/// those whose wait is over
///
```

A comment that fits on one line needs no empty comment lines around its text. When it follows code in the same block, leave an empty line above it:

```rust
let mut names = read_names(path)?;

// Binary search needs them in order
names.sort();
```

Put an empty line between the items of a bulleted or numbered list in a comment:

```rust
///
/// Each kind of data has its own shape:
///
/// - Orders are a map, because they're looked up by id.
///
/// - Events are a list, because they're read in order.
///
```

Never write a block comment on a single line, like `/* Example */` or `/** Example */`. Use a line comment (`//`) instead, or spread a doc comment over several lines:

```ts
/**
 * Example
 */
```

CSS is the exception, including `<style>` blocks in components, as block comments are its only kind of comment.

## Organization

Sort module-scope declarations with exports first, then non-exports. Within each group, sort topologically from the top down: a declaration appears after the declarations that use it, so a file reads from its entry points down to the details.

A file that fronts a directory is a table of contents. It holds only module declarations and re-exports.

Group code by concern. The parts of a file, function or component should belong together because they work together, not because they were written at the same time. Signs that concerns are mixed:

- A file reads as a bag of helpers, constants and types that share no caller.

- One function or lifecycle hook sets up and tears down two unrelated things.

- A block of markup or code is a thing with a name of its own, such as one snake on a board.

Split along the concerns, so each piece can be read, tested and changed on its own.

Keep a package's tuning values together in a config module, apart from the logic that uses them, so they can be found and compared in one place.

Start a program from an entry function, such as `main`, rather than loose top-level statements, so it has one clear starting point.

## Length

Avoid long functions, files and component scripts. When they grow unwieldy, break them into smaller, focused units along their concerns.

## Purity and Testability

Prefer pure functions over those with side effects. For functions that need side-effectful dependencies, pass them as arguments or via a context parameter (e.g., `env`). Tests can then pass in simple stubs, with no need for mocks.

Test a unit through what its callers use. Don't assert on private fields, or that a constructor stored what it was given. A test like that breaks when the inside changes and the behavior doesn't.

Test the code at hand, not its dependencies. Whether a library's random numbers are well spread is that library's test to write.

## Test Location

Keep unit tests close to the code they test.

## Language Standards

Each language has its own skill, which builds on this one:

- `css-style` for CSS
- `rust-style` for Rust
- `svelte-style` for Svelte components
- `typescript-style` for TypeScript and JavaScript, including browser APIs
- `web-style` for the web platform, such as HTML, accessibility and browser support
