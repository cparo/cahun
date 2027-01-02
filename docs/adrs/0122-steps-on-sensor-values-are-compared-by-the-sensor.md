# ADR-0122 — Steps on sensor values are compared by the sensor stage's image

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #8
- **Architecture:** [Test images for baselines](../architecture/baselines.md#test-images-for-baselines)

## Context

[ADR-0076](0076-baselines-use-small-test-images-and-mostly-cover.md) has the hot pixel fix, noise reduction and demosaicing start
from sensor values, on images of normally 256 x 256 pixels. Two things stand in the way:

- The first two give sensor values, one color for each pixel. MS-SSIM is defined here for three Oklab channels.
- Both are left out when the noise cannot be measured. That takes 40 areas of 48 x 48 pixels at each of two brightnesses, and
  256 x 256 pixels hold 25 areas.

## Decision

- A baseline of any step of the sensor stage holds the stage's whole image in Oklab, with the other steps that can be turned off
  turned off. It starts from sensor values that suit the step.
- Test images whose noise is measured have 486 x 390 pixels. The whole image is compared, never a part of it.
- The average that other layouts get has a baseline too, named as version 1.
- A whole-path baseline holds the 16-bit values of the exported TIFF file, read back from the file.
- A setting that belongs to an edit's baseline is written out in the test, so that a new default changes no baseline of an
  old version. Whole-path baselines use the starting chain as it is.

## Alternatives considered

- **Comparing the sensor values themselves**: would need rules for one channel with three colors mixed in it, and would change what
  the comparison means.
- **Comparing only the middle 256 x 256 pixels**: close to masking a region, which the limits on the comparison forbid.
- **Giving the steps a known noise level in the test**: would skip the measurement, which is part of both steps, and open up
  `editor_core` for tests alone.
- **Exported JPEG files**: reading them needs a decoder, which would be a new crate.

## Consequences

- A change to demosaicing is flagged in the baselines of the hot pixel fix and noise reduction too.
- No baseline covers writing JPEG files. Their image before encoding is the same as a TIFF file's.
- A hot pixel rule can still change unseen where no pixel in the test image lies between the old limit and the new.
