# ADR-0132 — After a failed save the system is told not to quit and the window ends the program itself

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #114
- **Architecture:** [Closing and quitting](../architecture/window.md#closing-and-quitting)

## Context

When macOS asks whether Cahun may quit, the answer is "later", and Cahun agrees once its work is done
([ADR-0128](0128-quitting-waits-by-extending-the-application.md)). After a failed save the user must first decide what to do
([ADR-0083](0083-a-save-changes-a-copy-of-the-project-and-renames.md)), which can take any time and can need the system's dialog for a file.
They can also cancel, and then macOS has to be told "no".

## Decision

- While a save runs, macOS waits for it, as before.
- If the save has failed, Cahun answers "no" at once and asks the user. Once they have saved elsewhere, or chosen to close without
  saving, the window closes and ends the program by itself.

## Alternatives considered

- **Keeping macOS waiting until the user decides**: a logout would go on by itself afterwards, but macOS gives up waiting after a while, and
  the dialog for a file would have to work while the program is in the middle of quitting.

## Consequences

- A logout or restart is given up when the last save has failed, and macOS names Cahun as the reason. The user starts it again.
- `macos_platform` passes on a "no" as well as a "yes". It needs no more `unsafe` code for that.
