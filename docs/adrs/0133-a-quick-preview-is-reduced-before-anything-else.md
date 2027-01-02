# ADR-0133 — A quick preview is reduced before anything else and sharpening's scales are matched to it

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #115
- **Architecture:** [Shortcuts in the quick preview](../architecture/preview.md#shortcuts-in-the-quick-preview)

## Context

[ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md) has the chain run on reduced images while a control moves, and
[ADR-0069](0069-white-balance-is-previewed-by-re-tinting-and-noise.md) has sharpening leave out the scales that they cannot hold.
Neither says which scales those are, or where highlights are limited and colors fitted to sRGB. For the exact preview,
[ADR-0124](0124-the-window-fits-a-photo-to-srgb-first-and-then.md) fits first and reduces then. Sharpening's patent condition
([ADR-0090](0090-cahun-may-include-trous-sharpening-under-three.md)) forbids combining a reduced image with the full-size one.

## Decision

- A quick preview reduces the sensor stage's image first. The edits, and last the fit to sRGB, work on reduced pixels. For a new white
  balance the kept camera colors are reduced, and then re-tinted, limited and turned.
- Each scale of sharpening keeps its strength, threshold and limit. Only the distance over which it smooths is divided by
  the reduction, and rounded to whole pixels. A scale is left out if that distance is less than 0.75 pixels.
- Sharpening gets the reduced image and that one number, and nothing else of the full-size image.
- A quick preview has a type that the export functions do not take.

## Alternatives considered

- **Fitting to sRGB at full size in the quick preview too**: closer at bright highlights, but that is the slowest part of
  the exact preview, 30 to 300 ms at full size.
- **Limits of 0.5 or 1 pixel for a scale**: compared on real photos at widths from 1200 to 4400 pixels. The differences were negligible.
- **Thresholds adapted to the reduced image's weaker noise**: perhaps closer, but the patent condition wants fixed numbers.
- **Fitting to sRGB less precisely**: saves about 9 ms at most, which is not needed.

## Consequences

- The picture can change a little when a control is let go. On four real photos shown 2400 x 1600 pixels large, in the 256 steps of an
  encoded color, half of the values differed by less than 1 and 95% by less than 3, without a visible cast. In the worst photo, with
  strong colors under warm light, blue was 0.9 lower on average, and 1.5 at one stop more exposure; 1.2% and 4.1% of
  the pixels were off by more than 10. Single pixels at tiny highlights can be far off.
- After a white balance change, 95% of the values differed by less than 7.
- To keep the exact preview within a second, finding how much chroma fits sRGB now starts with Newton's method. It gives the same bits
  as before, which was checked on four photos with six white balances each.
- The note that suggests judging sharpening at 100% comes with sharpening's controls.
