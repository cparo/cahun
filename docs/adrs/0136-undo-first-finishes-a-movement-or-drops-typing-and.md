# ADR-0136 — Undo first finishes a movement or drops typing and never changes the chain from a field

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #117
- **Architecture:** [Undo](../architecture/window.md#undo)

## Context

[ADR-0061](0061-undo-covers-each-finished-adjustment-until-the.md) makes each finished adjustment one undo step. It leaves open what undo does
when an adjustment is not finished: a slider that is still held, a number typed but not entered, or an edit in the middle of a drag. In a
field, Cmd+Z should undo typing, which iced's fields cannot do. They even take the letter of a shortcut as typed. Undo also has to select a
step that may no longer exist.

## Decision

- Undo drops a number that was typed and not entered, and does nothing else then. The next undo goes on with the chain.
- Undo during a movement finishes it first and then takes it back, so that redo brings it back. An edit being dragged stays in its place.
- While a field has the focus, undo only drops what was typed, and redo and Delete change nothing in the chain.
- Keys with Cmd never reach a field, except those for the clipboard and for selecting everything.
- Undoing an added edit selects what was selected before. Removing an edit selects the one that takes its place, or else the last step.
- Selecting another step or changing the chain counts a typed number as entered if it is allowed, and drops it otherwise, as closing does.
- The history holds whole looks: the sensor stage and the chain, without the export settings. Nothing limits its length.
- While the window asks what to do about a project that is not saved, the chain cannot be changed.
- The first edit is selected when a photo opens.

## Alternatives considered

- **Ignoring undo while a control is held**: if the end of a movement were ever missed, undo would stop working.
- **Undo that takes the last finished change back and keeps the movement**: changes something other than what the user just did.
- **Entering the typed number and then undoing it**: one undo would seem to do nothing but save twice.
- **Undoing typing letter by letter**: needs a history of its own for each field.

## Consequences

- After a slow start on a number, undo loses all of it, not only the last digit.
- If the mouse button is still held after an undo, moving on starts a new adjustment, and nothing can be redone.
- Each field must be named in `typing`, so that the window can ask whether it has the focus.
- Cmd+S in a field saves the number that was typed. Before, its letter was added to the number, which was then refused.
