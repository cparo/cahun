# ADR-0018 — Presets are TOML files read and written with toml and serde

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Preset file format](../architecture/presets.md#preset-file-format)

## Context

Presets are applied in the window and from the command line, including in scripts and automated tests.
They need a file format that people can read and that later versions of Cahun can keep reading.

## Decision

Presets are TOML files, read and written with the `toml` and `serde` crates. Only `preset_files` uses
them. Each preset names its format version in `format_version`. The crates are added when presets are
built.

## Alternatives considered

- **JSON (`serde_json`)** — more widely supported, but has no comments and is less pleasant to edit
  by hand.
- **RON** — suits Rust types well, but is little known outside Rust.
- **An in-house format or parser** — more work, with no gain for the user.

## Consequences

- Presets can be edited by hand and compared in version control, so a preset may hold mistakes that
  Cahun must report clearly.
- `preset_files` converts between its own file types and `editor_core`'s settings, so the core stays
  free of dependencies.
- `toml` 1.2.3 and `serde` 1.0.230 are both `MIT OR Apache-2.0` and support the MSRV of 1.90. They
  bring in about a dozen small packages.
