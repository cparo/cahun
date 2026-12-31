# ADR-0075 — Rendered output is compared with baselines by weighted MS-SSIM

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #41
- **Architecture:** [Comparison with baselines](../architecture/baselines.md#comparison-with-baselines)

## Context

[ADR-0020](0020-agents-also-ask-before-changing-rendered-output.md) planned to compare rendered output with baselines by PSNR
and SSIM, within tolerances still to be chosen (#8). Nothing said when that must exist, or how small a difference matters. An
average over a whole image can also hide a small defect.

## Decision

- The comparison is built last of the command line slices, before any window work, and must exist before the first release.
- Until then, each slice has ordinary tests with known values on small made-up images, and a person looks at one real photo at
  100% zoom before merging it.
- MS-SSIM decides what is flagged. It is computed on Oklab lightness and on each of the two color channels, weighted 4:1:1.
- Each baseline has its own difference threshold, starting at 0, so at first every measurable difference is flagged. A person
  raises it as they accept differences.
- The threshold of 0 applies on macOS on Apple silicon. Other systems get a small, measured allowance.
- PSNR is reported for information only.

This replaces the choice of PSNR and SSIM in ADR-0020.

## Alternatives considered

- **PSNR and plain SSIM**: plain SSIM favors fine detail, while MS-SSIM reflects differences across feature sizes.
- **The worst pixel and the worst small tile, by Oklab difference**: hard to set limits that are tight enough to trust without
  flagging many harmless changes.
- **Tolerances chosen in advance**: a guess. Starting at 0 lets real reviews set them.
- **One threshold for all baselines**: accepting a difference in noisy foliage would loosen the check on a hard edge.
- **A weight of up to 8 for lightness**: closer to how people see, but subtle color shifts matter in a photo editor.
- **A threshold of 0 on every system**: math functions can differ in the last digit between systems.
- **Building it first, or only at the release**: the first means approving baselines for edits still changing. The second leaves
  the window's speed work unchecked.

## Consequences

- Many changes will be flagged at first.
- Localized defects are caught only if a small test image shows them
  ([ADR-0076](0076-baselines-use-small-test-images-and-mostly-cover.md)).
- An update of the system or compiler may flag output with no change in Cahun's code.
- Oklab's color channels can be negative, which MS-SSIM was not designed for. How to handle that must be fixed before any
  threshold is raised, since changing it later changes what every threshold means.
- MS-SSIM is on neither list in [Patent policy](../architecture/patents.md#patent-policy), so it needs patent research before it is
  built. Whether to build it or use a crate is also open.
