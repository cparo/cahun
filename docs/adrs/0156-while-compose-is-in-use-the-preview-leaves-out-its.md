# ADR-0156 — While compose is in use, the preview leaves out its frame

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #127
- **Architecture:** [The photo while compose is in use](../architecture/preview.md#the-photo-while-compose-is-in-use)

## Context

While compose is in use, the window shows the finished picture beyond the frame as well as inside it. Dragging the frame has to be smooth, and must not
calculate again what is already there. The [previews](../architecture/preview.md#quick-and-exact-previews) calculate only what lies in the
finished frame, plus a margin. A turned photo leaves corners where there is no photo.

## Decision

- While a compose edit is selected, the previews run another chain: that edit lets through all that it receives, turned by its angle, and later
  compose edits are left out. All other later edits are applied, so the picture beyond the frame is the finished one.
- The frame is not in that chain. Moving it changes only what is drawn over the picture.
- Selecting or leaving compose, and an angle that is typed or set with a button, give a quick preview first and then the exact one.
- The color around the photo covers the corners that hold no photo.
- The strip's pictures come from the same chain, in twice the width and height, and are drawn cut to their frames.
- Each compose edit starts at fit, with a zoom kept apart from that of the photo.

## Alternatives considered

- **Calculating the picture beyond the frame apart, and joining the two**: twice the code for the same pixels, and a visible seam as long as only one of them is
  exact.
- **Showing the unfinished picture beyond the frame**, as the compose edit receives it: nothing to calculate, but the colors would jump at the frame, and it
  would be hard to judge what to take in.
- **Showing the mirrored photo in the corners**, which sharpening reads ([ADR-0154](0154-a-frame-shifts-before-it-shrinks-and-beyond-a.md)): it looks like photo,
  but no frame can hold it.
- **Waiting for the exact preview when compose is selected**: the last picture would stay for up to a second, without what lies beyond the frame.
- **Leaving the strip's pictures as they were**: they would not follow the frame until compose is left.

## Consequences

- Selecting compose, and leaving it, recalculates the photo once, as a changed edit does.
- At 100%, a photo turned by 45° makes a picture of about twice as many pixels as the photo has. For 24 megapixels that stays within the
  [memory limit](../architecture/preview.md#memory), but a camera with many more may need the picture to be limited.
- While an earlier compose edit is selected, the effect of later ones shows only in the strip.
- The guides, the grid and the protractor can be drawn over the same picture.
