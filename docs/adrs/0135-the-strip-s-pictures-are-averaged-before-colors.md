# ADR-0135 — The strip's pictures are averaged before colors are limited and drawn with Cahun's own GPU code

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #117
- **Architecture:** [Step pictures, histogram and wipe](../architecture/preview.md#step-pictures-histogram-and-wipe)

## Context

The strip shows a picture of the image after each step, made by averaging the full-size image in the exact preview
([ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md)). That leaves open how large the pictures are, when their colors are
brought into sRGB, and how they are drawn. iced's widget for images needs its `image` feature, which adds a crate, and holds 8 bits for each
color ([ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md)).

## Decision

- Each picture is averaged in linear light, and only then fitted to sRGB. It is the largest that fits in 240 x 160 pixels, and is shown 120 x 80
  logical pixels large, whatever the window's scale.
- Every exact preview makes the pictures of all steps again. A skipped edit gets the picture of the step before it, and a chain is
  calculated exactly as without it.
- Until the next exact preview, a changed chain shows the pictures it has by the number of edits applied before each step. A
  new edit shows the last one.
- The pictures are drawn with Cahun's own GPU code, like the photo. Only those in view are on the graphics processor.

## Alternatives considered

- **Fitting to sRGB at full size, as for an export**: the last picture would be the finished image exactly, but this is the slowest part of the
  exact preview, 30 to 300 ms for each step.
- **Keeping the pictures of steps before the change**: saves 3 to 8 ms for each, which is not worth the extra rules.
- **iced's image widget**: needs a new crate, and draws nothing for a moment when given much at once.
- **An empty place until the picture is there**: the strip would flicker with every change.

## Consequences

- On an M4 Pro, the four pictures of the starting chain with sharpening add 13 to 30 ms to an exact preview of 95 to 120 ms, measured on
  two photos. Quick previews do not make them.
- A picture takes up to 0.3 MB, which counts toward the 2 GB. A chain of 1,000 edits, the most that a project holds, needs about 0.3 GB.
- A picture can differ a little from the photo where many pixels lie outside sRGB. After ten sharpening edits in one chain, the
  pictures were visibly more colorful than the photo.
- Right after an edit is moved, its picture is that of its new place before the move, for less than a second with a short chain.
