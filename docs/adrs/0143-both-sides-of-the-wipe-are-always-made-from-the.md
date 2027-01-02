# ADR-0143 — Both sides of the wipe are always made from the same edits

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #120
- **Architecture:** [Step pictures, histogram and wipe](../architecture/preview.md#step-pictures-histogram-and-wipe)

## Context

[ADR-0060](0060-a-wipe-compares-the-image-at-the-selected-step.md) asks for two images whenever the wipe is shown, and
[ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md) for 2 GB at most. Still open were what shows while only one side is
ready, when both sides count as the same, where the line is at other zoom levels, and what is dropped first. Two sides with
different edits would show a difference that no step makes.

## Decision

- Each picture has both sides, made from the same edits at the same size. Until both are ready, the last pair stays. So after another step is selected, the last step's image stays on the left for a moment.
- While there is no left side yet, the finished image does not wait for it. The line appears with the left side.
- One run of the chain gives both sides. The left one is copied after the selected step, and brought into sRGB and reduced like the
  finished image, as if the chain ended there.
- A quick preview brings each side into sRGB only in the columns where it is seen. If the line moves, or is hidden, before the exact preview is
  ready, another quick one is made for what comes into view. Until then those columns show the last exact preview, as they do when
  a zoomed photo is moved ([ADR-0137](0137-a-zoomed-quick-preview-calculates-only-the-visible.md)).
- Both sides are the same if each edit after the selected step is skipped or has settings that change no pixel: exposure at 0, a straight
  tone curve, or sharpening with an amount of 0. `Edit::has_effect` tells. The images themselves are not compared.
- The line's position is a share of the part of the photo that is in view. It starts at a half.
- A press on the line or its handle takes hold of it, and anywhere else of the photo.
- The left side's full-size image is kept within the 2 GB. It is dropped only after all reduced images, and made again when needed.

## Alternatives considered

- **Replacing each side as soon as it is ready**: a little sooner, but the sides would differ by more than the steps between them.
- **Hiding the line until the new left side is ready**: it would flicker with each step selected.
- **A position in the photo**: the line would leave the view when the photo is moved or zoomed.
- **Comparing the pixels of both sides**: it would find rare further cases, but only after both are made, and the line would come and go
  while a control moves.
- **Making both sides of a quick preview in full**: the line could move without a new one. But colors far outside sRGB make fitting slow.
  With such a photo, a change of temperature took 104 ms at 100%, and 74 ms without the wipe.
- **Not keeping the full-size image**: each change of the window's size would run the chain again.

## Consequences

- Previews take longer while the wipe is shown. The pull request of #120 has the measurements.
- For 24 megapixels, the left side takes up to 480 MB at 100%, which leaves less for reduced images.
- A new kind of edit must say which settings change nothing.
- An edit after the selected step that happens to change nothing in this photo still shows the wipe, with the same image on both sides.
