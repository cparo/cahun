# ADR-0082 — The window asks to start a project and then saves it by itself

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Starting a project](../architecture/projects.md#starting-a-project)

## Context

A crash or power cut should not lose work, and undo already makes every change easy to reverse. But a project takes about 50 MB
([ADR-0078](0078-projects-store-sensor-values-uncompressed.md)), so one should not appear for every raw file someone only looks at.

## Decision

- A raw file opens as a developed preview. Cahun then asks whether to start a project, and saves it at once if so.
- From then on, each finished adjustment is saved in the background.
- Without a project, the photo can be viewed and exported but not edited.
- Save and Save As remain. There is no question about unsaved changes unless a save has failed.

## Alternatives considered

- **Saving only when asked**: a crash would lose everything since the last save.
- **Starting a project for every raw file opened**: leaves a large file behind after a mere look.
- **Allowing edits without a project**: that work would be unprotected, and closing would need a question about it.
- **A command to go back to the last saved state**: with constant saving there is no such state. Snapshots serve instead
  ([ADR-0084](0084-a-snapshot-keeps-a-named-state-inside-the-project.md)).

## Consequences

- Once a photo is closed, an earlier state is gone unless the user took a snapshot.
- At most, a crash loses the undo history and an adjustment not yet finished or saved.
