# Rust crates that compute MS-SSIM

Research note, 2026-12-31. The patent evidence is in [ms-ssim-patents.md](ms-ssim-patents.md).

**Result:** no published crate found meets the requirements as it stands. The nearest, `blazediff-ssim`, calculates in 32-bit
numbers and returns NaN where a structure score is negative.

> **Outcome.** Cahun builds its own, and limits each scale's average rather than each window's score ([ADR-0103](../adrs/0103-cahun-builds-its-own-ms-ssim-for-tests-only.md)).

## What is needed

- Three floating-point channels with values below 0 and above 1, not clamped (ADR-0075).
- From the ticket on how MS-SSIM is computed (#79): a dynamic range for each channel (1.0 for lightness, 0.5 for a and b),
  negative structure scores set to 0, and 64-bit calculation.
- Rust 1.90, a licence in `deny.toml`'s allowlist, and few dependencies.

## Crates

Read from each crate's published source and crates.io entry. "None" under Rust means that the crate declares no minimum.
**No crate was compiled or run**, so building on 1.90 and all numerical behavior are unconfirmed.

| Crate | Licence | Rust | Normal dependencies | Input | Range | Arithmetic | Negative scores | Fits |
|---|---|---|---|---|---|---|---|---|
| [`blazediff-ssim` 6.2.3](https://docs.rs/crate/blazediff-ssim/6.2.3/source/) | MIT | None | 0 by default | `f32` plane, not clamped | `2^bit_depth - 1`, but k1 and k2 are free, so any range can be folded in | `f32` statistics, `f64` sums | NaN (documented) | No: `f32`, NaN |
| [`iqa` 1.2.1](https://docs.rs/crate/iqa/1.2.1/source/) | MIT or Apache-2.0 | 1.85 | `thiserror`, `tracing`; C++ in default features | 8- or 16-bit integers only (sealed trait) | Fixed by the integer type | `f64` | Raised to 1e-12 | No: integer input |
| [`tjdistler-iqa` 1.2.0](https://docs.rs/crate/tjdistler-iqa/1.2.0/source/) | BSD-3-Clause | None | `rayon` | 8-bit gray only | 8-bit | mixed | not read | No: 8-bit input |
| [`msssim-lite` 0.1.1](https://docs.rs/crate/msssim-lite/0.1.1/source/) | BSD-3-Clause or Apache-2.0 | 1.94 | 0 | `f32`, nominally 0 to 1 | Fixed at 1 | `f32` with `f64` sums | not applicable | No: calls itself "a proxy, not the reference MS-SSIM"; Rust 1.94 |
| [`burn-kornia` 0.4.0](https://docs.rs/crate/burn-kornia/0.4.0/source/) | MIT or Apache-2.0 | 1.95 | `burn` (a machine learning framework) | tensors | Fixed at 1 | depends on backend | Raised to 1e-6 | No: Rust 1.95, very heavy |
| [`oximedia-quality` 0.2.1](https://docs.rs/crate/oximedia-quality/0.2.1/source/) | Apache-2.0 | 1.87 | 6, including `oximedia-core` | 8-bit luma only | 8-bit | `f64`, but smaller scales are rounded to 8 bits | not read | No: 8-bit input |
| [`xtap-color` 0.1.4](https://docs.rs/crate/xtap-color/0.1.4/source/) | MIT | 1.75 | 7, including `image` | RGBA, reduced to luma | Fixed at 1 | `f32` | not guarded | No: luma only, not the published formula |
| [`perception` 0.1.0](https://docs.rs/crate/perception/0.1.0/source/) | Apache-2.0 | 1.95 | 6, plus optional backends | image files | not read | not read | not read | No: Rust 1.95 |
| [`dssim-core` 3.5.1](https://docs.rs/crate/dssim-core/3.5.1/source/) | AGPL-3.0 | None | `imgref`, `itertools`, `rgb` | RGB, converted to its own color space | own variant | not read | not read | No: licence |

More on `blazediff-ssim`, as the nearest:

- It follows the authors' MATLAB code, with the 2 × 2 averaging and edge handling of the `msssim.m` they published.
- `Plane` has public fields, so any `f32` values can be passed. One call handles one channel.
- `simd.rs` uses `unsafe`. The package has no licence file, only the `MIT` declaration.
- It is new (458 downloads in total on this date), and its version 6.2.3 was three days old.

Crates found but not read further: the bindings to `libvmaf`, SVT-AV1 and GPU tools, since each brings a C library or a GPU
stack, and `ssim` 0.1.0, which is single-scale.

## What the published method does

From [the 2003 paper](https://ece.uwaterloo.ca/~z70wang/publications/msssim.pdf) and
[the authors' MATLAB code](https://ece.uwaterloo.ca/~z70wang/research/iwssim/msssim.zip):

- **Negative input:** the paper defines SSIM for "two discrete non-negative signals". Nothing covers signed channels, and the
  code takes them without a check.
- **Negative scores:** the paper says nothing. The code raises the mean contrast and structure score of each scale to a
  fractional power with no guard, which has no real value when that mean is negative.
- **Range:** the code fixes the dynamic range at 255.
- **Size:** the smallest scale must still hold the 11 × 11 window, so five scales need 176 pixels on the shorter side. That
  matches ADR-0076.

## Two points for the ticket that decides (#79)

1. **An even tint counts for far less than #79 says.** #79 gives about 0.000008 for an even tint of 0.002 in a or b. That is the
   luminance term alone. MS-SSIM raises it to the power 0.1333, and the 4:1:1 weighting divides it by 6. Calculated from the
   formula for a flat patch at 0.5:

   | Even tint in one color channel | Luminance term | That channel's 1 - MS-SSIM | Final difference |
   |---|---|---|---|
   | 0.002 | 0.0000080 | 0.0000011 | 0.00000018 |
   | 0.0005 | 0.00000050 | 0.000000067 | 0.000000011 |

   Steps between 32-bit numbers just below 1 are 0.00000006, so 32-bit statistics could lose or distort such differences. This
   supports the choice of 64-bit calculation. It also means that a threshold raised for a harmless texture change could hide a tint.
2. **"Negative structure scores are set to 0" can mean two things:** each window's score, or each scale's mean, which is the
   value that takes the fractional power. The results differ. The crates that guard it (`iqa`, `burn-kornia`) limit the mean.

## Limits

- crates.io was searched for: ssim, ms-ssim, ms_ssim, msssim, image similarity, image quality metric, dssim, structural
  similarity, multi-scale structural similarity, multiscale ssim, video quality metric and vmaf. Only first pages of results were read.
- Crates outside crates.io were not searched.
