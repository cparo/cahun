# ADR-0041 — Noise reduction averages nearby sensor values of the same color, and the amount scales the noise level

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #51
- **Architecture:** [Noise reduction](../architecture/sensor-stage.md#noise-reduction)

## Context

[ADR-0039](0039-noise-reduction-is-a-sensor-stage-step-with-one.md) settled where noise reduction runs and that it
has one amount, but not the method. Issue #51 tried same-color averaging on five of the developer's X-E3 photos
(one at ISO 400, three at 3200, one at 12800), in the local prototype that
[ADR-0040](0040-a-local-prototype-of-same-color-averaging-for.md) allows.

- Noise variance followed `a * signal + b` closely, with `a` in proportion to ISO. Red and blue mostly agreed with
  green, and noise in neighboring blocks of pixels was independent.
- At full amount, 33 to 64% of the grain and 64 to 68% of the color blotches remained in the smoothest areas.
  Strong edges in well-lit areas were kept at ISO 3200. In dark tweed they lost about a quarter of their contrast.
- The developer found the result adequate at both ISO 3200 and 12800, relative to what
  can be expected at those settings.
- Two forms of the amount, blending with the original and scaling the noise level, looked and measured much alike.
  The developer mildly preferred scaling.

## Decision

- Each sensor value becomes a weighted average of the values of its own color within 5 pixels. A value counts
  less the further away it is, and the more it differs from the center compared with the noise there.
- The noise level follows brightness. It is measured from the photo itself.
- The amount runs from 0 to 1 and scales the noise level. At 1, values are compared with 2.5 times the noise.
  At 0 the step is skipped.
- The radius of 5 and the strength of 2.5 are fixed starting values, not settings.
- This settles the design, not whether Cahun may include it. It must not be built until a person has approved
  its patent risk.

## Alternatives considered

- **Blending the result with the original** — repeats only the blend when the amount changes, but the developer
  slightly preferred scaling, and a Nikon patent (US 8,599,289) is unclear on blending.
- **Patch averaging, block matching and an extra pass for color blotches** — may keep more detail or remove more
  blotches, but a patent in force reads on each, and the simpler method was good enough.
- **Per-color wavelets** — lost the most detail on synthetic images, and a patent reads on them.
- **One noise level for the whole photo** — on synthetic images it left bright areas noisy and erased shadow detail.
- **Waiting for photos at ISO 6400** — the results on both sides of it were adequate.

## Consequences

- Changing the amount repeats the denoising as well as the demosaicing, which the preview has to allow for (#39).
  The [research](https://github.com/cparo/cahun/issues/50) measured 0.36 s for the denoising of a 24 megapixel photo.
- The lowest tenth of the amount has little effect.
- Faint texture in dark areas is softened, and some color blotches remain.
- ISO 6400, skies, foliage and skin are untested. The comparison used the averaging demosaicing. The radius and
  strength are checked again on more photos later (#55).
- US 8,160,381 (Micron) and US 12,225,330 (Samsung) are still unclear on the method.
