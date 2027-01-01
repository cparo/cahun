# ADR-0107 — The first controls wait for projects

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #88
- **Architecture:** [Starting a project](../architecture/projects.md#starting-a-project)

## Context

A photo cannot be edited in the window without a project
([ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md)). The plan for the initial use case builds the window
before projects, so the window's first controls would have had nothing to save to.

## Decision

- The core of projects is built before the window's first control: the file format, starting a project, saving it
  automatically and safely, and opening it again.
- No version of Cahun lets a photo be edited without a project, not even while the window is being built.
- Snapshots, Save As, and opening a project that has faulty edits come later, with the crop and project slices.

## Alternatives considered

- **Editing in memory only until projects exist**: shows the first control one slice sooner, but builds a way of editing that
  is later replaced, and loses work on closing.

## Consequences

- The window can only show photos until the project file format is built.
- Until faulty edits can be skipped, a project that has any is refused with an error.
- The compose edit is added to projects after their format exists. That does not raise `format_version`
  ([ADR-0081](0081-a-project-puts-what-never-changes-first-and-keeps.md)).
