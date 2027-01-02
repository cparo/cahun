# ADR-0162 — A project with faulty edits is kept whole before it goes on

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #131
- **Architecture:** [Mistakes in projects](../architecture/projects.md#mistakes-in-projects)

## Context

[ADR-0085](0085-a-project-with-edits-cahun-cannot-use-opens-after.md) says that the window asks about faulty edits, and keeps the state as loaded in a snapshot before it goes on. Open were: what
has a "current version", what happens if no snapshot can keep that state, and when the open photo makes way.

## Decision

- **Current versions** are offered only for a version on the list of removed ones, and only if that gives another state than skipping. A
  version on neither list is taken for a newer one, and is skipped. What is faulty all the same is skipped too, and the question says so.
- The list of removed versions is a value that is passed to the reading code, and is empty in the product. Tests pass their own.
- **The snapshot** holds the text of `edits.toml` byte for byte below its name and time. Only a byte order mark moves to the front of the file, as TOML allows it nowhere else. It is
  saved together with the new state, in the same save.
- **No room for it:** before asking, Cahun checks that the project with that snapshot is within all limits. If it is not, the project is refused, with the reason and the mistakes.
- **`name` or `time` outside the tables** of the state would clash with the snapshot's own. Such a project is refused in the same way.
- The open photo stays as it is until the user has answered. If the file is read again after that, the answer counts for exactly the same text and mistakes only.
- **A snapshot's faults** are asked about before the question about the present state. Skipping in a snapshot takes no other snapshot, as the faulty one stays.
- All mistakes can be seen, 200 at a time. The question about a preset still lists the first 200 ([ADR-0148](0148-skipping-a-preset-s-mistakes-drops-faulty-edits.md)).

## Alternatives considered

- **Offering the current version for an unknown one**: a newer version can mean something else by the same settings, so the photo would look wrong without a word.
- **Going on without the snapshot if there is no room**: loses what the user has in the file.
- **Deleting an old snapshot to make room**: also loses something, and the user has not seen it.
- **Keeping the text in an entry of its own, or as a TOML string**: changes the format, and a snapshot could not be restored like any other.
- **Renaming a clashing `name`**: the text would not be kept word for word.
- **All mistakes in one list**: a file can have over 100,000, and `iced` lays out each.

## Consequences

- A project with 9999 snapshots, or close to another limit, and an edit that Cahun does not know opens only in a Cahun that knows it. Nothing in it is changed.
- No later Cahun can use `name` or `time` for a setting outside the tables of a project's state.
- The first removal (#13 for presets) only adds an entry to the list.
