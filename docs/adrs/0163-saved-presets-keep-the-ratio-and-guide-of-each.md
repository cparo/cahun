# ADR-0163 — Saved presets keep the ratio and guide of each compose edit

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #13
- **Architecture:** [Saving a preset](../architecture/presets.md#saving-a-preset)

## Context

[ADR-0153](0153-saved-presets-leave-out-compose-until-its-controls.md) left compose edits out of saved presets, since the window could neither place their
frames nor say that they wait. It can now. [ADR-0026](0026-presets-keep-global-edits-whole-and-positioned.md) and
[ADR-0052](0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md) say what a preset keeps of such an edit, but not what becomes of several, of a skipped
one, or of an as-shot one that the user has turned or dragged.

## Decision

- "Save Preset…" keeps every compose edit that is not skipped, in its place in the chain, with its ratio, its guide and the options of its spiral.
- It never keeps the angle, center and size. An as-shot edit that was turned or dragged becomes a plain "as shot", which needs no input.
- The ratio is saved as the edit has it: a portrait photo saves 2:3, and a landscape photo that gets the preset turns it into 3:2.
- The guide last used on the photo is not saved. Only a compose edit brings its guide along.

These points of ADR-0153 stay as they were:

- Applying a preset without a compose edit keeps all of the project's own, skipped ones included, in their order at the end of the chain. Only
  if the project has none does a photo that was cropped in the camera get an as-shot one. Edits beyond the most that a chain can have are left out.
- A ratio from a preset is turned to suit the photo when the preset is applied. Those that the project has already are not turned.
- An `angle`, `center` or `size` in a preset is a mistake that says why: it belongs to one photo.

## Alternatives considered

- **Only the last compose edit**: one question for each photo, but edits between two compose edits would get another frame than the one they had.
- **Skipped compose edits too**: would say "show the full image", but a preset has no switch for skipped edits, and leaves out all others.
- **Leaving out as-shot edits**, since a cropped photo gets one anyway: loses the guide and the place in the chain.
- **Asking whether to save the frame's ratio**: one more question at each save. Skipping or removing the edit first does the same.
- **A word for a ratio that stands in a landscape photo**: 2:3 chosen for one would stay so, but it changes the format.

## Consequences

- A preset saved from a photo that was cropped in the camera now has an as-shot edit. Applied to a project, it takes the place of a frame that the user placed there. Undo
  brings that back, and a preset without compose leaves it alone.
- A frame that stands in a landscape photo lies in the next one. The user can swap its sides there.
- Several compose edits that wait have to be placed one after the other, which the button beside the strip helps with
  ([ADR-0164](0164-an-edit-that-needs-input-has-a-mark-on-its-picture.md)).
- Placing frames automatically ([#14](https://github.com/cparo/cahun/issues/14)) has the ratio and the guide that it needs.
