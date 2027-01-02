# ADR-0118 — A hot pixel is above 1.5 times its brightest neighbor plus 6 times the noise

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #106
- **Architecture:** [Hot pixels](../architecture/sensor-stage.md#hot-pixels)

## Context

[ADR-0091](0091-hot-pixels-are-found-in-each-photo-and-fixed.md) and
[ADR-0102](0102-cahun-may-include-the-hot-pixel-fix-with-the.md) gave starting values for the hot pixel fix, to be settled by a person
on real photos once it was built: 1.5 times the brightest neighbor plus 8 times the noise, and a detail check at 15%.

The built step was compared at several values on 13 ordinary X-E3 photos. Another 8 nearly black frames show which pixels are hot: a
position that is hot in two or more of them counts as known. Each cell gives the total over the 9 photos at ISO 200 to 400, then over the
4 at ISO 3200 to 12,800. Each photo has 24 million pixels.

| Times the noise | Known hot pixels replaced | Plain ones caught | Others replaced, nearly black areas | Others replaced, elsewhere |
|---|---|---|---|---|
| 8 | 211, 160 | 176 of 190, 45 of 72 | 4, 58 | 7, 1 |
| 6 | 229, 221 | 179 of 190, 48 of 72 | 12, 157 | 11, 4 |
| 4 | 262, 302 | 180 of 190, 48 of 72 | 56, 573 | 19, 22 |

A plain one is at least 20 times the noise above its surroundings and at least twice as bright. The last column is where real detail may
be lost.

## Decision

- A pixel is hot above 1.5 times the brightest pixel of its color within 2 pixels plus 6 times the noise expected there.
- The detail check stays at 15%: a touching pixel of another color counts as raised when it is above the median of its color nearby by
  more than 15% of the candidate's own rise.

## Alternatives considered

- **8 times the noise**: replaces 7 fewer pixels that may be real detail, but leaves 79 more known hot pixels. About 58 of those change
  the finished image by 25 or more of 255 levels.
- **4 times the noise**: replaces 114 more known hot pixels than 6, but 26 more that may be real detail, and 460 more unconfirmed ones in
  nearly black areas.
- **A detail check at 25%**: at low ISO it replaces 11 more known hot pixels and 24 more unconfirmed ones.
- **1.25 times the brightest neighbor**: at low ISO it replaces 46 more known hot pixels and 34 more unconfirmed ones, mostly in one photo
  of twigs against the sky.

## Consequences

- A real point of light on a single pixel can be lost, at any of these values. No photo of stars was tested. The switch is the remedy.
- Many faint hot pixels stay. Of those at least 8 times the noise above their surroundings and half as bright again, 6 times the noise
  misses 196 of 421 at low ISO and 182 of 299 at high ISO.
- Most of the plain ones missed at high ISO have another hot pixel of their color close by, which ADR-0091 accepts.
- The numbers come from one camera. After a release, changing them needs a new version of the step.
