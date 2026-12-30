# ADR-0061 — Undo covers each finished adjustment until the photo is closed

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #37
- **Architecture:** [Undo](../architecture/window.md#undo)

## Context

Dragging one control passes through hundreds of values. Undo could cover each of them, only the end of each drag, or only changes
to the chain itself. The three rules were tried in a clickable prototype.

## Decision

- Each finished adjustment is one undo step, and so is adding, moving, removing, skipping or enabling an edit.
- The history covers the sensor stage too. It lasts until the photo is closed, through saves and exports.
- A project does not hold it.

## Alternatives considered

- **Every movement of a control**: reversing one drag would take many undos.
- **Only changes to the chain**: a bad adjustment could not be undone.
- **A history kept in the project file**: undo would work after reopening, but the file would hold every earlier state, edits the
  user removed included, and later versions would have to go on reading them.

## Consequences

- Removing an edit needs no confirmation, since it can be undone.
- After a project is reopened, earlier states cannot be recovered.
- An edit's settings are small, so the history can keep whole states. Rendered images are not part of it.
