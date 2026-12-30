# ADR-0073 — Export settings are kept for each format and saved in presets and projects

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #40
- **Architecture:** [Export settings](../architecture/export.md#export-settings)

## Context

[ADR-0037](0037-jpeg-files-are-written-with-the-jpeg-encoder-crate.md) leaves open which JPEG settings the user gets, and
[ADR-0054](0054-a-preset-lists-the-sensor-stage-settings-and-then.md) covers only the sensor stage and edits. A preset is
often used on a group of photos exported for the same client or purpose. More formats, such as WebP, may follow.

## Decision

- JPEG has two settings: quality, 95 by default, and chroma subsampling, written as its usual ratio and `4:4:4` by default.
- A preset has an `[export]` table with the format to offer first, and one table for each format, such as `[jpeg_export]`.
  A format's settings apply when that format is chosen. This adds to the layout in ADR-0054.
- On the command line the output name's ending chooses the format, and `--quality` and `--chroma-subsampling` override the
  preset.
- Projects hold the export settings too.
- In the window they belong to the open photo, and are set in a panel shown before the system's save dialog.
- JPEG files are baseline, TIFF files stay uncompressed, and nothing is dithered.

## Alternatives considered

- **One table for all formats**: could not give two formats different values for a setting of the same name.
- **"Full" and "reduced" color detail**: plainer words, but they hide the actual scheme and leave out those in between.
- **Reduced color by default**: smaller files, but fine colored edges soften.
- **Leaving export settings out of presets**: they would have to be set again for every photo in a group.
- **Leaving them out of projects**: saving a preset from a reopened project would silently reset them.
- **Remembering the last export's settings**: one photo's settings would carry over to the next unnoticed.
- **Progressive JPEG**: slightly less widely supported.

## Consequences

- No preset has been released, so no migration is needed.
- The default quality was not checked on real photos. That is to be done when JPEG export is built. The number cannot be
  compared with other programs' scales.
- Only four common subsampling schemes are offered, though the crate can write more.
- `editor_core` defines the settings, since the preset and export crates may not depend on each other.
