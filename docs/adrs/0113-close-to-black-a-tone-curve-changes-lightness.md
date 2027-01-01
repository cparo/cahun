# ADR-0113 — Close to black, a tone curve changes lightness alone and without a jump

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #101
- **Architecture:** [Tone curve](../architecture/editing.md#tone-curve)

## Context

The [tone curve](../architecture/editing.md#tone-curve) works in stops, 3 x log2(L) for Oklab lightness L, and continues straight below
-12 stops. Zero lightness is infinitely many stops down, and noise gives pixels at and below zero in every dark photo.

- Taken literally, a dark end with the slightest rise gives black at zero, however far black was lifted just above it. Dark noise
  would become black dots on gray.
- Below zero a curve in stops has no value at all.
- [ADR-0048](0048-the-tone-curve-is-a-bezier-curve-in-stops-with-a.md) asks for a gradual change to lightness alone close to black,
  without saying where. The prototype of [ADR-0092](0092-chroma-follows-the-tone-curve-s-slope-with-patent.md) changed from lightness 0.03 to 0.09.

## Decision

- The curve is followed down to a lightness of 0.001, about 30 stops below white. Everything darker, negative values included, is
  moved by as much as 0.001 is.
- Chroma does not follow the curve up to a lightness of 0.03, and follows it in full from 0.09. Between them its share rises
  smoothly (3t^2 - 2t^3). These are the prototype's numbers.
- Both are part of version 1 of the edit, not settings.

## Alternatives considered

- **Following the curve to zero, with zero as black**: exact, but gives the black dots above.
- **Leaving lightness at or below zero alone**, as the prototype did: a jump wherever the curve lifts black.
- **Mirroring the curve for negative values**: also jumps at zero when black is lifted.
- **Continuing below 0.001 at the slope of plain lightness there**: smoother still, but the slope can be in the tens, which would
  turn faint negative noise into strongly negative light.

## Consequences

- A straight curve still changes nothing. Only light below a billionth of white is treated differently from the literal rule.
- Where a curve lifts black a lot, color there stays as weak as it was.
- At -12 to -10 stops the starting curves leave color slightly stronger for its lightness than the curve alone would. No sign of it was
  seen in one area, at 100% zoom, of an X-E3 photo at ISO 12,800. It should be looked at again with noise reduction.
