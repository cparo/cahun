# ADR-0056 — A preset is applied with an option of the develop command

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #42
- **Architecture:** [Preset file format](../architecture/presets.md#preset-file-format)

## Context

The brief promises that a preset can be applied from the command line without a window. `cahun develop` already turns a raw file
into an image. Presets can hold edits that wait for the user ([ADR-0026](0026-presets-keep-global-edits-whole-and-positioned.md)), which the command line leaves out.

## Decision

- `cahun develop --preset PRESET FILE OUTPUT` applies one preset. Without the option, `develop` uses the starting chain.
- Each edit left out because it needs the user is named on standard error, one line each. The image is still created, and the
  command succeeds.

## Alternatives considered

- **A separate `cahun apply`**: would do the same work as `develop` under a second name.
- **Several presets in one run**: the order and overlap of their sensor stage settings would need rules, with no known need.
- **A failing exit code when an edit is skipped**: any preset with a fixed crop ratio would be awkward in scripts.

## Consequences

- A script that must know whether edits were skipped has to read standard error.
