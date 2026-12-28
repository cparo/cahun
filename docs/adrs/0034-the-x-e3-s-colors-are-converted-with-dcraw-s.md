# ADR-0034 — The X-E3's colors are converted with dcraw's published matrix

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #21
- **Architecture:** [Sensor values](../architecture/raw-import.md#sensor-values)

## Context

A camera's red, green and blue are not those of any standard color space. Without a conversion, colors are
only approximate. The raw files of the X-E3 do not hold one that we could identify.

## Decision

`raw_import` holds the matrix from CIE XYZ (D65) to the X-E3's colors that dcraw 9.28 lists for this
camera, and gives it to `editor_core` with the sensor values. dcraw's header restricts only its Foveon
functions and says "All other code remains free for all uses". Only these nine numbers are taken from it.

## Alternatives considered

- **No conversion** — copies nothing, but colors look dull and shifted.
- **Fitting a matrix to the developer's photos and their JPEGs** — tried on five photos. The results
  differed a lot between photos, and include the film simulation's look.
- **Measuring a color chart** — the most independent source, but needs a chart and controlled light. It can
  replace this matrix later.

## Consequences

- One matrix serves every light source, so colors are less accurate far from daylight.
- On the five sample photos, hues agree with the camera's JPEGs, and colors are weaker than theirs.
- Each further camera needs its own matrix, with its own source recorded.
- Once a release has used the matrix, replacing it changes how photos look, so it needs approval.
