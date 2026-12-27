# ADR-0017 — Image processing and raw file reading are built in-house

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code)

## Context

CLAUDE.md "Dependency Policy" needs to know which code the project owns by default. Image quality and
speed are why Cahun exists. The first camera to support is one model, the Fujifilm X-E3. The Rust raw
readers examined, `rawler` 0.8.0 and `rawloader` 0.37.2, are both LGPL-2.1, which
[ADR-0001](0001-the-project-is-licensed-mit-or-apache-2-0-and.md) does not allow without approval.

## Decision

- Image processing (`editor_core`) and raw file reading (`raw_import`) are built in-house.
- Everything else defaults to a third-party crate: writing JPEG and TIFF, presets, command line
  parsing and the interface toolkit. Each crate is still chosen, and recorded, when it is needed.
- `raw_import` starts with uncompressed RAF files. Support for losslessly compressed ones follows once
  loading the uncompressed files is verified.

## Alternatives considered

- **`rawler` or `rawloader`** — more cameras sooner, but needs an LGPL exception, and leaves a core
  part of image quality outside the project's control.
- **`libraw-rs`** — permissively licensed itself, but at version 0.0.4, and it wraps a C++ library
  with licence terms of its own.
- **Both RAF variants from the start** — the compressed one needs a decoder for a format we know of no
  public documentation for, which would delay everything after it.
- **Building everything** — our own JPEG writer or argument parser would not make better photographs.

## Consequences

- Until the second step, the camera must be set to record uncompressed raw files.
- Each further camera or raw variant is the project's own work. A library may be reconsidered at the
  "more cameras" stage of the product brief.
- Each in-house algorithm needs patent evidence first (`docs/architecture/patents.md` "Patent policy").
