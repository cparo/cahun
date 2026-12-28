# ADR-0025 — Editing is a non-destructive ordered chain of edits

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Edit chain](../architecture/editing.md#edit-chain)

## Context

Edits build on each other: sharpening before a tone curve does not look the same as after it. The user
needs to try things, and to change or undo an early step without losing the later ones.

## Decision

- The editing of a photo is an ordered chain of edits. Each can be adjusted, reordered or removed at any
  time, and the image is rendered again from the raw file to match.
- Consecutive uses of one retouching tool may be one edit holding a list of actions, ordered only if the
  actions depend on each other's results.
- Rendered output along the chain may be kept and reused.

## Alternatives considered

- **One fixed set of adjustments in a fixed order** — simpler and easier to make fast, but hides the
  order from the user and takes away control over it.
- **Changing pixels directly, with an undo history** — an early step could not be changed without
  redoing everything after it.
- **Every retouching action as its own edit** — a photo with a hundred dust spots would bury the rest of
  the chain.

## Consequences

- An early change means rendering every later edit again. Kept output helps only for the edits before
  the change.
- A full-size kept image takes about 290 MB, so how many are kept must be limited.
- Turning sensor values into an image comes before the chain ([ADR-0027](0027-processing-has-a-fixed-sensor-stage-before-the.md)).
