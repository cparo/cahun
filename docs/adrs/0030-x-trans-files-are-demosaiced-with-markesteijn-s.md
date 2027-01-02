# ADR-0030 — X-Trans files are demosaiced with Markesteijn's algorithm

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Sensor stage](../architecture/sensor-stage.md#sensor-stage)

## Context

X-Trans sensors need their own demosaicing method, and the patent policy
([ADR-0005](0005-expired-or-royalty-free-patents-may-be-implemented.md)) requires evidence before one is
written. The [research note](../research/x-trans-demosaicing-patents.md) lists 89 candidate patents. The
agent read the independent claims of the 14 most relevant it could obtain: 12 do not read on the design, and
two are unclear. The agent read the status of four patents on Google Patents; the rest are not checked.

- **US 8,340,407 (Cisco), listed as in force to 2031-10-28.** It claims choosing between directions by
  comparing homogeneity over a neighborhood that "includes the same pixel locations" as the interpolation
  region. A broad reading could cover the algorithm, but also seems to cover prior art the patent itself
  shows. A narrow reading does not cover it.
- **US 10,878,533 (Sony Mobile), status not checked.** It might cover limiting green to the range of its
  neighbors. dcraw published that step on 2013-06-01, before the 2016 filing.

## Decision

- `editor_core` demosaics X-Trans files with Frank Markesteijn's algorithm as published in dcraw,
  including its 2015 change against zipper artifacts.
- The code is written from a description of the method, not copied from an existing implementation.
- A distance-weighted average of same-color pixels is built first. It gives the first images, and later
  fills the image borders.
- The developer accepts the remaining patent uncertainty. This is not a finding that the method is free of
  patents.

## Alternatives considered

- **Averaging only, for now** — leaves the same decision for later, with softer detail until then.
- **Changing the algorithm to avoid both claims** (always blending two directions, no limit on green) —
  costs image quality to avoid claims that look weak against the published method.
- **Waiting for a lawyer's review** — holds up all color images for a modest risk to a project that is not
  sold.

## Consequences

- Departing from the published algorithm weakens the prior-art argument, so each departure is recorded.
- The search was not exhaustive, and three of the closest candidates (US 10,200,663, US 2018/0040108 and
  US 8,638,342) could not be read. A patent found later reopens this decision.
- The algorithm's wide public use is some practical reassurance, but not evidence that no claim applies.
- Get legal advice before Cahun is sold. None of this is legal advice.
- Dead-pixel, color-mixing and lens-blur correction each come close to a Fujifilm patent read here, and
  need their own check before they are built.
