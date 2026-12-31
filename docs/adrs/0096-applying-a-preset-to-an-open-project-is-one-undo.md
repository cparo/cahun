# ADR-0096 — Applying a preset to an open project is one undo step

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #73
- **Architecture:** [Applying a preset to an open project](../architecture/presets.md#applying-a-preset-to-an-open-project)

## Context

A preset can be chosen before a project is started ([ADR-0094](0094-an-opening-panel-offers-the-last-used-preset-and-a.md)). The user may also want one later, over edits already made.

## Decision

- "Apply Preset…" replaces the open project's sensor stage settings, whole edit chain and export settings.
- It is one undo step and needs no confirmation.
- Export settings stay outside undo ([ADR-0073](0073-export-settings-are-kept-for-each-format-and-saved.md)), so undoing it leaves them as the preset set them.
- If the preset has no compose edit, the project's own is kept, at the end of the chain.

## Alternatives considered

- **Presets only when starting a project**: simpler, but changing one's mind would mean starting again.
- **Adding the preset's edits after the existing ones**: the result would depend on what was there, and most photos would get
  two tone curves.
- **Asking first**: undo already gets everything back except the export settings.
- **Making export settings part of this undo step**: undo would cover them in one case and not in others.

## Consequences

- Edits made before are gone once the photo is closed, unless the user took a snapshot.
- A frame the user placed survives a preset that has no compose edit of its own.
