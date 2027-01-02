# ADR-0035 — The first image is linear sRGB with limited highlights and the recorded exposure bias

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2026-12-28
- **Issue:** #21
- **Architecture:** [Sensor stage](../architecture/sensor-stage.md#sensor-stage)

## Context

Turning sensor values into an image that can be compared with the camera's JPEG (#21) needs choices that no
record covers. The raw file does not state its white level. In the five sample files:

- Red, green and blue pixels in a blown highlight all pile up at exactly 16382, and no value is higher.
- Each file records a "raw exposure bias" of -1.72 stops. Midtones in the JPEGs are 1.5 to 2.1 stops
  brighter than the sensor values make them.

## Decision

- The X-E3's white level is 16382.
- After demosaicing, each camera color is limited to the level at which green is full.
- The image is then converted to linear sRGB and brightened by the recorded exposure bias. Values below 0
  and above 1 are kept, and limited only when a file is written.
- The missing colors are averaged from pixels inside the crop only.

## Alternatives considered

- **Not limiting highlights** — white balance lifts red and blue above green where all three are full, so
  blown highlights would turn magenta. Rebuilding them is highlight recovery, which needs patent research.
- **Limiting before demosaicing** — loses detail that the averages can still use, and departs from the
  design that the patent evidence describes.
- **Leaving out the exposure bias** — images would be over 1.5 stops too dark to compare.
- **A wider working color space** — may suit editing better, but nothing depends on it yet. Values outside
  sRGB are kept as numbers below 0 or above 1, so no color is lost by the conversion itself.
- **Using sensor pixels outside the crop at the borders** — some are not lit, and which ones is not recorded
  in a form we understand.

## Consequences

- Without a tone curve, highlights turn white up to 1.72 stops sooner in the exported file than on the
  sensor. The values are still there for a tone curve to use.
- Red or blue detail brighter than full green is lost until there is highlight recovery.
- The working color space can still change until a release fixes how edits render.
- The white level rests on one photo with blown highlights, taken at ISO 400.
