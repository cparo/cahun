# ADR-0121 — Baselines are kept uncompressed in a test support crate

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #8
- **Architecture:** [Comparison with baselines](../architecture/baselines.md#comparison-with-baselines)

## Context

[ADR-0103](0103-cahun-builds-its-own-ms-ssim-for-tests-only.md) has Cahun build the comparison, for tests and developer tools
only. It does not say where the code, the baselines and the thresholds live. The tests need every edit, the sensor stage and the
export, which no crate but `cahun` may all depend on. A baseline must keep every bit, and stays in the repository for good.

Compression falls under the patent policy, and [ADR-0078](0078-projects-store-sensor-values-uncompressed.md) records that the
research into it cleared no method.

## Decision

- A crate `baselines`, of the kind "test support", holds the comparison, the test images, the baselines and their thresholds. It
  has no new third-party crate. The crate rules then keep the comparison out of the program.
- A baseline is a file of plain numbers: 32-bit floating-point for Oklab and 16-bit for an exported image, after a short
  header. Nothing is compressed by Cahun.
- Thresholds are in one text file, a line for each baseline, so that a change to one is easy to see and to check.
- The allowance is one number for each system, in `src/comparison.rs`. It is the largest difference that unchanged code gives
  there, rounded up.
- The comparison has its own 64-bit conversion from exported sRGB to Oklab.
- The luminance scores, and the contrast and structure scores, are each averaged over the image before they are combined, at the
  coarsest scale too.

## Alternatives considered

- **Tests in `editor_core` and `image_export`**: `editor_core` may not read files or depend on the export, and two crates would
  need the comparison.
- **The code in `xtask`**: `xtask` may use only the standard library and `anyhow`, and building the editor would slow every
  commit check.
- **An in-house compressor**: one was tried, with repeats and prediction from neighbors, and made the files about 20 times
  smaller. It was removed, since it would need patent research and a person's approval.
- **TIFF files for everything**: would need `tiff` as a dependency of one more crate, and saves no space without compression.
- **The editor's own conversion to Oklab**: a change to it could hide itself, or change what a threshold means.
- **Averaging the product of both scores at the coarsest scale**: the rule limits that scale's average contrast and structure
  score by itself, which needs it apart.

## Consequences

- The baselines take 15 MB when checked out. Git compresses what it stores by itself, to about 2.3 MB. Every replaced baseline
  adds to that for good.
- The command that shows flagged changes (#108) must run a program of this crate, as `xtask` cannot depend on it.
- One number for a whole system can be large if a decision at a single pixel falls differently there. The check on macOS on Apple
  silicon is not affected.
