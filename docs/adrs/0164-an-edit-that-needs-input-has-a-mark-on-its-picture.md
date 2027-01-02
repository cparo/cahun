# ADR-0164 — An edit that needs input has a mark on its picture and a button beside the strip

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #13
- **Architecture:** [Strip](../architecture/window.md#strip)

## Context

The [strip](../architecture/window.md#strip) has to highlight an edit that needs the user's input, and a button has to step from one to the next. How they look and where the
button goes was open. A selected step already has a colored edge, and a skipped one is dimmed, with a word across its picture.

## Decision

- The mark is a band with the words "Needs input" at the bottom of the step's picture, in a color of its own with its own background. It leaves the edge
  and the name alone, and is not dimmed while the edit is dragged.
- The button "Next edit that needs input" is at the right of the strip, outside the part that scrolls, in the color of the marks. It is only there while an
  edit waits, and then takes its room from the strip and not from the photo.
- It goes on from the selected step in the order of the chain, and from the last to the first. If only the selected edit waits, it stays selected, and the strip
  scrolls to it.
- Pressing it is the same as selecting the step in the strip: that finishes a movement, takes a typed number if it is allowed, and ends straightening. It
  is not an undo step, and has no shortcut, as selecting a step has none.
- Both are also there for a raw file without a project, where steps can be looked at.
- The strip asks an edit whether it waits (`Edit::need`), and never what kind it is.

## Alternatives considered

- **A colored edge**: the edge shows the selected step, and both can be true of the same edit. It would also tell them apart by color alone.
- **A sign such as "!"**: takes less of the picture, but has to be learned.
- **The words beside the name**: there is no room for both in the width of a step.
- **A bar above the photo**, as for warnings: it would move the photo each time it comes and goes.
- **A button that stays and is turned off**: takes room from the strip for all who never use such presets.
- **Going on by itself after "Use This Frame"**: the user could not look at the result.
- **Only in a project**, where the frame can be placed: the last preset opens the next raw file too, and the user would not see what the project will ask for.

## Consequences

- The band hides the lowest quarter of the small picture.
- The visible part of the strip is 128 px narrower while an edit waits, and changes when the last one is placed.
- Retouching gets its mark and the button by answering `EditKind::need`.
