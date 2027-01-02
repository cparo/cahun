# ADR-0119 — Both steps that compare with the noise share one measurement and one warning

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #106
- **Architecture:** [Hot pixels](../architecture/sensor-stage.md#hot-pixels)

## Context

The hot pixel fix and noise reduction both compare pixels with the photo's noise
([ADR-0101](0101-noise-reduction-stays-approved-with-noise-measured.md)), and noise reduction reads the values the fix gives. The rules
did not say whether its noise should be measured again on those. They ask for one warning when unmeasured noise leaves out both steps,
but do not say what happens when the sensor's layout does.

On 21 X-E3 photos, measuring again after the fix changed the noise level by at most 0.6%, except in one: 3.2% lower without light.

## Decision

- The noise is measured once, from the values before the hot pixel fix, and both steps use it.
- One warning names every step that was left out, whether the noise could not be measured or the sensor's layout is not covered.

## Alternatives considered

- **Measuring again after the fix**: hardly changes the result, and noise reduction would then depend on the hot pixel switch
  everywhere in the photo, not only near the pixels replaced.
- **A warning for each step**: says the same thing twice about one cause.

## Consequences

- As the hot pixel fix is on by default, a photo whose noise cannot be measured gives a warning even without a preset. So will every photo
  from a sensor that is not X-Trans, once Cahun reads any.
- A later step that compares with the noise can use the same measurement and warning.
