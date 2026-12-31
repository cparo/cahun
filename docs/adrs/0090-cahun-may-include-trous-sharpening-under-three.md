# ADR-0090 — Cahun may include à trous sharpening under three rules, with patent questions left open

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #49
- **Architecture:** [Sharpening](../architecture/editing.md#sharpening)

## Context

[ADR-0038](0038-sharpening-uses-trous-wavelets-on-luminance-only.md) and
[ADR-0045](0045-sharpening-works-on-oklab-lightness.md) chose the design, but it must not be built until a person
approves its patent risk. The [evidence](../research/sharpening-design-patents.md) compared it with 62 patents in force
and one pending application. None plainly reads on it. Five are unclear:

- **US 9,299,130 (Tufts, to 2034-05)**, claim 1: splitting an image into "grayscale representations", processing each
  and "fusing" them. Read broadly, it covers most sharpening by scales, so no small change avoids it.
- **US 9,031,319 (Apple, to 2033-03)**, claim 1: "lookup tables" that do much what the noise threshold and detail limit
  do. The design computes them with a formula.
- **US 8,712,151 (Intuitive Surgical, to 2032-04)**, **JP 5599520 (Japan Science and Technology Agency, to 2033-05)**, whose
  claims could not be obtained, and the application **US 2024/0212148 (Stryker)**: each leans toward not reading.

## Decision

Cahun may include this sharpening. The developer accepts the remaining patent uncertainty, under three rules:

1. The noise threshold and the detail limit are applied by a formula at each pixel, never through a stored table of
   results, even for speed.
2. The noise threshold comes only from the user's setting and fixed numbers, never from noise measured in the photo or
   from the noise reduction step.
3. The reduced image of the quick preview is never compared or combined with the full-size image to sharpen it.

Changing any of the three needs a new look at the evidence and a person's approval.

## Alternatives considered

- **Legal advice first**: the only way to a firmer answer, but the developer accepts the uncertainty.
- **Unsharp mask**: needs no patent research, but looked good over a narrower range of settings, and larger detail
  would need a second tool.
- **No sharpening in the initial release**: photos would need another program to be finished.

## Consequences

- This is not a finding that the design is free of patents, and none of it is legal advice. The candidate search is
  unfinished, and new candidates were still turning up. US 9,292,910, possibly related to the Japanese patent, was
  not read.
- Rule 1 rules out a common way to speed up the step. The fixed factors for the five scales are allowed, since they do
  not depend on the detail.
- Rule 2 rules out setting the threshold automatically from a photo's noise.
- The evidence lists other changes that would need a new look, such as downsampling, a threshold that follows
  brightness, edge detection and sharpening color.
- The Stryker claims can still change, and would need reading again if granted.
- GIMP's "Wavelet sharpen" plug-in (2008) is close to this design and is under the GPL. No code may be taken from it.
