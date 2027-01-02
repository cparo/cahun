# ADR-0042 — Cahun may include same-color noise reduction, with the noise level set by each pixel's own value

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #57
- **Architecture:** [Noise reduction](../architecture/sensor-stage.md#noise-reduction)

## Context

[ADR-0041](0041-noise-reduction-averages-nearby-sensor-values-of.md) chose the method, but it must not be built
until a person approves its patent risk. It does not say how the noise level at a pixel is found. The prototype
took it from a smoothed average of the same color around the pixel.

The [evidence](../research/noise-reduction-design-patents.md) compared that design with 54 patents in force.
None clearly reads on it. Three are unclear, each leaning toward not reading:

- **US 8,160,381 (Micron, to 2029-12)** and **US 8,184,181 (Olympus, to 2028-12)**, both only through the smoothed
  average.
- **US 12,225,330 (Samsung, to 2041-11)**, claim 18: averages of a window's pixels "color by color".

The developer then compared the smoothed average with the pixel's own value on the same five photos:

- The own value looked slightly better. Its visible difference was that single bright red, green or blue pixels
  in the shadows are more muted. Shadows are slightly deeper, which looked fine either way.
- Measured, the noise left was within 2 percentage points at the six places compared, and 1 to 10 points higher
  in the darkest part of the photos at ISO 3200 and 12800. In dark tweed, shadows were about 6% darker.

## Decision

- The noise level at a pixel comes from **that pixel's own value**, with a negative value counted as 0. No average
  of its surroundings sets it. The rest of ADR-0041 stands.
- Cahun may include this design. The developer accepts the remaining patent uncertainty, in the view that
  Samsung's claim means averages of the several colors around a pixel. This design only averages a pixel's own
  color.
- The filter reads only the original sensor values, never values it has already changed. US 7,929,798 (Micron, to
  2027-09) claims the latter.

## Alternatives considered

- **The smoothed average**: slightly less noise near black, but leaves the Micron and Olympus questions open,
  and it looked slightly worse.
- **Legal advice first**: the only way to a firmer answer, but the developer accepts the uncertainty.
- **Waiting for the patents to expire**: the last ends in 2041.
- **Leaving noise reduction out of the initial release**: high-ISO photos could then not be finished in Cahun.

## Consequences

- This is not a finding that the method is free of patents, and none of it is legal advice. The candidate search
  is unfinished, and new candidates were still turning up. Other Olympus filings of 2004 to 2008 are the best lead.
- The broad reading of Samsung's claim would cover any same-color averaging, so no small change avoids it.
- US 6,625,325 (Kodak, 1998, expired) describes most of this design, the pixel's own value included.
- Averages of other colors, comparing patches, a second pass, blending with the original, sharpening in this
  step, or a smoothed noise level each need a new look at the evidence.
- The radius of 5 and the strength of 2.5 were kept. Checking them on more photos (#55) includes how dark the
  shadows become and the noise near black.
