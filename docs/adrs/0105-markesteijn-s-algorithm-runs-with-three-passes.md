# ADR-0105 — Markesteijn's algorithm runs with three passes

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #44
- **Architecture:** [Sensor stage](../architecture/sensor-stage.md#sensor-stage)

## Context

[ADR-0030](0030-x-trans-files-are-demosaiced-with-markesteijn-s.md) chose Markesteijn's algorithm as published, but the published code
runs with either one pass or three. With three, later passes work out green again from the red and blue found before, and
eight directions are compared instead of four. dcraw's code, as kept in LibRaw, uses three only at its highest quality setting.

- RawTherapee's documentation calls three passes generally the best for X-Trans. It says one pass is slightly worse, visibly only
  at low ISO.
- darktable uses one pass by default, and calls three slightly better but much slower.

Cahun's own code for either has not been timed.

## Decision

- Cahun's demosaicing uses three passes, for previews and exports alike.
- The user gets no choice of passes.
- When the algorithm is built, one pass and three are both timed on a full X-E3 photo.

## Alternatives considered

- **One pass**: faster, but loses a little detail at low ISO, where detail matters most.
- **A setting**: a choice few users could judge, for a small difference.
- **One pass at high ISO**: the same photo settings would give different methods, for speed alone.

## Consequences

- Opening a photo, and changing noise reduction, takes longer. The exact preview aims for 1 second
  ([ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md)).
- If the timing shows that the preview cannot keep up, this can be reconsidered in a new ADR.
