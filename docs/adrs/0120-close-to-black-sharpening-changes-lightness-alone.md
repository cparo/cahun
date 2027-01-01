# ADR-0120 — Close to black, sharpening changes lightness alone, and it never reverses a hue

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #107
- **Architecture:** [Sharpening](../architecture/editing.md#sharpening)

## Context

[ADR-0045](0045-sharpening-works-on-oklab-lightness.md) scales all three Oklab numbers by the ratio of new lightness to old, with
a gradual change to lightness alone close to 0 or below. It does not say where that change lies.

Sharpening can also take more lightness away than a pixel has, beside a strong edge. The ratio is then negative, and would turn
the color into its opposite. An edit after it that lifts black could make that visible.

## Decision

- Color does not follow up to a lightness of 0.03 before sharpening, and follows in full from 0.09, with the same smooth rise as the
  [tone curve](0113-close-to-black-a-tone-curve-changes-lightness.md). Both edits share the code.
- Where the new lightness is 0 or below, the ratio for color counts as 0. Lightness itself is not limited.
- The image is mirrored at the centers of its outermost pixels, which are not repeated.
- All of this is part of version 1 of the edit, not settings.

## Alternatives considered

- **Other limits than the tone curve's**: no evidence for any, and the reason is the same: color that dark comes mostly from noise.
- **The negative ratio as it is**: exactly the same as scaling linear red, green and blue together, but that light would be negative,
  and the hue would be reversed.
- **Limiting lightness to 0**: would lose values in the middle of the chain, against "full precision until export".
- **Repeating the outermost pixels when mirroring**: as good, but one choice is needed for results to stay the same.

## Consequences

- From 0.09 up, hue and the proportions of linear red, green and blue stay exactly as they were, unless lightness falls to 0 or below.
- Changing where color fades perceptibly needs a new version of both the tone curve and sharpening, or separate numbers.
- The numbers come from the tone curve's prototype. They were not tried separately for sharpening.
