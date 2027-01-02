# ADR-0046 — White balance is a temperature and a tint that start as shot

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #33
- **Architecture:** [White balance](../architecture/sensor-stage.md#white-balance)

## Context

White balance belongs to the sensor stage ([ADR-0027](0027-processing-has-a-fixed-sensor-stage-before-the.md)), but how the
user sets it was open. The camera records it as levels for red, green and blue.

Worked out with the X-E3 matrix of [ADR-0034](0034-the-x-e3-s-colors-are-converted-with-dcraw-s.md):

- The levels the camera chose for the developer's five photos give 2730 to 2890 K. All were on automatic white balance.
- The two standard sets of levels in each file give 2940 K and 6410 K. If the codes stored with them mean the standard
  lights A (2856 K) and D65 (6504 K), as they do in EXIF, the matrix is within about 3%.
- Below about 2400 K at zero tint, red is amplified less than green.

## Decision

- White balance is a temperature from 2000 to 15,000 K, and a tint from -100 (green) to +100 (magenta).
- Its default is "as shot": the camera's own levels, used exactly, and shown as a temperature and tint.
- A preset stores "as shot" unless the user set numbers.
- The window has a picker that averages a small area the user clicks, and fills in the numbers that make it neutral. Only the
  numbers are kept.
- Highlights are limited at the lowest level at which any camera color is full after white balance. This replaces the
  level at which green is full in [ADR-0035](0035-the-first-image-is-linear-srgb-with-limited.md) and
  [ADR-0043](0043-edits-work-in-oklab-and-light-is-mixed-in-linear.md). The rest of those records stands.

## Alternatives considered

- **Red and blue multipliers**: exact, but hard to think in, and they mean something else on another camera.
- **A lowest temperature of 2500 K**: leaves little room below the developer's indoor photos.
- **Keeping the picked spot**: white balance would become a positioned setting, which presets and the command line leave
  out.
- **Always limiting at full green**: blown highlights would pick up a tint wherever red or blue is full first.

## Consequences

- A preset that leaves white balance alone suits photos taken in any light.
- "As shot" may lie outside the range the user can set.
- One matrix serves every light source, so the temperatures are approximate.
- Where red is amplified less than green, blown highlights are neutral but a little darker: about 0.3 stops at 2000 K.
- The size of one step of tint is not settled. It must be fixed before a release, in the spec from #44.
