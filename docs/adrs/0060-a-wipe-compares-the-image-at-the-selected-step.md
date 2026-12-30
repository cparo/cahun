# ADR-0060 — A wipe compares the image at the selected step with the finished one

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #37
- **Architecture:** [Wipe](../architecture/window.md#wipe)

## Context

The strip shows a small picture of the image at each step ([ADR-0059](0059-the-window-shows-the-edit-chain-as-a-strip-of.md)). When an early
step is selected, the large photo could show the image at that step or the finished one. The user needs both: the first to see
what the edit does, the second to judge the result.

## Decision

- The photo is split by a line the user drags. The image at the selected step is on the left, and the finished image on the right.
- The line starts in the center, where it is easy to notice and its purpose is easy to guess.
- Both sides use the finished angle and frame, so that the picture lines up across the line.
- It is hidden when both sides would be the same, and while compose or the white balance picker is in use.

## Alternatives considered

- **Only the finished image**: the step itself could be seen only in its small picture.
- **Only the image at the selected step**: hides the effect of a change on the result.
- **A button to hold for the image at that step**: harder to discover, and never shows both at once.
- **A button to compare with the photo as it opened**: mostly covered by the wipe.

## Consequences

- The preview must have two images ready, not one, whenever the wipe is shown (#39).
- Part of the finished image is covered until the user drags the line aside.
- The image at an early step can look flat or have clipped highlights, since the tone curve may come later.
