# ADR-0079 — One crate reads and writes both presets and projects

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Crate map](../architecture/crates.md#crate-map)

## Context

Presets and projects write the same edits as TOML. I/O crates may not depend on each other ([ADR-0016](0016-file-crates-stay-independent-and-third-party-types.md)), and
`editor_core` may not depend on `toml` or `serde` ([ADR-0018](0018-presets-are-toml-files-read-and-written-with-toml.md)).

## Decision

`preset_files` is renamed `edit_files`, and reads and writes both. It was still empty.

## Alternatives considered

- **Two crates, each with its own copy of the TOML code**: the two layouts would drift apart.
- **The shared code in a core crate**: brings file formats and third-party crates into the core.
- **Letting the two crates depend on each other**: breaks a rule that keeps every other file crate separate.

## Consequences

- The crate holds two kinds of file, unlike `raw_import` and `image_export`.
- Earlier records that name `preset_files` mean this crate.
