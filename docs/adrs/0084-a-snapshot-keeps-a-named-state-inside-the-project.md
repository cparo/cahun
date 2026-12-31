# ADR-0084 — A snapshot keeps a named state inside the project

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Snapshots](../architecture/projects.md#snapshots)

## Context

With constant saving, the user needs a way to keep a state before trying something else. Copies such as `_v2_final.cahun` each
repeat 50 MB of sensor values, and soon nobody knows which is which.

## Decision

- The File menu offers "Create Snapshot" and "Restore Snapshot". A snapshot holds the whole current state and is named by date
  and time unless the user types a name.
- Restoring is one undo step. It first offers to take a snapshot of a current state that has none.
- Snapshots can be renamed and deleted.

## Alternatives considered

- **Separate copies through Save As only**: still possible, but fills the disk and scatters versions of one photo.
- **Saving the undo history**: [ADR-0061](0061-undo-covers-each-finished-adjustment-until-the.md) rejects it, since it would keep every state, wanted or not.
- **Restoring without asking**: the current state could be lost for good once the photo is closed.

## Consequences

- Whoever receives a project can see its snapshots, with their names and times.
- A snapshot takes a few kilobytes.
- Later versions of Cahun must go on reading the states in snapshots, as they do the current one.
