# ADR-0104 — One step of tint is 1/3000 in CIE 1960 uv

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #44
- **Architecture:** [White balance](../architecture/sensor-stage.md#white-balance)

## Context

[ADR-0046](0046-white-balance-is-a-temperature-and-a-tint-that.md) gives tint a range of -100 to +100, and leaves open how much
color one step stands for. Without that, the same preset could mean different colors in two builds.

Adobe's DNG SDK 1.4 (`dng_temperature.cpp`, read 2027-01-01) measures tint in CIE 1960 uv coordinates, with a scale of 3000
to 1. Tint there is the distance from the curve of blackbody colors, along the line of equal correlated temperature.

## Decision

- One step of tint is 1/3000 in CIE 1960 uv, measured from the blackbody curve at right angles to it. The range of ±100 is
  therefore about ±0.033.
- A positive tint is for light that is greener than a blackbody, so it shifts the picture toward magenta. A negative tint does the
  opposite.

## Alternatives considered

- **A scale of Cahun's own**: nothing would be gained, and the numbers would mean something else than in other programs.
- **Distance from the daylight curve**: gives midday light a tint of 0, but the daylight curve is not defined below 4000 K, where
  the developer's indoor photos lie.

## Consequences

- The numbers should feel familiar to people who know Adobe's programs. They will not match exactly, since each program has its
  own color matrix for the camera.
- Daylight has a tint of its own: a standard light of about 6500 K (D65) has a tint of about +10.
- No code is taken from the SDK.
