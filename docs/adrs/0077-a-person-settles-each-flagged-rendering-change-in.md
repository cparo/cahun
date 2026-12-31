# ADR-0077 — A person settles each flagged rendering change in one of four ways

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #41
- **Architecture:** [Flagged changes](../architecture/baselines.md#flagged-changes)

## Context

[ADR-0057](0057-each-edit-has-a-version-that-goes-up-when-its.md) sends output outside the tolerances to a person, and gives an
accepted change a new version and baseline. With thresholds that start at 0
([ADR-0075](0075-rendered-output-is-compared-with-baselines-by.md)), many flagged changes will be invisible and need no new version.

## Decision

- For each flagged baseline, a person rejects the change, or accepts it with a new threshold, a new baseline, or both.
- Once an edit version is released, a new baseline always means a new version, and a raised threshold alone keeps the version. A
  change judged imperceptible is therefore accepted by raising the threshold.
- Before the first release, any outcome may be used without a new version.
- Once the comparison exists, an agent asks about a rendering change only if it is flagged. This replaces the approval rule of
  [ADR-0020](0020-agents-also-ask-before-changing-rendered-output.md) from then on.
- A flagged change to processing without a version comes to a person case by case. The release notes list it if it is visible.
- A pull request declares every changed baseline and threshold, and `cargo xtask pr-check` enforces that.

## Alternatives considered

- **A new version for every accepted change**: old code would pile up for differences nobody can see.
- **A new baseline without a new version**: small changes could add up unnoticed.
- **An agent also asking when it expects a visible change that was not flagged**: the developer chose to rely on the comparison alone.
- **Versions for color conversion and the other steps without one**: more to store in presets and projects, for rare changes.

## Consequences

- The comparison is only as good as its test images, since an unflagged change is not raised with anyone before the pull request.
- An accepted change to processing without a version alters how existing presets and projects look, with no way back.
- `pr-check` proves only that a change was declared. The person reviewing the pull request remains the safeguard.
- The approval rule in CLAUDE.md and its copies change when the comparison is built (#8).
