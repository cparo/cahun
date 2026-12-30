# ADR-0057 — Each edit has a version that goes up when its output changes beyond tolerance

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #42
- **Architecture:** [Edit chain](../architecture/editing.md#edit-chain)

## Context

A preset or project saved today should look the same in later versions of Cahun, yet the code behind an edit has to be free to
improve. [ADR-0020](0020-agents-also-ask-before-changing-rendered-output.md) asks for a person's approval of every rendering change until output is compared with baselines (#8).

## Decision

- Each edit, noise reduction and demosaicing has a version number, stored in presets and projects.
- The version goes up when a perceptible change in output is intended, or is accepted after being flagged. A change in how it
  works that alters nothing perceptible keeps the version.
- Once baselines exist, output within the tolerances agreed with the developer counts as imperceptible, and needs no review.
  Output outside them goes to a person. If the person accepts it, the edit gets a new version and a new baseline.
- Until then, a person compares finished images at 100% zoom, and decides on any change beyond rounding error.
- A version's perceptible output never changes in place, even to fix a bug: the fix is a new version.

## Alternatives considered

- **One version for the whole file**: tidier, but a single edit could not move to its new version.
- **A new version for every change in output**: old code would pile up for differences nobody can see.
- **A person reviewing every change, even with baselines**: slow, and less consistent than agreed measurements.
- **Fixing bugs in place**: old presets would silently look different.

## Consequences

- An agent may accept a change by itself only where the agreed comparison passes. The tolerances and baselines are left to #41
  and #8.
- A baseline belongs to a version, so small changes cannot add up unnoticed.
- Released versions are kept in the code until they are removed under [ADR-0058](0058-a-released-edit-setting-or-version-may-be-removed.md).
- Until the first release, output may change without a new version.
