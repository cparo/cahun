# ADR-0101 — Noise reduction stays approved, with noise measured from spread, no cutoff and no use of ISO

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #92
- **Architecture:** [Noise reduction](../architecture/sensor-stage.md#noise-reduction)

## Context

[ADR-0042](0042-cahun-may-include-same-color-noise-reduction-with.md) approved noise reduction with an open question on
one patent. The [research for the hot pixel fix](../research/hot-pixel-patents.md) then found three more that bear on it:

- **US 8,953,882 (Apple, to 2033-04)**, unclear on claim 32: a curve of noise against brightness, from the standard
  deviation of gradients in flat areas of one frame. The prototype measured noise from differences between neighboring
  green pixels.
- **US 10,417,747 (Varex, to 2038-02)**, unclear: a range based on a pixel's value and on a noise value taken from it. The
  prototype gave no weight to neighbors more than about 7 times the noise away.
- **US 7,929,798 (Micron, to 2027-09)**: ADR-0042 stayed clear of it by reading only original sensor values. That no longer
  holds, because hot pixels are replaced first
  ([ADR-0091](0091-hot-pixels-are-found-in-each-photo-and-fixed.md)). What still keeps the design out of claims 1, 5 and 9 is
  their threshold, set from the gain. Claims 3, 7 and 11 also need the filter to reuse its own output.

A throwaway trial on 13 of the developer's ordinary X-E3 photos compared ways to measure noise without differences. Each
figure is the noise level against the prototype's:

| Measured from | 4 photos at ISO 3200 and 12800 | 9 photos at ISO 200 and 400 |
|---|---|---|
| Spread over each 48x48 area | 4 to 22% higher | 4 to 27% higher |
| Spread around the mean of each 2x2 green block | 1 to 6% higher | 0 to 13% higher |

## Decision

Noise reduction stays approved for Cahun, with these changes to ADR-0042:

- Noise is measured from the spread of values around the mean of each 2x2 block of green pixels, never from differences
  between pixels. The hot pixel fix uses the same measurement.
- Weights fade smoothly with the difference in value. No set difference cuts them to 0.
- The noise level never comes from ISO or gain, not even as a fallback.
- When a photo's noise cannot be measured, noise reduction is skipped with a visible warning, and the image is still made.

The developer accepts the patent uncertainty that remains, without legal advice.

## Alternatives considered

- **Keeping the differences between pixels**: slightly more accurate, but leaves the Apple question as it was.
- **The spread over a whole area**: counts smooth shading as noise, as the trial shows.
- **A noise level from nearby pixels, against Varex**: brings back the Micron (US 8,160,381) and Olympus questions that
  ADR-0042 closed.
- **When noise cannot be measured, failing or using a fixed level**: failing stops a batch over one odd photo, and a fixed
  level is wrong at most ISO settings.
- **Legal advice first**: the only way to a firmer answer, but the developer accepts the uncertainty.
- **Leaving noise reduction out of the initial release**: high-ISO photos could then not be finished in Cahun.

## Consequences

- This is not a finding that the method is free of patents, and none of it is legal advice. Broad readings stay possible: of
  "gradients" and "range", and of a gain-based threshold, since measured noise rises with ISO. Samsung's US 12,225,330 stays as
  ADR-0042 left it. The candidate search is unfinished.
- Noise reduction is slightly stronger at the same amount, by the figures above. Only the noise level was compared, not
  finished images; #55 checks the defaults on more photos.
- Dropping the cutoff should move a value by at most about 5% of its noise. This was calculated, not tried.
- Whether Cahun may include the hot pixel fix, and what it does when noise cannot be measured, is left to #91.
- Measuring noise from differences, a cutoff on the weights, or a noise level from ISO or gain each needs a new decision.
