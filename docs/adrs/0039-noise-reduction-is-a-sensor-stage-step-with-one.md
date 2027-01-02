# ADR-0039 — Noise reduction is a sensor stage step with one amount

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #35
- **Architecture:** [Noise reduction](../architecture/sensor-stage.md#noise-reduction)

## Context

The initial use case includes basic noise reduction. It matters most for raw files taken at high ISO or with
long exposures. [ADR-0027](0027-processing-has-a-fixed-sensor-stage-before-the.md) allows it before
demosaicing, in the edit chain, or both. Demosaicing spreads each pixel's noise to its neighbors, and sharpening
([ADR-0038](0038-sharpening-uses-trous-wavelets-on-luminance-only.md)) leaves color noise to this decision.

## Decision

- Noise reduction is a sensor stage step on the sensor values, before demosaicing. For the initial release
  it covers the X-Trans layout only, and there is no noise reduction edit in the chain.
- It has one setting, the amount, relative to the noise in the photo, so that a preset suits any ISO.
- The amount is 0 by default, which leaves the sensor values exactly as they were.
- The target is a clean photo at ISO 3200 and a usable one at 6400. Nothing is promised at 12800.
- This settles the behavior, not the method. The method follows from research (#50) and a prototype (#51).

## Alternatives considered

- **An edit in the chain** — can separate luminance from color, and changing it does not mean demosaicing
  again. But it works after the noise has spread. It suits scans and images that are already demosaiced,
  which the initial release does not cover.
- **Separate amounts for luminance and color** — each sensor pixel records one color, so the two cannot be
  told apart there without a rough color estimate first.
- **One edit together with sharpening** — sharpening needs luminance, which exists only after demosaicing.
  The sensor stage already guarantees that noise reduction comes first.
- **On by default** — strong noise reduction loses detail that the developer finds worse than the noise.
- **A clean photo at ISO 6400 or 12800** — needs a more complex method, and goes beyond the quality wanted for
  the initial release.

## Consequences

- Color blotches cannot be removed while keeping the grain: reducing one reduces the other, and some fine
  detail. If that keeps ISO 6400 from being usable, the single amount must be decided again.
- Changing the amount means demosaicing again and rendering the whole chain, which the preview has to
  allow for (#39).
- The earlier [patent research](https://github.com/cparo/cahun/issues/28) mostly assumed a demosaiced RGB image, so
  the chosen method needs its own.
- Hot and dead pixels are a separate step, still to be decided (#52).
- Left for later: a noise reduction edit, other sensor layouts, and a model that denoises and demosaics
  together, which ADR-0027 allows.
