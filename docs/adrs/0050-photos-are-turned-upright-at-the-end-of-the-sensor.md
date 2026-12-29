# ADR-0050 — Photos are turned upright at the end of the sensor stage

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #36
- **Architecture:** [Orientation](../architecture/compose.md#orientation)

## Context

A photo taken with the camera on its side is stored lying down, with an orientation code. `cahun develop` ignores the
code today. The developer's X-E3 files record code 6 for a photo that needs a quarter turn clockwise. The other
direction has not been photographed; EXIF gives it code 8.

## Decision

- The sensor stage ends by turning the photo upright, by whole quarter turns, in the window and on the command line.
- The turn is not an edit, and presets do not hold it.
- When the camera records the wrong orientation, the user corrects it with the compose edit
  ([ADR-0051](0051-cropping-and-straightening-are-one-edit-compose.md)).

## Alternatives considered

- **A visible edit in the chain**: every portrait photo would carry one more entry, and applying a preset would remove it.
- **Leaving it to the user**: tedious, and the command line could not do it at all.

## Consequences

- The camera's aspect ratio is recorded for the photo as it was stored: a portrait photo at 16:9 still says 9 high by 16
  wide. It must be turned along with the photo.
- `cahun develop` will give portrait photos a different width and height than it does now.
- The raw file's orientation code must not be copied to an exported file, or other software would turn it twice (#40).
