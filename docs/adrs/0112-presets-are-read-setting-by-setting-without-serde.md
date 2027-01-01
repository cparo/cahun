# ADR-0112 — Presets are read setting by setting, without serde, to find every mistake

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #100
- **Architecture:** [Mistakes in presets](../architecture/presets.md#mistakes-in-presets)

## Context

[ADR-0055](0055-a-mistake-in-a-preset-stops-the-command-line-and.md) asks for every mistake in a preset at once, each with its
line. [ADR-0018](0018-presets-are-toml-files-read-and-written-with-toml.md) chose the `toml` and `serde` crates. Reading a file
into a type with `serde` stops at the first mistake, and its messages do not know a setting's range.

## Decision

- Reading uses the `toml` crate's own table of values, in which each value knows its place in the file. `edit_files` asks that
  table for each setting by name, and notes a mistake instead of stopping.
- The names asked for are also the names allowed, so an unknown name is found without a second list. Ranges, defaults and versions
  come from `editor_core`.
- When the file is not valid TOML, only that is reported: the first error on each line. What the parser makes of the rest is a guess,
  and checking it would report mistakes that are not there.
- An edit of an unknown version is reported without checking its settings, since that version may have others.
- `toml` is added without its `serde` feature and `serde` is not added, until code needs them.

## Alternatives considered

- **Types derived with `serde`**: less code for each edit, but stops at the first mistake.
- **`serde`, with each setting wrapped so that it cannot fail**: finds every mistake, but every setting needs wrapping, a special
  reader and a second check.
- **Showing every error the TOML parser gives**: one missing quote can give several on the same line.

## Consequences

- Each new edit needs a short function that asks for its settings.
- Someone whose preset has both broken TOML and a value out of range sees the second only after fixing the first.
- Writing presets may still use `serde`, which stays approved.
