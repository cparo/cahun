# ADR-0141 — A drag on a tone curve slides along its limits and changes no other point

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #119
- **Architecture:** [Tone curve editor](../architecture/window.md#tone-curve-editor)

## Context

[ADR-0048](0048-the-tone-curve-is-a-bezier-curve-in-stops-with-a.md) says what a tone curve may be: on the grid, a function of its input,
falling only if allowed, with joined handles in line to within 1 degree. Issue #119 asks for an editor in which a drag stops at those
limits. It does not say what happens to the handles when their point moves, or what Delete does at an end of the curve.

## Decision

- Every change is tried against `editor_core`'s own check, and brought as close to what was asked as that allows. The editor has no
  second copy of the rules.
- A drag slides along a limit: it goes as far as it can along one axis and then the other, and takes the closer of the two orders.
- A point takes its handles along. Each keeps its direction, and is shortened as much as it must be. No other point changes in a drag, and
  an interior point keeps 0.1 stops of input between it and its neighbors.
- A joined handle turns the other one with it, which keeps its length as far as that fits. Joining split handles turns both to a direction
  between theirs.
- Each position of the pointer is worked out from the curve at the press, rounded to hundredths of a stop on the axes that moved.
- Clicking the curve divides the segment there, so its shape stays. Adding a point and dragging it in one press is one undo step.
- Delete removes the selected point. An end stays, and Delete then does nothing. Only with no point selected does it remove the edit. Escape
  or a press beside the curve deselects.
- Points and handles are taken within 10 logical pixels, which is about twice what is drawn. A handle closer than 18 to its point is drawn
  and taken at 18.
- The controls of every step are 320 logical pixels wide instead of 260, which makes a stop 17 pixels.
- The editor is drawn with a shader of Cahun's own.

## Alternatives considered

- **A drag that stops at the first limit it meets**: the point would stick, and a quick drag would stop somewhere else than a slow one.
- **Pushing neighbors away or shortening their handles**: it allows more, but changes parts of the curve that the user did not touch, and a
  drag back would have to undo that.
- **Refusing a move that the handles do not fit**: in the starting curve, points could then hardly move toward their neighbors.
- **Delete at an end removes the edit**: a user who meant the point would lose the whole curve.
- **A wider panel for the tone curve only**: the photo would change its size whenever a step is selected.
- **iced's `canvas`**: it needs `lyon`, and [ADR-0126](0126-iced-and-rfd-are-built-with-as-few-features-as.md) keeps iced's features few.

## Consequences

- To move a point past what a neighbor's long handle allows, the user must shorten that handle first.
- Handles that were shortened at a limit come back only within the same drag, or with undo.
- Two points closer than about 10 pixels can still be told apart, as the closest is taken. A person must judge whether that is easy.
- In a small window, the controls must be scrolled to see all of the grid.
