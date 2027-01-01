# Baselines

The comparison runs with `cargo test`. A person settles each [flagged change](#flagged-changes).

## Comparison with baselines

New output must be compared with its [baseline](../../GLOSSARY.md) by MS-SSIM (multi-scale structural similarity) on the
three Oklab channels.

- The difference is the weighted mean of 1 minus each channel's MS-SSIM, with weights of 4 for lightness and 1 for each of
  the two color channels.
- A change is flagged when the difference is above the baseline's own difference threshold, which starts at 0.
- That applies to macOS on Apple silicon. On other systems a small fixed allowance, measured from unchanged code, must be
  added to every threshold.
- Output that has not changed must give a difference of exactly 0 on macOS on Apple silicon, so a baseline must not lose
  precision that the new output keeps.
- PSNR must be reported, and must not decide anything.
- A difference that is not a number must always be flagged, with the reason.
- Nothing may be flagged by comparing single pixels or small tiles.

([ADR-0075](../adrs/0075-rendered-output-is-compared-with-baselines-by.md),
[ADR-0103](../adrs/0103-cahun-builds-its-own-ms-ssim-for-tests-only.md))

The `baselines` crate holds all of it:

| What | Where in `crates/baselines/` |
|---|---|
| Cases: a test image, what is done to it, and the baseline's name | `src/case.rs` |
| Baselines, as plain numbers that Cahun must not compress | `approved/<name>.baseline` |
| Difference thresholds, one line each | `thresholds.txt` |
| The allowance for each other system | `src/comparison.rs` |

- On a system with an allowance, and when anything is flagged, the test must print every baseline's difference.
- Only the command that settles [flagged changes](#flagged-changes) may write a baseline.

([ADR-0121](../adrs/0121-baselines-are-kept-uncompressed-in-a-test-support.md))

## How MS-SSIM is computed

MS-SSIM must be built in-house, from the published formulas and never from the authors' code. Changing any rule here changes
what every difference threshold means.

| Channel | Offset | Dynamic range L |
|---|---|---|
| Lightness | none | 1.0 |
| a and b | +0.5 | 0.5 |

- It must calculate in 64-bit numbers, and must not clamp its input.
- The constants are C1 = (0.01 L)² and C2 = (0.03 L)².
- The window is an 11 × 11 Gaussian with a sigma of 1.5, used only where it fits inside the image.
- There are five scales, weighted 0.0448, 0.2856, 0.3001, 0.2363 and 0.1333 from the finest, for every channel. Contrast and
  structure count at every scale, and luminance only at the coarsest.
- Luminance, and contrast and structure, must each be averaged over a scale before they are combined.
- Each scale halves the last by averaging blocks of 2 × 2 pixels, and drops a leftover row or column.
- When a scale's average contrast and structure score is negative, that average must be set to 0. Single windows are not limited.

([ADR-0103](../adrs/0103-cahun-builds-its-own-ms-ssim-for-tests-only.md),
[ADR-0121](../adrs/0121-baselines-are-kept-uncompressed-in-a-test-support.md))

## Limits on the comparison

These keep the comparison within its patent approval ([Patent policy](patents.md#patent-policy)). Going past one needs new
patent research and a person's approval.

- It must be used only in tests and developer tools, never in what users run.
- It must not use wavelet, detail or edge layers, or take weights from screen size or viewing distance.
- It must not score video, or a compressed image against its own source.
- It must not compare screenshots or the output of a graphics processor.
- Difference images must not be saved or shown. Regions must not be highlighted or masked, and the best alignment must not be
  searched for.
- A baseline must not be added without a person's approval.
- Weights and thresholds must not be learned from people's judgments. A person raising a threshold by hand is allowed.

([ADR-0103](../adrs/0103-cahun-builds-its-own-ms-ssim-for-tests-only.md))

## Test images for baselines

- Each version of an edit, of the hot pixel fix, of noise reduction and of demosaicing must have its own baselines. A few
  more must cover the whole path from sensor values to the exported image.
- An edit's baseline must start from a fixed image and hold the edit's direct output in Oklab, values above white included.
  The hot pixel fix, noise reduction and demosaicing must start from sensor values, and hold the sensor stage's whole image in
  Oklab, with the other steps that can be turned off turned off.
- A whole-path baseline must hold the 16-bit values of the exported TIFF file.
- A test image whose noise is measured must be large enough for that, and is 486 × 390 pixels.
- Test images must be calculated only with operations that every system rounds alike, such as sums, products and square roots.
- A test image should be 256 × 256 pixels and show one kind of feature that a change is likely to harm, such as a hard edge
  or the border of a clipped highlight. No side may be shorter than 176 pixels.
- Every version of an edit must have at least one baseline from a smooth, near-neutral test image, to catch color tints. Its
  feature, like every test image's, belongs away from the border.
- Test images are made by code, or are crops of real sensor values. A crop must hold no metadata and show no identifiable
  person or place, and a person must approve each one ([Agent approval gates](tooling.md#agent-approval-gates)).

([ADR-0076](../adrs/0076-baselines-use-small-test-images-and-mostly-cover.md),
[ADR-0103](../adrs/0103-cahun-builds-its-own-ms-ssim-for-tests-only.md),
[ADR-0122](../adrs/0122-steps-on-sensor-values-are-compared-by-the-sensor.md))

## Flagged changes

When a change is flagged, an agent must stop and show a person the old and new images with their MS-SSIM and PSNR. The
person picks one outcome for each baseline:

| Outcome | Baseline | Difference threshold | Edit version, once released |
|---|---|---|---|
| Reject the change | Stays | Stays | Stays |
| Accept, with a new threshold | Stays | Raised to the accepted difference | Stays |
| Accept, with a new baseline | New | Carried over | New |
| Accept, with both | New | Raised to the accepted difference | New |

- `cargo xtask review-baselines` must write the whole old and new image of each flagged baseline side by side in one TIFF file,
  with their numbers beside it, to `target/flagged-changes/`. It must say how it shows colors outside sRGB.
- `cargo xtask settle-baseline <name> <outcome>` must carry out the person's choice for one baseline, where the outcome is
  `reject`, `new-threshold`, `new-baseline` or `new-both`. It must not propose an outcome or have a default.
- It must accept only a flagged change that the last review showed exactly as it is now, and only on macOS on Apple silicon.
- The first baseline of a new test image goes the same way, with its threshold at 0.
- A released version must keep its own code, baselines and thresholds when a new version is made.
- An agent needs no approval for a rendering change that is not flagged.
- A flagged change to processing that has no version, such as color conversion, is decided case by case. If it is accepted
  as visible, the release notes must list it.
- A pull request's description must name every baseline and threshold it changes, with the person's decision.
  `cargo xtask pr-check` must fail if one is missing ([Pull request checks](tooling.md#pull-request-checks)).

([ADR-0077](../adrs/0077-a-person-settles-each-flagged-rendering-change-in.md),
[ADR-0123](../adrs/0123-flagged-changes-are-settled-one-at-a-time-as-they.md))
