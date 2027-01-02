# ADR-0146 — A failed export stops closing and quitting

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-02
- **Issue:** #121
- **Architecture:** [Closing and quitting](../architecture/window.md#closing-and-quitting)

## Context

Closing a photo, opening another and quitting wait for a running export
([ADR-0097](0097-closing-and-quitting-wait-for-saves-and-exports.md)). It is not said what happens if that export then fails, for example because
the disk is full. By then the user may be looking elsewhere, and the photo would close at once.

## Decision

- If an export fails, whatever waited for it is given up. The photo stays open, and an error says which file was not created and why.
- If macOS asked whether Cahun may quit, it is told "no" at once, as after a failed save
  ([ADR-0132](0132-after-a-failed-save-the-system-is-told-not-to-quit.md)).
- An export that the user canceled has not failed. Closing or quitting goes on once it has stopped.

## Alternatives considered

- **Going on all the same**: the user would believe that the photo was exported, and find no file, or the old one.
- **Showing the error and going on once it is dismissed**: the photo would then close before the user can try again.
- **A question with the choice to close all the same**: one more question, for what pressing Cmd+W or Cmd+Q again does as well.

## Consequences

- A logout or restart is given up when an export fails meanwhile, and macOS names Cahun as the reason. The user starts it again.
- If another photo was to be opened, the user has to open it again.
