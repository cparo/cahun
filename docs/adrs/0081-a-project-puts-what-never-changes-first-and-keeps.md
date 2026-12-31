# ADR-0081 — A project puts what never changes first and keeps each field's own identifier

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Project layout](../architecture/projects.md#project-layout)

## Context

[ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md) says what a project holds, but not how it is laid out. It is saved often ([ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md)), and almost all of
it never changes. `raw_import` gives fields Cahun understands by their display name only, and cuts long unexplained stretches of
bytes to 64 KB.

## Decision

- The entries that never change come first, then the snapshots, then the current state.
- One `format_version` covers the whole project. States use the preset layout, plus positions, `enabled` and the guide.
- Metadata fields are kept whole, each with the identifier the raw file uses.
- The picture in the camera's embedded preview is left out. This narrows "all the metadata" in [ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md).
- No developed image is kept to speed up opening, which [ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md) had left open.

## Alternatives considered

- **Storing fields by display name only**: renaming one later would break old projects, and a field unknown today could not be
  recognized later.
- **Keeping the embedded preview's picture**: it shows the camera's rendering, not the user's edits, and whatever they cropped out.
- **A cached RGB image**: up to 144 MB. Demosaicing takes about 51 ms on 12 threads with today's stand-in for Markesteijn's
  algorithm.

## Consequences

- The metadata types in `editor_core` need a field for the identifier, and `raw_import` must stop cutting values short.
- If opening proves slow once Markesteijn's algorithm is measured, a cached image would need a new `format_version`.
