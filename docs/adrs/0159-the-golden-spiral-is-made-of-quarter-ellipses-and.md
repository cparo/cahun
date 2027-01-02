# ADR-0159 — The golden spiral is made of quarter ellipses, and guides stay while straightening

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #129
- **Architecture:** [Guides](../architecture/compose.md#guides)

## Context

[ADR-0053](0053-a-compose-edit-keeps-its-guide-and-the-default-is.md) places a golden spiral by its boxes, but does not say which curve goes through them, nor how far
inward. The lines must be smooth at every zoom level, cheap to draw while the frame is dragged, and lie inside the frame only. It also does not say what happens
to a guide while the protractor or the fine grid is shown, which are red too.

## Decision

- Each box cuts 61.8% off what the boxes before left, and holds a quarter of an ellipse. In a true spiral, the boxes are squares and the curves quarters of circles.
- A true spiral lies in a golden rectangle whose own golden lines cross where those of the frame do. It lies on its side or stands, as the quadrant and the
  direction ask for, and is as large as fits. This meets the rule for the fifth box in every shape of frame, both ways around.
- The graphics processor draws each quarter as one shape, with a distance worked out for each pixel. The spiral ends where a box is narrower than three times the line.
- The guide stays while the photo is straightened, with the protractor and the fine grid over it.

## Alternatives considered

- **A logarithmic spiral**, the exact golden spiral: it crosses the sides of its boxes slightly, and so would leave the frame. It also has no exact place for the boxes
  that it is placed by. Beside it, the quarters differ by little.
- **Many short straight lines**: no new shape, but hundreds of them at high zoom, and the smoothed ends overlap and show as dots.
- **Hiding the guide while the angle changes**: a calmer picture, but composing is why the frame is where it is, and turning can shift and shrink the frame.
- **Another color for the guide**: easier to tell from the grid, but all overlays are red until #66.

## Consequences

- The curve bends more sharply from one box to the next, without a corner. In a strongly stretched spiral this shows a little.
- While the photo turns, the lines of a guide are hard to tell from those of the fine grid. Better colors (#66) would help.
- The ends of curves and diagonals stay about a pixel inside the frame, so that their smoothed edges do too.
- The boxes are plain geometry that knows nothing of the screen. Placing the frame by the guide (#14) can move them to `editor_core` when it needs them.
