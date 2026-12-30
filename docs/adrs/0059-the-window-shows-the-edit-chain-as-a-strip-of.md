# ADR-0059 — The window shows the edit chain as a strip of steps under the photo

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #37
- **Architecture:** [Layout](../architecture/window.md#layout)

## Context

The window needs a place for the photo, the edit chain and the controls. The chain is ordered, and the order changes the result
([ADR-0025](0025-editing-is-a-non-destructive-ordered-chain-of.md)), so the user must be able to see and change it easily.
Three layouts were compared in a clickable prototype, with chains of 2 to 10 edits.

Later workflows may need masking or compositing. An edit chain would then have to branch and join, with several inputs or
outputs, which a list cannot show.

## Decision

- The chain is a strip under the photo, from left to right, starting with the sensor stage. The controls of the selected step
  are beside the photo, apart from the strip.
- Each step shows only its name and a picture of the image after it.
- The strip stays separate from the controls so that it can later show a branching chain.
- A histogram is drawn behind the tone curve, and nowhere else.

## Alternatives considered

- **The chain in a side panel, with the selected edit opening in place**: keeps order and settings together and takes no height
  from the photo, but has no natural way to show branches.
- **One floating panel for one step at a time**: gives the photo the most room, but covers part of it and hides the order.
- **A summary of the settings on each step**: repeats what the controls show, and crowds the strip.
- **A histogram of the finished image, always visible**: not needed for now.

## Consequences

- The strip takes height from the photo, and about ten steps fill the width of a 1440 px window before it scrolls.
- Changing an early step means new pictures for every step after it. How they are made without slowing the preview is for #39.
- Chains that branch are left for after the initial release (#70), and so is a strip without pictures for long or slow chains
  (#71). Presets keep their simple list. `format_version` lets a layout for branches be added later.
- The prototype is on the developer's machine only (local branch `prototype/window`).
