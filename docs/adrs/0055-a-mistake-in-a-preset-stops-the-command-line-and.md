# ADR-0055 — A mistake in a preset stops the command line, and the window offers to skip the faulty edit

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #42
- **Architecture:** [Preset file format](../architecture/presets.md#preset-file-format)

## Context

Presets can be edited by hand, so they will hold mistakes ([ADR-0018](0018-presets-are-toml-files-read-and-written-with-toml.md)). A script cannot answer a question, and a person at the
window can. A valid preset can also hold something that does not suit the photo it is applied to.

## Decision

- **Mistake in the preset** (an unknown, unsupported or out-of-range item): the command line lists every mistake, creates no
  image and fails. The window lists them and asks whether to skip the faulty edits, ignore the preset, or cancel opening
  the photo.
- Skipping a faulty sensor stage setting uses its default. A file that is not valid TOML, or has a newer `format_version`,
  cannot be skipped in part.
- **Valid preset that does not suit the photo**, such as X-Trans noise reduction for another sensor: that part falls back or is
  left out, with a warning, and the image is still made.

## Alternatives considered

- **Skipping what is not understood, or moving values into range, without asking**: gives a look nobody asked for.
- **Refusing the whole preset in the window too**: one bad setting would cost the user the rest of the preset.
- **Skipping on the command line with a warning**: a script would go on with wrong images.
- **Stopping at the first mistake**: a file with several would need several tries.

## Consequences

- `preset_files` must report every mistake it can find, with its line and the edit it belongs to.
- The window and the command line agree on every valid preset. They differ only after the user chooses to skip something.
