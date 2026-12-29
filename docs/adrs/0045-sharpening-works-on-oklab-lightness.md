# ADR-0045 — Sharpening works on Oklab lightness

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #32
- **Architecture:** [Sharpening](../architecture/editing.md#sharpening)

## Context

[ADR-0038](0038-sharpening-uses-trous-wavelets-on-luminance-only.md) sharpens the cube root of linear luminance.
It rejected Oklab lightness because that meant converting all three channels to change one. Images in the edit
chain are now stored as Oklab ([ADR-0043](0043-edits-work-in-oklab-and-light-is-mixed-in-linear.md)), so lightness
is already there, and luminance is what would need a conversion.

The two are equal for grays and differ somewhat for strong colors: 0.63 against 0.60 for sRGB red, and 0.45
against 0.42 for blue.

## Decision

- Sharpening works on Oklab lightness.
- All three Oklab numbers are then scaled by the ratio of the new lightness to the old, with a gradual change to
  altering lightness alone where it is close to 0 or below.
- This replaces only the channel in ADR-0038 and how the change is applied. Its transform, noise threshold,
  detail limit and settings stand.

## Alternatives considered

- **Keeping the cube root of linear luminance**: needs an extra conversion, for a result that should be very close.
- **Changing lightness alone everywhere**: no longer scales red, green and blue together, so the strength of
  colors relative to their lightness would change at sharpened edges.

## Consequences

- Scaling the three Oklab numbers together is exactly the same as scaling linear red, green and blue together, so
  colors behave as in ADR-0038 away from black.
- The prototype photos were judged with luminance. This version has not been compared on them, so it needs a check
  by eye once built, above all in strong colors.
- The patent check (#48) must cover this version. Sharpening still must not be built until a person approves its
  patent risk (#49).
