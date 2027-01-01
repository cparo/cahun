# ADR-0109 — A project keeps the frame as the user placed it

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #89
- **Architecture:** [Placed frame](../architecture/compose.md#placed-frame)

## Context

The frame must shrink to stay inside the photo when the angle changes, and grow back when the angle is undone
([ADR-0051](0051-cropping-and-straightening-are-one-edit-compose.md)). That needs the larger frame to be remembered, and nothing
said whether a project keeps it, or in what units.

## Decision

- A project stores the angle and the frame as the user last placed it: its center and its size, in pixels of the whole upright
  photo. The visible frame is calculated from these each time.
- A compose edit whose frame has not been placed is stored without a center and size.

## Alternatives considered

- **Storing only the visible frame**: simpler, but each reopening would make the shrinking permanent.
- **Storing both frames**: the two could disagree, and a rule would have to say which one wins.

## Consequences

- The frame grows back even after the project is closed and reopened.
- How the visible frame is fitted affects the image, so it belongs to the edit's version. After a release it cannot change
  without a new one.
- The stored frame may reach outside the photo. That is not a mistake in the project.
