# ADR-0047 — A photo opens with exposure and then a tone curve, and new edits go at the end

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #33
- **Architecture:** [Starting chain](../architecture/editing.md#starting-chain)

## Context

[ADR-0044](0044-a-photo-opens-with-a-visible-tone-curve-and-the.md) starts a photo with a tone curve alone, whose white moves with
the brightest level the file could record: 0.72, 1.72 or 2.72 stops above white, for a dynamic range setting of 100%,
200% or 400%. Designing the controls raised two problems:

- New edits go at the end of the chain. An exposure edit added there comes after the curve, where anything it pushes
  above white is cut off on export.
- The tone curve now has a fixed grid ([ADR-0048](0048-the-tone-curve-is-a-bezier-curve-in-stops-with-a.md)), so no point of it
  can follow the sensor's limit.

## Decision

- The starting chain is exposure at 0, then the tone curve.
- The starting curve is the same for every photo, and reaches white at an input of +0.72 stops.
- Every edit the user adds goes at the end of the chain, whatever its kind. It can then be moved.
- Exposure runs from -5 to +5 stops, with 0 as its default. Controls move in steps of 1/3 stop, and finer values can be typed.
- This replaces, in ADR-0044, the starting chain of one edit and the white at the sensor's limit. The rest of that record
  stands, including the soft shoulder, the dynamic range push and what a preset replaces.

## Alternatives considered

- **Adding exposure just before the first tone curve**: protects highlights, but makes the place of a new edit depend on
  its kind.
- **A white that follows the sensor's limit**: keeps every recorded highlight, but the same curve would differ between
  photos, and it raises awkward cases: points past the limit, and exposure moved ahead of the curve.
- **White at +1.72**: matches the camera's JPEG at 200%, but blown highlights at 100% would come out slightly gray, at
  roughly 245 of 255.
- **Steps of 0.1 stops**: finer, but unlike the camera's own dial.

## Consequences

- At 200% and 400%, highlights in the top one or two stops open as white. The data is kept, and lowering exposure or
  changing the curve brings it back.
- The shoulder is shorter than the camera's at 200%, so the edge of a bright spot needs checking by eye (#60).
- Lowering exposure before the curve can turn blown highlights slightly gray.
- A second exposure edit goes after the curve unless it is moved.
- That the limit at 100% is +0.72 comes from darktable's documentation, not from a photo (#61).
