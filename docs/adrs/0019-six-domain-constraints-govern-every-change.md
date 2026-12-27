# ADR-0019 — Six domain constraints govern every change

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Rules every change must respect](../architecture/constraints.md#rules-every-change-must-respect)

## Context

Some rules of photo editing are easy for a competent Rust developer new to the field to break without
noticing: an image can look plausible and still be subtly wrong. Others follow from the
[product brief](../product/README.md): an editor that is fast, that never modifies the raw file, and
that applies presets the same way in scripts as in the window.

## Decision

Every change respects six rules: never change the original; same input, same result; keep full
precision until export; be explicit about color; don't trust input files; stay responsive. Each has a
test. The architecture section states them in full.

## Alternatives considered

- **16-bit integers for processing** — half the memory, but repeated edits lose precision and
  highlights brighter than white are cut off.
- **Results that may differ slightly with the number of threads** — allows some faster methods, but
  tests could not compare images exactly.
- **Color space noted only in comments** — less code, but nothing would catch a mistake.
- **No figure for responsiveness until it can be measured** — avoids a guess, but early designs would
  have nothing to aim at.

## Consequences

- A full X-E3 photo (about 24 megapixels, three channels) takes about 290 MB in memory at 32 bits per
  value, so the number of full-size copies matters.
- Parallel code must give the same result however the work is divided.
- Identical results are promised between the window and the command line, not between different
  operating systems or processors.
- 100 ms is a starting figure, not a measured one. A new ADR changes it if the benchmark shows it is
  wrong.
