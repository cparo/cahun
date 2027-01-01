# ADR-0110 — Compose is in use while its step is selected, and straightening is a mode

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #89
- **Architecture:** [Composing in the window](../architecture/compose.md#composing-in-the-window)

## Context

[ADR-0051](0051-cropping-and-straightening-are-one-edit-compose.md) gives the protractor every drag on the photo: outside its
ring to turn the image, inside to move the pivot. That leaves no way to drag the frame. The rules also hide the wipe and show the
picture beyond the frame "while compose is in use", without saying when that is.

## Decision

- Compose is in use whenever a compose edit is the selected step of an open project. It has no "Apply" or "Cancel".
- Straightening is a mode, turned on and off with a "Straighten" button and off at first. The protractor is shown, and takes drags,
  only while it is on. While it is off, drags move and resize the frame.
- Selecting compose fits the whole image in the window. Leaving it brings back the earlier zoom and position.
- Choosing another ratio keeps the frame's center and about its area.

## Alternatives considered

- **Frame and protractor at once**: a drag inside the frame could mean either.
- **A separate compose mode to enter and confirm**: one more step, while undo already covers mistakes.
- **Keeping the current zoom**: when zoomed in, the frame's edges are often out of sight.
- **Fitting the new ratio inside the old frame**: the frame would get smaller with each change of ratio.

## Consequences

- To see the photo cut to its frame, the user selects another step.
- While compose is in use, moving around a zoomed photo works by scrolling only.
