# ADR-0027 — Processing has a fixed sensor stage before the free edit chain

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Sensor stage](../architecture/sensor-stage.md#sensor-stage)

## Context

Some corrections work best on the sensor's own values, before demosaicing spreads each error to its
neighbors: dead pixels, sensor noise, color temperature and green cast. Most edits have no such need, and
making them all handle each camera's color filter layout would add much complexity for little gain.

## Decision

- A sensor stage of adjustable steps in a fixed order turns sensor values into RGB, ending in
  demosaicing. Only this stage knows about color filter layouts.
- The edit chain that follows works on RGB only, and its order is free.
- One method may replace several sensor steps, such as a model that denoises and demosaics together.

## Alternatives considered

- **Demosaicing first, with every correction in the chain** — simplest, but gives up quality in noise
  and dead-pixel handling.
- **Letting any edit work on sensor values** — might keep slightly more detail, but every algorithm would
  need a version for each layout.

## Consequences

- Changing a sensor setting means demosaicing again and rendering the whole chain, so the preview must
  find a cheaper way to stay within 100 ms.
- Sensor stage settings are global, so presets hold them and the command line applies them.
