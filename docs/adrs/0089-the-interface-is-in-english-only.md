# ADR-0089 — The interface is in English only

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Menus and dialogs](../architecture/window.md#menus-and-dialogs)

## Context

Snapshot names that Cahun writes itself are stored in projects, which raised the question of translation (#43).

## Decision

The interface is in English, and its text is written directly in the code, with nothing prepared for translation.

## Alternatives considered

- **Preparing for translation now**: work and clutter for a demand that may never come.

## Consequences

- If there is demand, the code can be searched for text to translate then.
- Names of snapshots saved by then would stay in English.
