# ADR-0155 — An action starts from the frame it changes: a drag from the one seen, a ratio from the one placed

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #127
- **Architecture:** [Placing the frame](../architecture/compose.md#placing-the-frame)

## Context

A compose edit has two frames: the one the user placed, which is stored, and the visible one, which is
[fitted](../architecture/compose.md#fitting-the-frame) to the angle. [ADR-0109](0109-a-project-keeps-the-frame-as-the-user-placed-it.md) says that moving or
resizing makes the visible one the placed one. It does not say which of the two a new ratio, a swap or a quarter turn starts from. The rules also leave open
what a drag does at the edge of the photo, and how close the pointer must be.

## Decision

- A drag starts from the visible frame, since that is what the user holds.
- A ratio, a swap and a quarter turn start from the placed frame, and store their result without fitting it. Another angle leaves the placed frame alone.
- Every change to an edit that waits places the proposal first, since "changing it" is what
  [ADR-0111](0111-a-ratio-from-a-preset-takes-effect-once-the-user.md) asks for.
- A frame as shot stays unplaced until it is dragged or gets another ratio, so that it goes on following the camera's ratio when the photo is turned. A quarter turn
  places it only if it would not lie the right way otherwise.
- A dragged edge or corner stops at the limits, with the opposite one in place. With a ratio, the frame takes the size closest to what the pointer asks for.
- Edges are taken within 9 logical pixels and corners within 20 along the edges. Inside a small frame, each reaches over a third at most, so that
  there is always something left to move it by.
- The ratios in the menu stand if the frame does. A typed one is taken as typed.
- Escape gives back the frame from before a drag, as on the tone curve. The arrow keys do nothing to the frame.

## Alternatives considered

- **Starting a ratio from the visible frame**: in a turned photo, 3:2 to 1:1 and back would give a smaller frame each time.
- **Starting a drag from the placed frame**: if the angle had shrunk or shifted it, the frame would jump when the pointer first moves.
- **Shifting the frame when a resize meets a limit**: gives larger frames, but the edge on the other side moves without being touched.
- **Only corners for frames with a ratio**: simpler, but the issue asks for edges too, and the closest edge is easier to hit.
- **Moving the frame with the arrow keys**: they belong to the sliders, and full keyboard control is not a goal
  ([ADR-0066](0066-common-actions-have-shortcuts-but-full-keyboard.md)).

## Consequences

- After a new ratio, the placed frame can be larger than the visible one. It gets its size back when the angle goes back to 0.
- "About the same area" holds for the placed frame. Where it does not fit, the visible one is smaller.
- The protractor ([#128](https://github.com/cparo/cahun/issues/128)) can use the same module for turning around a pivot.
