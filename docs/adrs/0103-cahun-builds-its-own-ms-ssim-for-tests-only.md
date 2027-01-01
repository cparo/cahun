# ADR-0103 — Cahun builds its own MS-SSIM, for tests only

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2027-01-01
- **Issue:** #79
- **Architecture:** [Comparison with baselines](../architecture/baselines.md#comparison-with-baselines)

## Context

[ADR-0075](0075-rendered-output-is-compared-with-baselines-by.md) compares output with baselines by MS-SSIM, and left open how
it treats Oklab's negative values, whether to build it, and its patents. All of these must be fixed before a threshold is
raised, since a later change alters what every threshold means.

- **Crates:** [none found fits](../research/ms-ssim-crates.md). The nearest, `blazediff-ssim`, calculates in 32-bit and returns
  NaN for negative scores. `iqa` takes only integer images.
- **Patents:** of the 30 granted patents [found in force](../research/ms-ssim-patents.md), none reads on the design. Seven of
  those verdicts rest on paraphrased claims, a pending Japanese application (Kyocera) was not compared, and the search is
  unfinished.

A throwaway script on made-up images of 176 × 176 pixels gave these differences. The first two are for the whole weighted
comparison, the last two for one channel:

| Change | Difference |
|---|---|
| Noise of 0.001 in textured lightness | 0.000019 |
| Even tint of 0.02 in one color channel | 0.000017 |
| A 32-pixel patch of texture inverted, each window's score limited to 0 | 0.055 |
| The same, each scale's average limited to 0 | 0.063 |

## Decision

- Cahun builds MS-SSIM itself, with no new dependency, from the published formulas and never from the authors' MATLAB code.
- It calculates in 64-bit. The color channels get an offset of 0.5 and a range of 0.5; lightness has no offset and a range of 1.
  Nothing is clamped.
- A scale's average contrast and structure score is raised to 0 when negative, not each window's score.
- Window, scales, weights and halving are fixed as the architecture section lists them.
- Every edit version has at least one smooth, near-neutral test image.
- The developer accepts the remaining patent uncertainty, without legal advice, as long as the comparison stays within the
  limits in the architecture section, which come from the research.

## Alternatives considered

- **Forking or changing `blazediff-ssim`**: its 32-bit statistics and its handling of negative scores would both have to change,
  which leaves little of it.
- **No offset for the color channels**: averages near 0 make MS-SSIM unstable at neutral gray.
- **Clamping color to ±0.5**: hides color changes well above white, which baselines include.
- **A range of 1 for the color channels**: mutes changes in faint color texture, so color would count for less than 4:1:1 says.
- **Limiting each window's score**: hides part of a local reversal, and departs from the published formula even when a scale's
  average is positive.
- **A second threshold on each channel's average color**: catches every even tint, but gives two numbers to manage for each
  baseline.
- **Copying the authors' code**: one page permits any use, but a file header bars commercial use.

## Consequences

- Cahun must prove the calculation correct itself, with tests against known values.
- A raised threshold on a textured image can hide a tint. The smooth test image catches it, unless the tint appears only in
  textured areas.
- Pixels near the border count for less, since the window must fit inside the image.
- Checking the window's drawing by graphics processor, or screenshots, this way needs new patent research and a new decision.
- This is not a finding that MS-SSIM is free of patents, and none of it is legal advice.
- Still open for the spec: the luminance score can also be negative when two averages have opposite signs, which needs values far
  outside normal colors. The result would not be a number, and must not pass as unflagged.
