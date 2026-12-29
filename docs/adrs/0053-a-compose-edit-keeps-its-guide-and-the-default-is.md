# ADR-0053 — A compose edit keeps its guide, and the default is the golden ratio

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #36
- **Architecture:** [Guides](../architecture/compose.md#guides)

## Context

A guide drawn over the photo helps to place the frame and never changes the image. That suggests a preference of the window.
But a later tool may place the frame by the guide (#14), in the window or from a script, and it would need to know which
guide was meant.

## Decision

- The guide and its options are settings of the compose edit, kept in projects and presets.
- A new compose edit uses the guide last used on that photo, or else the preset's, or else golden ratio.
- Golden ratio lines divide the frame whatever its shape. A golden spiral can be added, with a chosen quadrant for its
  center and a direction of winding, either stretched to the frame or in true proportions.
- The spiral is placed by its fifth box, which touches the crossing of the lines in the chosen quadrant.
- Overlays are drawn in bright red for now.

## Alternatives considered

- **A preference of the window**: simpler, but lost to presets, scripts and automatic composing.
- **Thirds as the default**: common in other software, but the developer prefers golden ratio.
- **A stretched spiral only**: always fills the frame, but looks squashed in shapes far from golden, such as a square.
- **A true spiral that covers the whole frame**: would run past its edges.

## Consequences

- A project holds settings that do not affect its image, and remembers the guide after its compose edit is removed.
- Changing a guide changes the project, so it counts as something to save.
- The center of a stretched spiral lies about 72% of the way across the frame, not on a crossing at 62%. That is how a golden
  spiral works.
- In a landscape frame, a true spiral winding one way is much smaller than one winding the other, since its golden rectangle
  stands upright.
- Red will not stand out on every photo. Better overlay colors are left for after the initial release (#66).
