# ADR-0062 — An edit can be skipped without removing it, and presets leave it out

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #37
- **Architecture:** [Skipped edits](../architecture/editing.md#skipped-edits)

## Context

To see what an edit contributes, or to try a photo without it, the user would have to remove it and undo that, which stops being
possible after a few more changes.

## Decision

- Each edit has an "Enabled" switch in its controls. One that is not enabled is not applied, and is marked "Skipped" in the strip.
- Projects keep the switch. Presets leave out edits that are not enabled.
- The switch is not an edit setting, and is not part of the preset format.

## Alternatives considered

- **A button to hold to see the photo without the edit**: stores nothing, but cannot leave an edit out while working on others.
- **Storing the switch in presets**: a preset would carry edits that do nothing.
- **The words "On" and "Off"**: say less clearly that the chain goes on without the edit.

## Consequences

- Rendering a chain must give exactly the result it would give without its skipped edits.
- A preset saved from a photo cropped in the camera, with its compose edit skipped, has no compose edit. Applying it to a photo
  cropped in the camera adds an as-shot one
  ([ADR-0052](0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md)).
- "Skip" also describes faulty preset edits that the user chooses to leave out
  ([ADR-0055](0055-a-mistake-in-a-preset-stops-the-command-line-and.md)). Those are dropped, and do not appear in the strip.
