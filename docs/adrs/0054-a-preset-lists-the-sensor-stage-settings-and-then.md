# ADR-0054 — A preset lists the sensor stage settings and then one TOML block per edit

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #42
- **Architecture:** [Preset file format](../architecture/presets.md#preset-file-format)

## Context

[ADR-0018](0018-presets-are-toml-files-read-and-written-with-toml.md) makes presets TOML files that people can edit by hand, but leaves their layout open. What a preset holds is settled by
[ADR-0026](0026-presets-keep-global-edits-whole-and-positioned.md) and [ADR-0052](0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md).

## Decision

- A preset is one `[sensor_stage]` table, then one `[[edit]]` block for each edit, applied from top to bottom.
- Names are the words of `GLOSSARY.md`. A tone curve's handles are written as positions on its grid.
- Only `format_version` and each edit's `type` are required. Any other setting left out takes its default for the edit's
  version, and a version left out is 1. Cahun writes every setting.
- `format_version` goes up only when the existing layout changes meaning, not when an edit is added.
- The demosaicing method and its version are recorded. Where they do not suit the photo's sensor, the default for that
  sensor is used, with a warning.
- A preset is a plain `.toml` file, named by its file name. Any file name is accepted when reading.
- Saving over a preset from the window loses its comments, after a confirmation that says so.

## Alternatives considered

- **Handles as offsets from their point**: a point could be moved by changing one pair of numbers, but the numbers could
  not be compared with the curve's grid.
- **Requiring every setting**: stricter, but tedious to write by hand.
- **A missing version meaning the newest**: a file would change its look by itself.
- **Raising `format_version` with every new edit**: older versions would refuse presets they could read.
- **Leaving demosaicing out**: a later change to it could alter fine detail under an old preset.
- **Refusing a preset whose demosaicing does not suit the photo**: a preset could not be used across cameras.
- **An extension of its own**: could open Cahun on a double click, but text editors would not know the file.
- **Keeping comments, with the `toml_edit` crate**: another dependency for a small gain.

## Consequences

- A default can change with a new version of an edit without altering presets that leave the setting out.
- An older Cahun can read a newer preset as long as it knows all its edits.
- Hand-rounded curve handles are seldom exactly in line, so a small tolerance is needed.
