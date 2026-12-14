---
name: seed-language
description: Create the first AI-generated version ("seed") of a new MathCAT speech language, with 100 unit tests marked for native-speaker review. Use when asked to add, seed or start a new speech language for MathCAT. Not for extending an existing language.
---

# Seed a new MathCAT speech language

A seed is a first, unverified version of a new language: correct native vocabulary and grammar
for basic school maths, and 100 tests a native speaker can review.

## Rules

- Only for a language with no `Rules/Languages/<code>/` yet. Do not re-run on an existing one.
- Ask the user first: language code, variety/terminology, how Latin letters are said, and the
  model name for the disclaimers.
- Do not run git commands. Do not run `audit-translations`.
- Work sequentially, no subagents unless the user asks.
- Translated values are marked unverified: `t:` in rule files, `!t` in `definitions.yaml`.

## Tests

Write 100 tests across broad topics (arithmetic, fractions, powers, roots, functions, sets,
calculus, letters, units, matrices, navigation, ...) in `tests/Languages/<code>/`, using
`tests/Languages/ar/` as the layout. Every test starts with `/// Purpose: <what is checked>.`
and has this single line (easy to delete after review) right above the expected result:

```rust
    // AI-generated (<model>) -- needs review by a native <Language> speaker.
    return test("<code>", "SimpleSpeak", expr, "<expected speech>");
```

## Rules files

Translate only what these tests need to pass cleanly, in the correct language. `definitions.yaml`
and `unicode.yaml` do not have to be complete, and missing files fall back to `en`.
`definitions.yaml` still needs every top-level key from `en` (a missing one is an error).
Keep keys byte-identical to `en`: look-alikes such as U+212A, U+2126, U+212B and U+00A0 must not
be normalised.

Add the `lang-<code>` feature to `Cargo.toml` and `lang-all`, and the test module to
`tests/languages.rs`.

## Finish

`cargo test --test languages Languages::<code>::` passes. Leave everything uncommitted and give
the user a short PR description with the decisions made and open questions for the reviewer.
