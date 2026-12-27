# ADR-0015 — Cahun is one program over a core crate and three file crates

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Crate map](../architecture/crates.md#crate-map)

## Context

The [initial use case](../product/README.md#initial-use-case) needs raw import, image processing,
export, presets, a window, and a command line that works without a display. The interface toolkit is
not chosen yet, and nothing so far needs code specific to macOS.

## Decision

- `editor_core` holds the edit settings and the processing that applies them. It reads no files and
  draws nothing.
- `raw_import`, `image_export` and `preset_files` hold one kind of file each.
- `cahun` is the only program. It serves both editing in a window and applying a preset from the
  command line.
- A UI crate waits until the interface toolkit is chosen, and a macOS platform crate until something
  needs one. No crate is allowed `unsafe` code.

The path from raw file and preset to exported image is built first, ahead of the interface.

## Alternatives considered

- **A separate command line program** — a second program to build, ship and keep in step, for the same
  processing.
- **One crate for everything until it grows** — quicker to start, but nothing would stop file or
  interface code from leaking into the processing.
- **One crate for all file handling** — raw import, export and presets share no logic, and raw import
  is likely to change the most.
- **Creating the UI and platform crates now** — they would be guesses about a toolkit and system calls
  not yet chosen.

## Consequences

- Image quality can be judged and tested automatically before there is an interface.
- The window and the command line apply a preset with the same code, so they must give the same result.
- There is nothing to click on until the interface toolkit is chosen, which needs its own ADR.
- An `unsafe` allowance for any crate needs a person's approval and its own ADR.
