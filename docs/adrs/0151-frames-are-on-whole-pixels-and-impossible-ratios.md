# ADR-0151 — Frames are on whole pixels, and impossible ratios are refused or ignored

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #125
- **Architecture:** [Ratios](../architecture/compose.md#ratios)

## Context

A frame of 3:2 or 16:9 rarely fits a photo in whole pixels. [Compose](../architecture/compose.md#angle) says that frames start and end on
whole pixels, but not how to round, nor which ratios make sense. The camera's ratio comes from a raw file, which nobody can trust, and a typed one
from a preset that anybody can have written. Later versions must be able to give the same frame again.

## Decision

- The largest frame of a ratio keeps one side of the image whole. The other is rounded to the nearest pixel, and is at least 1.
- It is centered. If an odd number of pixels is left over, one fewer is cut off at the left or the top.
- An area that is already one of the sizes this rounding can give for the ratio is kept whole. So a frame of 3:2 inside a frame of 3:2
  changes nothing, however often it is done.
- A ratio in a file is two whole numbers from 1 to 10,000, such as `16:9`. Neither may be more than 100 times the other. Anything else is a
  mistake.
- A camera's ratio that is missing, zero, negative or over 100 times as long as wide counts as that of the full image. The photo opens without a
  compose edit and without a warning.

## Alternatives considered

- **Rounding down**: never goes past the exact ratio, but is off by up to a whole pixel where half a pixel is possible.
- **Only sizes that have the ratio exactly**: 6020 x 4020 would become 6016 x 3384 at 16:9 instead of 6020 x 3386, which throws pixels away for an
  error that nobody can see.
- **Comparing ratios exactly to tell a cropped photo**: a sensor one pixel off 3:2 would get a compose edit that cuts one row.
- **Refusing a raw file with an impossible ratio**: the rest of the photo is intact, and only its frame is unknown.
- **Decimal numbers in typed ratios**, such as `2.35:1`: `47:20` says the same, and whole numbers need no rule for rounding.

## Consequences

- 6000 x 4000 gives 6000 x 3375 at 16:9 and 4000 x 4000 at 1:1. The camera's own 16:9 JPEG is 3376 pixels high, one more.
- The rule belongs to version 1 of the compose edit, so after a release it can only change with a new version.
- A frame that is over 100 times as long as wide cannot be asked for by ratio.
