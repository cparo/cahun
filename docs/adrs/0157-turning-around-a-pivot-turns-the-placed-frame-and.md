# ADR-0157 — Turning around a pivot turns the placed frame, and holds the view

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #128
- **Architecture:** [Straightening](../architecture/compose.md#straightening)

## Context

[ADR-0109](0109-a-project-keeps-the-frame-as-the-user-placed-it.md) says that turning around a pivot moves the placed frame's center, and that undoing
the angle brings the frame back. [ADR-0155](0155-an-action-starts-from-the-frame-it-changes-a-drag.md) lets any other change of the angle leave the
placed frame alone. Three things were still open:

- What the slider does while a pivot is shown. If it left the placed frame alone, it would turn the photo around another place than the cross on
  the screen, and setting the angle back to 0 after a turn with the protractor would give a frame shifted over the photo.
- Which frame a turn stores if the visible one had to shift or shrink.
- How large the photo is meanwhile. The rectangle that holds a turned photo grows with the angle, so at fit the photo would get smaller while it turns,
  and the pivot would move away from the pointer.

## Decision

- A turn around a pivot turns the center of the placed frame, not of the visible one, and keeps the placed size. So turning back around the same
  pivot gives the same frame, also if it had to shrink in between.
- While straightening is on, the slider and the field of the angle turn around the pivot too. While it is off, they leave the placed frame as it is.
- A frame as shot is not placed by a turn around its own center, give or take 3 pixels, so that it stays the largest that fits.
- While the angle changes, by the protractor or the slider, the scale is held, and the pivot, or without one the frame's center, stays at its exact place
  on the screen. Once the control is let go, the photo is shown at its zoom level again.

## Alternatives considered

- **Starting a turn from the visible frame**, as a drag does: nothing would jump, but a frame that had to shrink would stay small after turning back.
- **The slider always leaves the placed frame alone**: simpler, but the photo would not turn around the cross, and 0 would not bring the frame back.
- **The slider always turns around the frame's center as seen**: it would place a frame where nobody did, and give up what ADR-0155 promises.
- **Fitting the photo at every angle**: always all of it in view, but it would shrink during a turn, by 43% at 45° for a 3:2 photo in an area of 2560 x 1600, with the pivot wandering.
- **A scale at which every angle fits**, for as long as straightening is on: nothing would change size, but the photo would be small all the time.
- **Drawing the pivot on whole pixels only**: the overlay would tremble by up to a pixel from angle to angle.

## Consequences

- After a turn around a pivot with the protractor off again, the slider set to 0 gives the placed size but not the place from before. Undo does, and so does
  turning around the same pivot.
- At fit, corners of the photo can be out of view during a turn.
- The angle takes more work at fit than before, since the photo keeps its size: 38 ms for a quick preview of 24 megapixels, where it was 27.
- After the control is let go, one more quick preview is made in the new size, and the photo then changes its size once.
- The photo is still drawn on whole pixels, so it can be half a pixel off the cross while it turns.
