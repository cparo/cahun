# ADR-0069 — White balance is previewed by re-tinting and noise reduction comes before it

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #39
- **Architecture:** [Shortcuts in the quick preview](../architecture/preview.md#shortcuts-in-the-quick-preview)

## Context

Both sensor stage settings change what demosaicing receives
([ADR-0027](0027-processing-has-a-fixed-sensor-stage-before-the.md)). Measured on an M4 Pro with 12 threads, redoing the sensor
stage and the simple chain takes 73 to 98 ms with the averaging stand-in for demosaicing (#31). Markesteijn's algorithm does more
work. Noise reduction alone takes about 360 ms (#50). Sharpening works on detail that a reduced image does not hold.

## Decision

- While the temperature or tint moves, the change in white balance is applied to the kept, demosaiced colors. The exact
  preview demosaics again.
- Noise reduction comes before white balance in the sensor stage, so a change of white balance never repeats it.
- Noise reduction has no shortcut. The preview updates as often as it can, and shows that it is working.
- While a control moves, sharpening is approximated with the scales the reduced image can hold. The window suggests judging it at
  100%.

## Alternatives considered

- **Demosaicing again on every movement of white balance** — exact, but likely to miss 100 ms with Markesteijn's algorithm.
- **Leaving sharpening out until a control is released** — its own controls would seem dead.
- **Blending with the unreduced image to preview the noise reduction amount** —
  [ADR-0041](0041-noise-reduction-averages-nearby-sensor-values-of.md) turned blending down, partly for a patent.

## Consequences

- During a white balance drag, small errors are likely at fine edges and near clipped highlights.
- A new noise reduction amount is estimated to take about 450 ms at fit and 90 ms at 100% zoom, with the stand-in.
- Noise reduction before white balance gives the same result as after it, apart from rounding, provided the noise level is
  scaled with each color.
- Any later sensor stage setting needs its own answer to how it is previewed.
