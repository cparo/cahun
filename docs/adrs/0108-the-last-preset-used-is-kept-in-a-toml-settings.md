# ADR-0108 — The last preset used is kept in a TOML settings file

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #88
- **Architecture:** [Settings file](../architecture/window.md#settings-file)

## Context

The last preset used must be kept after quitting
([ADR-0094](0094-an-opening-panel-offers-the-last-used-preset-and-a.md)). That record left open the format of the settings file
and which crate reads it.

## Decision

- The settings are a TOML file, `~/Library/Application Support/Cahun/settings.toml` on macOS.
- `edit_files` reads and writes it.
- If it is missing, the preset selector starts at "None". If it is damaged, so does the selector, with a warning, and the next
  save replaces the file.

## Alternatives considered

- **A small reader in `cahun`**: keeps `edit_files` to presets and projects, but needs a second use of the TOML crates, or a
  format written by hand.

## Consequences

- No new crate is needed: `edit_files` already uses `toml` and `serde`.
- `edit_files` now holds something that is not an edit, so its description widens.
- The place on Linux and Windows is settled when Cahun is released there.
