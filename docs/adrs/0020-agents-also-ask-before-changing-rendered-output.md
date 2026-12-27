# ADR-0020 — Agents also ask before changing rendered output, relaxing a constraint or adding a photo

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Agent approval gates](../architecture/tooling.md#agent-approval-gates)

## Context

The template's list of actions that need a person's approval fits Cahun, with one conflict and three
gaps. It allowed vendor-specific code only in platform crates, which would have kept Fujifilm's file
format out of `raw_import`. It did not cover a change to how an existing edit looks, a change that
relaxes a domain constraint, or a photo added to this public repository.

## Decision

- The boundary for specific code depends on what it is specific to. Code for an operating system or the
  hardware Cahun runs on goes in the platform crates. Code for an input format of the device or software
  family that produced a file goes in the I/O crate that reads it.
- An agent also asks before it:
  - changes how a released version renders an edit;
  - relaxes a domain constraint;
  - adds a real photo to the repository.
- The first of these is meant to narrow. Once new output is compared with baselines by PSNR and SSIM
  (#8), a person is asked only when a result is outside tolerance and either close enough that it may be
  acceptable, or a change that was meant to be visible.

## Alternatives considered

- **All vendor-specific code in platform crates** — a file format is read the same way on every
  system, so it has no reason to be tied to one.
- **Always asking about rendered output** — safe, but a person would be asked about differences nobody
  can see.
- **Not asking until baselines exist** — a change could alter every photo made with a saved preset
  without anyone noticing.

## Consequences

- An algorithm for a sensor's color filter layout, such as X-Trans, belongs in `editor_core` and is told
  the layout. It must not depend on the camera's make.
- Changing the approval rule once baselines exist needs a new ADR.
- Test photos wait for a person's review, helped by the metadata display of
  [ADR-0021](0021-raw-import-reads-and-displays-metadata-from-the.md).
