# ADR-0086 — The develop command accepts a project

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Projects on the command line](../architecture/projects.md#projects-on-the-command-line)

## Context

The same photo and edits must give identical pixels in the window and on the command line ([ADR-0019](0019-six-domain-constraints-govern-every-change.md)). A project holds both,
so it is the natural way to compare them.

## Decision

`cahun develop` takes a project in place of a raw file, and uses its current state and export settings. Any mistake in the state
fails, as in a preset ([ADR-0055](0055-a-mistake-in-a-preset-stops-the-command-line-and.md)). `--preset` with a project is an error, and the command line never writes a project.

## Alternatives considered

- **Raw files and presets only**: positioned edits could not be tested from the command line.
- **Letting `--preset` replace the project's edits**: it is unclear what should happen to its positioned edits.
- **Creating projects from the command line**: nothing needs it yet.

## Consequences

- A script can export finished projects again, for instance at another JPEG quality.
- Snapshots cannot be chosen from the command line yet.
