# ADR-0026 — Presets keep global edits whole and positioned edits without their positions

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** #13
- **Architecture:** [Global and positioned edits](../architecture/editing.md#global-and-positioned-edits)

## Context

A crop or a retouch fits one photo. Applied unchanged to another, it lands in the wrong place. The tools'
settings, such as an aspect ratio, are still worth reusing.

## Decision

- Edits are either global or positioned. A preset keeps global edits whole, and positioned edits with
  their reusable settings but not where they were applied.
- In the window, the user sees a preset's whole chain and is led through the edits that need input
  (#13).
- The command line applies global edits only.

## Alternatives considered

- **Leaving positioned edits out of presets** — loses the tool settings, and the user's place for those
  edits in the chain.
- **Keeping positions, on request** — lets the command line crop, but makes it easy to cut or retouch the
  wrong part of a photo unseen.
- **Asking for positions on the command line** — a poor place to choose them.

## Consequences

- The same preset can give different results in the window and on the command line, once the user has
  acted on its positioned edits. With global edits only, the results must still be identical
  ([ADR-0019](0019-six-domain-constraints-govern-every-change.md)).
- Cropping and retouching cannot be tested through the command line, so their tests call `editor_core`.
- A suggested crop (#14) could later fill in a positioned edit, for the user to confirm.
