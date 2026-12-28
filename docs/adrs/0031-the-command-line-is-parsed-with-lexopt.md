# ADR-0031 — The command line is parsed with lexopt

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** #7
- **Architecture:** [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code)

## Context

Issue #7 gives Cahun its first command, `cahun metadata FILE`. Command line parsing uses a third-party
crate by default ([ADR-0017](0017-image-processing-and-raw-file-reading-are-built-in.md)), and that crate
had not been chosen. The product brief plans few commands: this one, and applying a preset to one file.

## Decision

`cahun` parses its command line with `lexopt` 0.3.2 (MIT, no dependencies of its own). The help text and
the matching of commands are written by hand.

## Alternatives considered

- **`clap` 4.6.10** — writes the help, usage errors and typo suggestions itself, but brings in about 10
  crates, or about 16 with its derive macros, for a handful of commands.
- **`std` only** — enough for one command and one file name, but likely to be replaced once applying
  presets needs options.

## Consequences

- The help text can fall out of step with the parser, so a change to one must check the other.
- If the command line grows many options, `clap` may become worth its size.
