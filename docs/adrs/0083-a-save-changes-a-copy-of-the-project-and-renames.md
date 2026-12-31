# ADR-0083 — A save changes a copy of the project and renames it over the old one

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Protecting the saved project](../architecture/projects.md#protecting-the-saved-project)

## Context

Saving happens constantly ([ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md)), so a save must be cheap and must never damage the project. Replacing a file with a
newly written one would lose its Finder tags and creation date.

This was tried on macOS 27.2 with a 50 MB file, using Rust's `fs::copy`, a change to the last 8 KB, `sync_all` and `rename`:

| File system | Tags and permissions | Creation date | Time |
|---|---|---|---|
| APFS | kept | kept | about 6 ms |
| HFS+ | kept | lost | 18 to 35 ms |
| exFAT | tags kept | not established | about 50 ms |

## Decision

A save copies the project with `fs::copy`, which makes an instant clone on APFS, changes the end of the copy, flushes it and
renames it over the old project. First it checks that no one else has changed the file.

## Alternatives considered

- **Changing the project in place**: an interruption could leave it damaged.
- **Writing a new file each time**: about 50 MB written for every adjustment, and tags and dates lost.
- **The `macos-tags` crate**: not needed, and last released in August 2024.
- **Setting the creation date separately**: would keep it on HFS+ too, but needs macOS-only code, and so a platform crate.
- **Keeping a backup of the previous version**: doubles the space, and snapshots cover deliberate versions.

## Consequences

- On file systems other than APFS a save briefly needs room for a second copy, and may lose the creation date.
- Some network drives may refuse the flush, so projects may not be savable there. This was not tested.
- The user guide must state both limits once projects are built.
