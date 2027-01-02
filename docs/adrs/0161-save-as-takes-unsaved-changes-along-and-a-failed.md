# ADR-0161 — Save As takes unsaved changes along and a failed copy changes nothing

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #130
- **Architecture:** [Saving](../architecture/projects.md#saving)

## Context

The project is saved after every change ([ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md)), so that Save As is the way to leave one version alone and go on in another. It was open
which of the two gets a change that is not finished when the user chooses the place, what happens if the user chooses the project itself, and what state the window
is in after a copy that failed.

## Decision

- What is still moving or typed when the place is chosen goes only into the copy. What was finished before is saved in the first project as always.
- The place follows the rules for an export ([ADR-0144](0144-an-export-replaces-only-the-file-that-was-there.md)): only the file that was there when the dialog closed is replaced, checked again right before, and a
  link is replaced itself. The raw file is refused under every name.
- The project's own file is an ordinary save, with the check for another program's changes. It is known by its folder and name, or by being the file that the opened
  link leads to. Another link or hard link to it is another place, and becomes the copy.
- If the copy fails, an error says so, the window goes on in the first project, and unsaved changes are saved there. Closing and quitting stop.
- "Save Elsewhere…" after a failed save, and a place chosen for a new project, use the same code. After a failed save, a copy that fails too keeps the warning.

## Alternatives considered

- **Saving everything in the first project before copying**: safe, but the change made last would be in the version that the user wants to leave alone.
- **Treating every name of the project's file as the project**: saving "to" a link would change the first project, which the user asked to copy.
- **Treating a failed copy like a failed save**: the warning would say that the project is not saved, which is not true.

## Consequences

- The first project is byte for byte as at its last save.
- A project started at a chosen place now also refuses a file that changed since the dialog closed.
- If the user chooses a name without `.cahun` and the name with it is taken, the copy fails, and they have to choose again.
