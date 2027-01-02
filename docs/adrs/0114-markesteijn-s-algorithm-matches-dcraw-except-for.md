# ADR-0114 — Markesteijn's algorithm matches dcraw except for precision, limits, borders and blocks

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #104
- **Architecture:** [Sensor stage](../architecture/sensor-stage.md#sensor-stage)

## Context

[ADR-0030](0030-x-trans-files-are-demosaiced-with-markesteijn-s.md) asks for the algorithm as published in dcraw, written from a
description and not from existing code. The first description (E3 to E8 of the
[patent research](../research/x-trans-demosaicing-patents.md)) left out several weights and choices.

The developer decided that the method must match the published one. A separate agent therefore read dcraw 9.28 and
[described the method](../research/x-trans-demosaicing-method.md) in words and arithmetic, without code. The agent that wrote Cahun's
code opened no existing implementation, and worked from that description.

## Decision

Cahun follows the description in full for three passes, except for these differences, which its rules require:

- **Precision:** all values are 32-bit floating point, and nothing is rounded or truncated. The cube root of CIELAB is calculated to
  within 0.003%.
- **Limits:** no value is clipped, neither sensor values nor estimates nor the colors used to compare directions. Each estimate of green
  is still limited to the range of the six greens around it, which is part of the method.
- **Borders:** the outer 8 pixels are averaged, as published, but with the 5x5 average weighted by distance of ADR-0030, not with a
  plain 3x3 mean.
- **Blocks:** the result does not depend on how the image is divided. Each block reads the sensor values up to 26 pixels around it,
  which covers three passes. In dcraw, unfinished values at the edge of a tile may spread into the image. Steps that would need pixels
  outside the image use averaged colors in its outer 3 pixels.

## Alternatives considered

- **Working out the missing details from the sensor's pattern**, as the first version did: on photos reduced to a third and
  demosaiced again, it was 0.1 to 0.8 dB closer to the truth in green, and 0.2 to 1.1 dB further off in red and blue. It would also have been a departure.
- **A first difference in the smoothness check**: up to 1.2 dB better in that first version, but also a departure.
- **Rounding and clipping as published**: breaks the rules on precision and on highlights.
- **dcraw's tiles**: the result would depend on how the work is divided.

## Consequences

- The result has not been compared with dcraw's output, as no one ran it.
- On photos full of detail the result is 6 to 9 dB closer to the truth than averaging. In smooth areas with strong noise averaging is up
  to 2.5 dB closer, as it blurs the noise.
- On a diagonal edge between two strong colors, little is gained over averaging.
- The description shows the published method choosing between lines, which the claim analysis did not know. The
  [research note](../research/x-trans-demosaicing-method.md#what-this-changes-for-the-claim-analysis) lists what needs another look.
- After the claims of three patents were read again against the description, the developer confirmed on 2027-01-01 that the patent
  uncertainty accepted in ADR-0030 stays accepted, US 8,340,407 included.
