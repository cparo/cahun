# ADR-0068 — The preview is quick while a control moves and exact once it is released

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #39
- **Architecture:** [Quick and exact previews](../architecture/preview.md#quick-and-exact-previews)

## Context

A full-size image takes 288 MB, so keeping one for every step of a long chain is not possible, and without them a change to an early
edit means calculating the whole chain again at full size. An image reduced to the photo area, about 2400 x 1600, takes about
46 MB. But a chain run on it is only approximate: fine detail, and sharpening above all, does not look as it will
in the export.

## Decision

- While a control moves, the chain runs on kept, reduced images. When the control is released, the whole chain runs at full
  size in the background, and its reduced result replaces the quick one.
- Quick previews that take longer than 100 ms drop to half the width and height.
- A quick preview that has started is always shown. An exact one is abandoned when a control moves again.
- The strip's pictures and the histogram come from the exact preview, which averages each step and then frees it.
- Zoomed in, only the visible part is calculated while a control moves. The levels are fit, 50%, 100%, 200% and 400%.
- The images kept for an open photo take at most 2 GB.

## Alternatives considered

- **Full size only** — always truthful, but slow for an early edit, and needs full-size images kept along the chain to be fast
  for a late one.
- **Reduced only** — fast, but detail would never be shown as it will be exported, except at 100%.
- **Starting the exact preview when a control has been still for a moment** — shows it without letting go, but the developer
  chose release, which is also when an adjustment counts as finished for undo.
- **Abandoning a quick preview when the control moves again** — the picture could stand still during a long drag.
- **Updating the strip's pictures while a control moves** — takes time from the photo.

## Consequences

- The picture may change slightly, mostly in fine detail, just after a control is released.
- While a control is held still, the preview stays approximate.
- A ten-edit chain is estimated, not measured, to need 1 to 1.5 GB, or somewhat more with the finished full-size images that
  the zoom and the wipe use.
- 1 second for the exact preview is an aim. Sharpening and Markesteijn's algorithm have not been measured.
