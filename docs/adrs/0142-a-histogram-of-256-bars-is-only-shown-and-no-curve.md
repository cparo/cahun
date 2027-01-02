# ADR-0142 — A histogram of 256 bars is only shown and no curve comes from it

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #119
- **Architecture:** [Step pictures, histogram and wipe](../architecture/preview.md#step-pictures-histogram-and-wipe)

## Context

[ADR-0059](0059-the-window-shows-the-edit-chain-as-a-strip-of.md) puts a histogram behind the tone curve, and
[ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md) lets only the exact preview update it. Still open were its scale, and
what happens to lightness that the grid does not show: below -12 stops, above +4, and zero or negative, which has no number of stops. The
tone curve was approved on the condition that it never comes from a display or from viewing conditions
([ADR-0092](0092-chroma-follows-the-tone-curve-s-slope-with-patent.md)). A histogram beside the curve makes it tempting to go further.

## Decision

- The histogram has 256 equal bars from -12 to +4 stops, 16 to a stop. It counts every pixel of the full-size image that reaches the edit.
- Everything darker is one count, zero and negative lightness included, and everything brighter another. They are drawn as bars
  in the margins beside the grid.
- The highest of the 256 bars is as high as the grid, and heights are in proportion to the counts. The two bars beside the grid are
  cut off at that height.
- A skipped tone curve has a histogram too. Until a new exact preview is ready, the last one shows.
- The histogram may only be drawn. No curve, point or suggestion may come from it or from the photo. There is no automatic curve, and points
  do not snap to it. This is stricter than ADR-0092's condition, which stays as it is.

## Alternatives considered

- **Leaving out what is beyond the grid**: the user would not see that detail is lost there.
- **Counting it in the first and last bar**: it would look like tones at exactly -12 or +4, and a black border would flatten all the rest.
- **Counting the strip's small pictures or a reduced image**: cheaper, but averaging removes the brightest and darkest pixels.
- **Logarithmic or square-root heights**: small counts show better, but the areas no longer say how much of the photo is there.

## Consequences

- Each exact preview of a chain with a tone curve takes a little longer. The pull request of #119 has the measurements.
- An automatic tone curve needs a new decision by a person, with a new look at the patents.
