# ADR-0153 — Saved presets leave out compose until its controls exist

- **Status:** Superseded by ADR-0163
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #125
- **Architecture:** [Saving a preset](../architecture/presets.md#saving-a-preset)

## Context

Presets can now hold a compose edit, and a ratio other than as shot waits until the user places its frame. The window has no way to do that yet, and
does not say that an edit waits. Both come with [#127](https://github.com/cparo/cahun/issues/127) and
[#13](https://github.com/cparo/cahun/issues/13), and so does saving compose in presets. Until then, something has to happen with the compose edits of a project that is saved
as a preset, or that gets a preset.

## Decision

- "Save Preset…" leaves out compose edits, like skipped ones.
- Applying a preset without a compose edit keeps all of the project's compose edits, skipped ones included, in their order at the end of the chain. Only
  if the project has none does a photo that was cropped in the camera get an as-shot one. Edits beyond the most that a chain can have are left out.
- A ratio from a preset is turned to suit the photo when the preset is applied. The project then holds the turned ratio. Those that the project
  has already are not turned.
- An `angle`, `center` or `size` in a preset is a mistake that says why: it belongs to one photo.

## Alternatives considered

- **Saving the ratio and the guide already**: a preset saved from a photo that was cropped in the camera could hold "as shot", which is safe, but any other ratio would wait for
  input that the window cannot take yet.
- **Saving only as-shot compose edits**: nothing is gained, since a preset without one gives the same frame for each photo that was cropped.
- **Refusing to save such a preset**: every photo cropped in the camera has a compose edit, so most presets could not be saved.

## Consequences

- A saved preset can always be read and applied without a question. It gives each photo its own frame as shot.
- A compose edit that the user skipped to see the full image is not remembered by a preset: other photos still open cropped.
- [#13](https://github.com/cparo/cahun/issues/13) replaces the first point of the decision.
