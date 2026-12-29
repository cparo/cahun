# ADR-0051 — Cropping and straightening are one edit, compose, that sets a frame without discarding pixels

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #36
- **Architecture:** [Compose edit](../architecture/compose.md#compose-edit)

## Context

The initial use case includes cropping and straightening. Changing the angle changes which rectangles fit inside the
photo, so the two depend on each other. Edits after them also need to know what a changed crop does to their positions,
and new edits go at the end of the chain ([ADR-0047](0047-a-photo-opens-with-exposure-and-then-a-tone-curve.md)), so most
edits come after a crop.

## Decision

- Cropping and straightening are one edit, called compose. Perspective correction would join it later.
- Compose sets a frame and discards nothing. Later edits can read the real pixels beyond it, and only export cuts to it.
- The frame always stays inside the photo. Later positions are stored relative to the whole upright photo.
- The angle covers the full circle, set by number, by quarter-turn buttons, or by dragging around a pivot with a
  protractor. Quarter turns are exact, and other angles use bicubic (Catmull-Rom) interpolation in linear RGB.

## Alternatives considered

- **Two edits, crop and straighten**: each would keep changing the other's limits, and two resamplings could follow.
- **Discarding pixels outside the frame**: simpler and a little faster, but a blur near the edge would lack the real scene
  around it, and the window needs those pixels anyway to show what is being cut.
- **Adding new edits before a final compose**: gives them the pixels too, but makes an edit's place depend on its kind, which
  ADR-0047 rejected.
- **Positions relative to the frame**: moving the frame would move every retouch off its subject.
- **Allowing empty corners, filled with a color**: rarely wanted in a photograph.
- **Lanczos-3 interpolation**: may keep slightly more detail, but reads more pixels and tends to leave stronger ripples beside
  hard edges, which matter more with highlights several times brighter than white.
- **Drawing a line along the horizon to set the angle**: the developer prefers the protractor alone.

## Consequences

- An image in the chain has a frame as well as its pixels, and every edit must respect both.
- Pixels outside the frame are processed as far as later edits need them, which costs some time.
- The choice of interpolation rests on known properties of the methods, not on a comparison of the developer's photos.
- The method cannot change after a release without changing how released versions render.
- Mirroring and perspective correction are left out for now. Perspective is not on the list of techniques exempt from patent
  research.
