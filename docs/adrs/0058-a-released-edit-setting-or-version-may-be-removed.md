# ADR-0058 — A released edit, setting or version may be removed, and using it is then an error

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #42
- **Architecture:** [Edit chain](../architecture/editing.md#edit-chain)

## Context

[ADR-0057](0057-each-edit-has-a-version-that-goes-up-when-its.md) keeps old versions of an edit, and [ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md) promises that a project looks the same in later ones. Some code cannot be
kept forever: a security or legal problem may force it out, an old version may only preserve a bug, and unused code piles up.

## Decision

- A person may decide to remove a released edit, setting or version for security, legal, bug or upkeep reasons. Removal for
  upkeep waits for a major release.
- Each removal is recorded in an ADR and in the release notes.
- Cahun keeps a list of what was removed and when. A preset that uses it gets the error of [ADR-0055](0055-a-mistake-in-a-preset-stops-the-command-line-and.md), saying that it is no longer
  supported and naming the current version if there is one. The window then also offers to use that version.
- Projects follow the same rule, and are not changed on disk until the user saves.
- This is an exception to the rule that anything released keeps working.

## Alternatives considered

- **Never removing anything**: impossible to promise under legal or security pressure.
- **Moving old files to the current version silently**: changes a photo's look without asking.
- **Keeping removed code for projects only**: does not answer a legal or security problem.
- **Reporting it as unknown**: suggests a typing mistake, and gives no way forward.

## Consequences

- An old project may not be able to look exactly as it did. The user is told, and can use an older Cahun.
- How the window handles such a project is left to #43.
