# ADR-0106 — Sharpening settings start from the prototype's ranges and defaults

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #44
- **Architecture:** [Sharpening](../architecture/editing.md#sharpening)

## Context

[ADR-0038](0038-sharpening-uses-trous-wavelets-on-luminance-only.md) gives sharpening four settings, and leaves their ranges and
defaults to the spec. The developer judged the design with a prototype, whose ranges and starting values are the only ones tried
on real photos.

## Decision

| Setting | Range | Default |
|---|---|---|
| Amount | 0 to 8 | 1.75 |
| Detail size | 0 to 3 | 0.5 |
| Noise threshold | 0 to 8 | 2 |
| Detail limit | 0.5 to 20 | 8 |

- Detail size is the scale at which the bell curve peaks: 0 is the finest of the five scales, and each step of 1 doubles the size.
- The threshold and the limit are in hundredths of Oklab lightness at the finest scale.

## Alternatives considered

- **Percentages**: familiar, but they would hide that the threshold and the limit are amounts of lightness.
- **An amount of 0 by default**: a newly added edit would change nothing, and the user would have to guess where to begin.
- **Waiting for more photos**: nothing is released, so the defaults can still change after the check by eye.

## Consequences

- Adding sharpening changes the photo at once, unlike exposure or a new tone curve.
- The defaults were found on indoor photos, with luminance instead of Oklab lightness and with the averaging demosaicing. They
  are checked by eye when sharpening is built, and may need adjusting then.
- After the first release, a narrower range is a breaking change
  ([ADR-0024](0024-each-edit-setting-s-range-and-default-is-defined.md)).
