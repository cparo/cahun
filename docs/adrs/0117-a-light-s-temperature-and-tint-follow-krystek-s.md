# ADR-0117 — A light's temperature and tint follow Krystek's blackbody formula

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #103
- **Architecture:** [White balance](../architecture/sensor-stage.md#white-balance)

## Context

[ADR-0104](0104-one-step-of-tint-is-1-3000-in-cie-1960-uv.md) measures tint from the blackbody curve in CIE 1960 uv, but does not say how
the curve is calculated. Every build must get the same numbers, or a preset would change meaning. Two more questions came up:

- At low temperatures a strong green tint leaves the range of real colors. At 2000 K that happens above a tint of about +32. Above
  about +60 the X-E3's matrix gives a negative blue, so no levels can make that color neutral.
- Every setting needs a default ([ADR-0054](0054-a-preset-lists-the-sensor-stage-settings-and-then.md)), so a preset that sets only a tint
  needs a temperature.

## Decision

- The curve is the formula from M. Krystek, "An algorithm to calculate correlated colour temperature", Color Research & Application 10(1),
  1985, pages 38-40. Levels are turned into a temperature by halving the range until the nearest place on the curve is found.
- Shown temperatures stop at 1000 and 40,000 K. Light beyond them is shown as the nearer of the two.
- When levels are made from a temperature and tint, no level is more than 100 times another.
- In a preset that sets only one of the two, the temperature is 5500 K, about midday daylight, or the tint is 0.

## Alternatives considered

- **Planck's law with the CIE's color matching functions** — exact at every temperature, but needs a table of hundreds of numbers, and an
  exponential whose last digits can differ between systems.
- **Robertson's table of 31 temperatures** (1968) — long established, but needs interpolation, which leaves small corners in the curve.
- **Refusing tints that no light has** — the allowed tint would depend on the temperature and the camera, so a preset could be right for
  one photo and a mistake for another.
- **Requiring a temperature in a preset** — clear, but an exception to the rule that settings can be left out.

## Consequences

- Against Planck's law in steps of 1 nm, each coordinate is within 0.00011 from 1000 to 15,000 K, a third of a step of tint. D65 gives
  6507 K and a tint of +9.8.
- Above 15,000 K, which can only be shown, the formula drifts: a true 25,000 K is shown as about 23,800 K.
- With the X-E3's matrix, the limit of 100 is reached only below 2700 K with a tint above +50. There, the levels no longer give back
  the same temperature and tint, and blue is extremely noisy.
- The standard levels in the X-E3's files give 2942 K and 6408 K, which agrees with [ADR-0046](0046-white-balance-is-a-temperature-and-a-tint-that.md).
