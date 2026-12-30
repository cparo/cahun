# ADR-0070 — The 100 ms rule allows an approximate preview and exempts noise reduction

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #39
- **Architecture:** [Rules every change must respect](../architecture/constraints.md#rules-every-change-must-respect)

## Context

[ADR-0019](0019-six-domain-constraints-govern-every-change.md) required the preview to update within 100 ms of moving any control,
as a guess to aim at, and named no machine. Noise reduction cannot meet it (about 360 ms on its own, on an M4 Pro), and
the developer accepts slower updates for an edit early in a long chain.

## Decision

- The rule covers a preview that may be approximate and at a lower resolution until the control is released.
- It is tested on one reference machine, an Apple M4 Pro, for each control, with the starting chain plus sharpening.
- The noise reduction amount is exempt, and so is an edit followed by a long chain. Both still update as often as
  they can. White balance is not exempt.
- That the window never freezes has no exemption.

## Alternatives considered

- **Keeping the rule for every control** — noise reduction would need a different method, or would have to go.
- **Exempting the whole sensor stage** — not needed, since
  [white balance has a shortcut](0069-white-balance-is-previewed-by-re-tinting-and-noise.md).
- **Promising 100 ms on every Mac** — only the developer's can be measured.

## Consequences

- "Long" has no number. Only the benchmark's chain is certain to be covered.
- Sharpening has not been measured, so nothing yet shows that the target can be met.
- Slower Macs get a coarser preview while a control moves, and no promise.
