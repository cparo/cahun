# ADR-0116 — Noise is measured with a correction for chance and for detail, and weights fade close to an exponential

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #105
- **Architecture:** [Noise reduction](../architecture/sensor-stage.md#noise-reduction)

## Context

[ADR-0101](0101-noise-reduction-stays-approved-with-noise-measured.md) says what the noise is measured from, but not how the line
variance = a × signal + b follows from it, or when a photo counts as not measurable. Measured on 13 X-E3 photos of ordinary scenes
and 8 that are almost black:

- Photos with smooth areas at most brightnesses follow such a line closely, with a in proportion to the sensor's amplification.
- In five photos at ISO 200 and 400, some brightnesses had only detail. With a plain fit, noise in bright areas came out 12 to 24%
  above that of photos with the same amplification.
- In a made-up image where only one bright tone could be measured, taking that noise for the whole image gave far too much in shadows.

The step makes hundreds of millions of weights for a photo. The compiler can have the processor calculate several at once if they need
only plain arithmetic, but not if they call the standard library's exponential.

## Decision

- Areas of 48 x 48 pixels are grouped by brightness in half stops. Areas with a green value above 80% of a full pixel, or with no more
  variance than rounding to whole numbers gives, are left out, and so are groups of fewer than 40.
- Each group gives the area at the lowest tenth of variances, compared with the line found so far. Its variance is raised by a fixed 7%,
  since among equally smooth areas the lowest tenth is that much too low by chance.
- The line is fitted by relative error, four times. From the second time, a group above the line found before counts less, by the 4th
  power of how far above it is.
- Without a line that rises with the signal, the same variance is used everywhere if some areas are nearly black (10 stops below a full pixel).
  Otherwise the noise counts as not measured.
- A weight fades as (1 + x/64)^-64, where x is the square of the difference over the variance and the squared strength. It is close to exp(-x).
  It is never less than 1e-30, so that rounding cannot make it 0.

## Alternatives considered

- **A plain fit, as in the prototype** — counts detail as noise where a brightness has no smooth areas.
- **Leaving out groups far above the line** — a sudden limit, which can leave too few groups.
- **One variance for the whole photo whenever there is only one group** — far too strong in shadows if that group is bright.
- **The exponential itself, or a table of it** — expected to be slower, though neither was timed, and a table ends at a set difference, which ADR-0101 does not allow.

## Consequences

- On made-up images, the measured variance is within 10% of the truth over smooth shading, and within 15% with strong detail in most of
  the image.
- In the photos full of detail, noise in bright areas is still up to 13% too high, so the step is slightly stronger there.
- An evenly lit photo of one bright tone gets a warning and no noise reduction.
- The whole step takes 0.4 s for a 24 megapixel photo on one core of an M4 Pro.
- The numbers here are starting values. #55 checks them on more photos.
