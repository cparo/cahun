# ADR-0076 — Baselines use small test images and mostly cover one edit version each

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #41
- **Architecture:** [Test images for baselines](../architecture/baselines.md#test-images-for-baselines)

## Context

MS-SSIM averages over an image, so a small defect in a large image barely moves it. Checks on single pixels or tiles were rejected
in [ADR-0075](0075-rendered-output-is-compared-with-baselines-by.md). The repository is public and holds no real photos.

## Decision

- Test images are small, normally 256 × 256 pixels, each with one kind of feature likely to be harmed by a change.
- They are made by code, plus a few crops of real sensor values without metadata or anything identifiable. A person chooses and
  approves each crop.
- Most baselines cover one version of one edit, from a fixed image to the edit's direct output in Oklab, values above white
  included. Noise reduction and demosaicing start from sensor values.
- A few baselines cover the whole path to the exported image.

## Alternatives considered

- **Made-up images only**: no privacy question, but they can miss problems that only real texture shows.
- **Whole real photos**: large, hard to clear for a public repository, and they dilute small defects.
- **Whole-path baselines only**: one change in demosaicing would fail all of them without showing which step changed.
- **Comparing the exported image for every edit**: export limits highlights, which would hide a change above white that a later
  edit could make visible.

## Consequences

- No side may be shorter than 176 pixels, because MS-SSIM halves the image four times and then needs 11 pixels.
- A kind of defect that no test image shows is not caught.
- The comparison can start with made-up images, and does not wait for the crops.
