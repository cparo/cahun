# ADR-0102 — Cahun may include the hot pixel fix, with the detail check first and noise taken from neighbors

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #91
- **Architecture:** [Hot pixels](../architecture/sensor-stage.md#hot-pixels)

## Context

[ADR-0091](0091-hot-pixels-are-found-in-each-photo-and-fixed.md) designed the hot pixel fix and left it waiting for patent
research. The [research](../research/hot-pixel-patents.md) found one US patent in force that reads on the design, and others that
are unclear:

- **US 9,077,873 (STMicroelectronics, to 2033-04)** reads on it, in claims 18 and 20: a pixel is first judged defective, then
  found correct because it forms a peak of its surroundings. That is the detection followed by the check on touching pixels.
- **Unclear:** US 10,417,747 (Varex), US 12,244,979 (Texas Instruments), US 12,776,013 (Teledyne FLIR) and EP 4,241,438 (Goodix).
  US 8,953,882 (Apple) is about measuring noise, which [ADR-0101](0101-noise-reduction-stays-approved-with-noise-measured.md)
  settled.

A throwaway trial on 13 of the developer's X-E3 photos compared changes to the detector. Each cell is the number of pixels
flagged, then how many of them are also bright in the lens-cap frame at the same ISO:

| Detector | ISO 200 (1 photo) | ISO 400 (8) | ISO 3200 (3) | ISO 12800 (1) |
|---|---|---|---|---|
| ADR-0091, noise at the candidate's own value | 19 / 11 | 228 / 217 | 119 / 67 | 41 / 14 |
| Noise from neighbors, other colors only, 4 times the noise | 27 / 13 | 317 / 237 | 601 / 159 | 217 / 32 |
| The same, 6 times the noise | 17 / 11 | 231 / 213 | 272 / 113 | 81 / 22 |
| The same, 8 times the noise | 15 / 10 | 201 / 194 | 158 / 76 | 47 / 15 |
| No check on touching pixels, 4 times the noise | 5,545 / 17 | 1,055 / 278 | 1,740 / 252 | 647 / 49 |

With no noise level at all, 93 to 45,002 pixels were flagged per photo.

## Decision

Cahun may include the hot pixel fix of ADR-0091, with these changes:

- The check on touching pixels runs first. A pixel that fails it is never tested for being hot (STMicroelectronics).
- That check looks only at touching pixels of another color (Goodix).
- The expected noise is that of the brightest neighbor of the same color, never of the candidate pixel (Varex).
- One rule, one noise curve and one window serve all colors, with no stored pattern of places for each color (Texas Instruments).
- The median leaves out the hot pixel, and a replacement never comes from a gradient (Teledyne FLIR).
- The noise multiple starts at about 8 instead of 4, and is tuned when the step is built.
- When the photo's noise cannot be measured, the step is skipped with a visible warning, and the image is still made.

The developer accepts the patent uncertainty that remains, without legal advice, on one condition: the pending US application
related to the Goodix patent is read again before the first release that includes the fix (#95).

## Alternatives considered

- **Legal advice before the release**: the only way to a firmer answer on STMicroelectronics, but the developer accepts the risk.
- **Leaving out the check on touching pixels**: clears that patent, but takes detail for defects, as the trial shows. A stricter
  test does not replace it: at 3 times the brightest neighbor plus 10 times the noise, the ISO 200 photo still had 94 pixels
  flagged, 3 of them confirmed.
- **Leaving the fix out of the initial release**: the dots are visible at 100% in everyday photos.
- **Keeping 4 times the noise**: with noise from the neighbors, it flags about five times as many pixels at high ISO as before.
- **Without a noise level, using only the factor or a fixed level**: the factor alone flags far too many pixels, and a fixed level
  is wrong at most ISO settings.

## Consequences

- This is not a finding that the fix is free of patents, and none of it is legal advice. Running the check first gives the same
  output as running it second, so whether the order is enough is a legal question.
- The candidate search is unfinished, and 24 of the 55 "Does not read" verdicts rest on paraphrased claims.
- The trial counted pixels and compared no finished images. A flagged pixel that is not confirmed is not always a mistake. Its
  first row has 41 pixels at ISO 12800, where ADR-0091 reports 528; the difference was not traced.
- The step can now be built. A person checks its thresholds on real photos at 100%, as ADR-0091 says.
- Undoing any of these changes, a test for dark pixels, a second test for hot pairs, stored positions, or a noise level from ISO
  or gain each needs a new decision.
