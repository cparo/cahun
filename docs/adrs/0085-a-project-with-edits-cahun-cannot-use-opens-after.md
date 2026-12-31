# ADR-0085 — A project with edits Cahun cannot use opens after a snapshot is taken

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Mistakes in projects](../architecture/projects.md#mistakes-in-projects)

## Context

[ADR-0058](0058-a-released-edit-setting-or-version-may-be-removed.md) lets a released edit be removed, and left to #43 how the window handles a project that uses one. It also said such a
project is not changed on disk until the user saves, which constant saving ([ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md)) rules out.

## Decision

- The window lists the faulty edits and offers to skip them, use current versions, or cancel.
- If the user goes on, the state as loaded is first kept word for word in a snapshot named for what happened.
- This replaces "not changed on disk until the user saves" in [ADR-0058](0058-a-released-edit-setting-or-version-may-be-removed.md). The rest of that record stands.
- A damaged project, or one in a newer format, is refused.

## Alternatives considered

- **Going on in a numbered copy**: safe, but repeats 50 MB and leaves two projects for one photo.
- **Not saving until the user asks**: leaves the work unprotected, and the next save would still lose the skipped edits.
- **Opening what can be read of a damaged project**: wrong sensor values could pass for the photo.

## Consequences

- A project made by a newer Cahun can be edited in an older one, and its unknown edits restored later in the newer one.
- Snapshots must be able to hold edits this version of Cahun does not understand.
