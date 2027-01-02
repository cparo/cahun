# ADR-0160 — Snapshots stay whole in memory and are compared as they would be written

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #130
- **Architecture:** [Snapshots](../architecture/projects.md#snapshots)

## Context

[ADR-0084](0084-a-snapshot-keeps-a-named-state-inside-the-project.md) and [ADR-0081](0081-a-project-puts-what-never-changes-first-and-keeps.md) settle what a snapshot is and how it is stored, but not what
"exactly the same as some snapshot" means, who holds the snapshots while a project is open, or what the window does with names from a project of someone else.
Such a name can have any character and nearly 2 MiB, and a project can have 9999 snapshots.

## Decision

- The window holds all snapshots and hands them to each save beside the state. The project's file is never changed for a snapshot alone in another way.
- A snapshot that was read keeps its text word for word. Renaming replaces only the name in it.
- Two states are the same if Cahun would write the same text for both. A snapshot with a mistake is never the same as the current state.
- Reading a snapshot and comparing run in the background. Taking, renaming and deleting only change the list.
- The name offered is the time as `2027-01-02 15:04:05`. The user can type 200 characters. The window shows at most 60, and a replacement character for each one
  that is a control character or changes the direction of text.
- The list shows the newest first and lays out only the rows near those in view.
- If restoring is wanted from a state that is in no snapshot, "Take Snapshot First" names the new one by the time, without asking for a name.

## Alternatives considered

- **A command of its own to change snapshots in the file**: each would need its own answer for a failed save, a save that is running and another program's change.
  As part of every save, they have those answers already.
- **Comparing the settings as numbers**: a zero equals a negative zero, and a demosaicing method left open differs from the same one named. The text tells exactly what the file keeps.
- **Comparing the stored text itself**: a snapshot edited by hand, or written by another version, would differ for a comment.
- **Refusing a project with strange or long names**: the name harms nothing if it is shown with care, and the photo would be lost to the user.
- **A limit on snapshots below the format's 9999**: 9006 of them took 0.14 s to open and to compare, and up to 0.14 s to save, on an M-series Mac.

## Consequences

- A snapshot taken since the project was opened takes the memory of a state, and one that was read that of its text.
- The window says "Restoring…" while it reads. Closing waits for that.
- A snapshot that Cahun cannot use gives an error that lists its mistakes. Skipping them is #131, which can read the same text.
- Without a list of time zones on the system, as on Windows, the time is in UTC.
