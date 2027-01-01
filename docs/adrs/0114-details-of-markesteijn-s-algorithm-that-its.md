# ADR-0114 — Details of Markesteijn's algorithm that its description leaves open are worked out from the sensor's pattern

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-01
- **Issue:** #104
- **Architecture:** [Sensor stage](../architecture/editing.md#sensor-stage)

## Context

[ADR-0030](0030-x-trans-files-are-demosaiced-with-markesteijn-s.md) asks for the published algorithm, written from a description
and not from existing code. The [description](../research/x-trans-demosaicing-patents.md) (E3 to E8) gives the steps, but not every
weight, nor which pixels some steps use. No source code was opened for this work, so these details **have not been compared with
the published code, and some may differ from it**.

## Decision

Every difference and mix below runs along the direction being tried.

- **First green (E4):** with green on both sides twice, the cubic through those four: 2/3 each at 1 away, -1/6 each at 2. Otherwise two
  greens, corrected by the pixel's own color, with the weights that are exact for any parabola:

  | Line | Green at 1 | Green at 2, other side | Own color |
  |---|---|---|---|
  | Row or column | 8/9 | 1/9 | 1/3 × (here - the one 2 away) |
  | Diagonal | 2/3 | 1/3 | 1/9 × (2 × here - the two 3 away) |

- **Red and blue (E5):** color differences are interpolated linearly between the nearest pixel on each side that recorded the color.
  For red at blue, and blue at red, that is always 3 away on both sides on the line with two greens on each side. Then greens in 2x2
  blocks take both colors from the nearest red or blue pixel on each side.
- **Diagonals with only green nearby** take the closest red and blue pixels evenly around the pixel instead.
- **Later passes (E6):** green is its own color plus the interpolated difference at the nearest green on each side. It is limited to
  the six surrounding greens, as in the first pass.
- **Eight directions:** the four results of the first pass and the four of the last.
- **Homogeneity (E7):** the derivative is the second difference, squared and added up over L\*, a\* and b\*. The count includes the
  pixel itself, and a derivative equal to the threshold counts.
- **Borders:** only the outer 3 pixels are averaged. The pixels inside them mix those averages where they need to.

## Alternatives considered

Measured on six photos reduced to a third, turned back into sensor values and demosaiced, compared with the reduced photo:

- **A first difference as the derivative** was up to 1.2 dB better, and at most 0.1 dB worse. The description allows either. The agent recalls, without having
  checked, that the published code uses a second difference, so a first difference might be a departure, which only a person may
  approve.
- **Dividing diagonal derivatives by the longer step** gave mixed results.
- **Asking for the missing details first** would hold up the work for choices that can be changed until the first release.
- **Averaging a wider border**, as far as any result can depend on, would leave 26 soft pixels on every side.

## Consequences

- In the same measurement the result is 5 to 8 dB closer to the truth than averaging on photos full of detail, and 1 to 2 dB on a
  smooth one. It is exact along straight gray edges in all four directions.
- In smooth areas with strong noise, averaging is up to 2.5 dB closer in red and blue, as it blurs the noise. The color noise is lower
  with this algorithm all the same.
- On a diagonal edge between two colors of similar brightness, some false color remains.
- A person who may read the published code could compare these details with it. Any change before the first release needs no new version.
- If the patent position must rest on the exact published method, that comparison is needed first.
