# ADR-0111 — A ratio from a preset takes effect once the user accepts a frame

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #89
- **Architecture:** [Compose in starting chains and presets](../architecture/compose.md#compose-in-starting-chains-and-presets)

## Context

A ratio from a preset, other than as shot, waits for the user to place the frame
([ADR-0052](0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md)). Nothing said what the window shows when the user selects
such an edit, or what counts as placing it.

## Decision

- Selecting the edit shows the largest centered frame of its ratio as a proposal.
- The proposal takes effect when the user changes it or presses "Use This Frame". Until then the edit still waits, and stays
  highlighted.

## Alternatives considered

- **Placing the centered frame as soon as the edit is selected**: looking at the edit would crop the photo, and stepping past it
  would leave a frame nobody chose.
- **Showing nothing until the user draws a frame**: more work in the common case where the centered frame is nearly right.

## Consequences

- Accepting a centered frame takes one click.
- The window must tell a proposed frame apart from a placed one.
