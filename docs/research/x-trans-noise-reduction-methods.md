# Noise reduction methods for X-Trans sensor values

Research note, 2026-12-28, for [issue 50](https://github.com/cparo/cahun/issues/50). It compares four ways to
reduce noise in X-Trans sensor values before demosaicing. The patents are in a
[separate note](x-trans-noise-reduction-patents.md). The behavior is settled in
[ADR-0039](../adrs/0039-noise-reduction-is-a-sensor-stage-step-with-one.md).

Labels: **[Sourced]** from a cited work, **[Measured]** by this research on synthetic images, **[Derived]** by
arithmetic, **[Suggested]** the author's own idea. Nothing here was tested on a real photo.

## Short answer

Suggested prototype order, simplest first, once a person has accepted the patent risk for a prototype:

1. **B, same-color weighted average.** The baseline. None of the patents read so far covers it outright.
2. **C, patch averaging**, taken only at shifts that map the X-Trans pattern onto itself. **The expected winner:** at
   equal smoothness it kept far more detail than A or B, and it takes about 0.3 s on 24 megapixels. But a Microsoft
   patent in force to 2031 reads on it, so it needs its own decision by a person.
3. **X, the color blotch pass, only if** ISO 6400 photos still show blotches. A Samsung patent reads on it.
4. **D, block matching, only if C falls short.** It was a little better in the tests, but it is the most complex, and
   another patent reads on it.

Skip **A**, per-color wavelets: the fastest, but it lost the most detail, and the Samsung patent reads on it too.
Two or three more patents are unclear for every option, B included. See the
[patent note](x-trans-noise-reduction-patents.md), where A to D are M1 to M4 and X is X1.

Whatever the method:

- the noise level must follow brightness; one level for the whole photo failed;
- estimate it from the photo, and correct for black level first, before white balance;
- make the amount a blend between the original and the denoised values (one Nikon patent is unclear on this).

Two warnings. C leaves a faint repeating pattern, described [below](#c-patch-averaging). And published tests on the
Bayer layout favor denoising *after* demosaicing at moderate noise (see [Evidence against](#evidence-against-this-order)).

## The X-Trans pattern

[Derived] from the 6 x 6 pattern:

- A 6 x 6 cell has 20 green, 8 red and 8 blue pixels. It is two 3 x 3 tiles laid out as a checkerboard. Each tile has
  5 green, 2 red and 2 blue, and the second is the first with red and blue swapped.
- So a shift of (3, 3) or (3, -3) pixels, or any combination of them, maps the pattern onto itself. Two patches that
  far apart can be compared pixel by pixel, each with its own color. This gives 24 shifts within 9 pixels and 60
  within 15.
- A shift of (3, 0) swaps red and blue but keeps green in place.
- Averaging each 3 x 3 tile gives an ordinary RGB image at a third of the size.
- Solid 2 x 2 blocks of green occur four times per cell. They are useful for measuring noise.

## The noise model

Noise variance in raw values is well described by `a·x + b`, where x is the signal, `a` comes from photon noise and
`b` from readout [Sourced: [Foi 2008](https://doi.org/10.1109/TIP.2008.2001399)].

**One level is not enough** [Measured, method C]. With a level that suits a dark tone, brighter areas stayed noisy
(1.0 to 1.2 against 0.25 to 0.33). It also destroyed shadow detail: 12 to 37% kept, against 64% with the model.

**Getting `a` and `b`:**

- **From the photo** [Suggested]: in each solid 2 x 2 green block, `(p00 - p01 - p10 + p11) / 2` has exactly the noise's
  variance and cancels any even gradient. Take a low quantile of its variance over small areas, by brightness, and fit
  a line. Low quantiles avoid texture. Before white balance, red and blue should share the same `a` and `b` as green, if
  the sensor applies one gain to all; check this on a real file. Foi publishes a fuller method using wavelets.
- **From a table by camera and ISO:** needs calibration shots. darktable has an
  [X-E3 profile](https://github.com/darktable-org/darktable/blob/master/data/noiseprofiles.json) in which `a` grows
  almost in proportion to ISO. Its three colors differ and its units are not raw values, so it cannot be used as is.
  darktable is GPL-licensed, so do not copy its data either.

The block method on a 10-megapixel synthetic scene [Measured]; estimated over true noise level:

| ISO | Signal 0.005 | 0.02 | 0.1 | 0.3 |
|---|---|---|---|---|
| 200 | 1.16 | 1.17 | 1.17 | 1.18 |
| 1600 | 0.84 | 0.97 | 1.01 | 1.01 |
| 3200 | 0.79 | 0.94 | 0.98 | 0.99 |
| 6400 | 0.77 | 0.93 | 0.97 | 0.98 |

It is too low in deep shadows and too high at ISO 200, where texture outweighs noise. That matters: a level 20% too low
nearly doubled the noise left by method C, and one 20% too high cost it over a third of its faint texture. The readout part `b`
needs a better fit, or a fixed value for the camera.

## Place in the sensor stage

- **After the black level, keeping negative values.** Cutting them off would brighten the shadows.
- **Before white balance.** The model is simplest there, with one `a` and `b`. After white balance by a factor m it
  becomes `a·m` and `b·m²` per color; the result would be the same for methods that only compare like colors [Derived].
- **After hot and dead pixels are fixed** (#52). Method C finds no match for a hot pixel, so it leaves it in.
- **Clipped highlights** have less noise than the model says. Averaging there is mostly harmless, but it pulls values
  just below the limit; the prototype should look at highlight edges.
- **Effect on demosaicing:** Markesteijn's algorithm chooses directions by comparing colors, and noise misleads it.
  Every method below was therefore judged after Markesteijn demosaicing, not on sensor values.

## The amount

[Measured] at ISO 3200 with method C (without noise reduction, 1.08), two ways to use one amount q:

| | Noise left, q = 0.25 | 0.5 | 0.75 | 1 |
|---|---|---|---|---|
| Multiply the noise level by q | 1.08 | 1.04 | 0.55 | 0.27 |
| Blend: `input + q · (denoised - input)` | 0.84 | 0.62 | 0.41 | 0.27 |

Multiplying does almost nothing over the first half and then changes abruptly. Blending is even, leaves some
fine grain at lower amounts, and keeps the denoised values for reuse, so moving the control repeats only the
blend and the demosaicing. Suggested: blend from 0 to 1, and skip the step entirely at 0 so that it is exact. If more
strength is needed, raise the noise level above 1; at 1.5 faint texture fell from 50% to 13%, so little is gained.

If the patent question on blending is not acceptable, multiply the noise level instead and stretch the control's scale
over the range that has an effect. Moving it then repeats the denoising too.

## The methods

Patents affect some of the choices below, such as the square-root scale; the patent note says which.

In all four, output exists only at the original sensor positions.

### A. Per-color wavelets

Split each color into scales by repeated smoothing (à trous), shrink small details toward zero, and add the rest back.
dcraw denoises raw values this way on a square-root scale, and darktable has done so for X-Trans since
[2014](https://github.com/darktable-org/darktable/commit/f2a3c5b97e), filling each color's gaps with its nearest neighbor
[Sourced: [dcraw](https://dechifro.org/dcraw/dcraw.c), darktable's commit message].

- **Uneven spacing:** the version tested weights the smoothing by which positions have a sample, so no gaps need filling
  [Suggested]. The noise per scale depends on the position in the 6 x 6 cell and must be tabulated.
- **Detail:** the worst of the four. Red and blue are too sparse for a fine scale of their own, and the colors cannot help
  each other.
- **Blotches:** 4 scales reduce them moderately.
- The square-root scale needs a corrected inverse, or shadows shift
  [Sourced: [Mäkitalo and Foi 2011](https://doi.org/10.1109/TIP.2010.2056693), not read in full].

### B. Same-color weighted average

Replace each pixel by an average of same-color pixels within about 5 pixels, weighted by distance and by how close
their values are compared with the noise [Sourced: bilateral filter,
[Tomasi and Manduchi 1998](https://doi.org/10.1109/ICCV.1998.710815)].

- **Uneven spacing:** a table of neighbors for each of the 36 positions. No other special handling.
- **Detail:** good edges, poor faint texture, since one noisy pixel is a weak guide to what is similar.
- **Blotches:** hardly reduced, as the window is small.
- **Shadows** came out 2 to 3% too dark. The noise level is taken from local averages, which should limit this; the
  cause was not found.
- Comparing local averages of all three colors instead of single pixels (a joint version) blurred thin lines and did no
  better.

### C. Patch averaging

Average pixels whose *surroundings* look alike, known as non-local means [Sourced:
[Buades and others, IPOL 2011](https://doi.org/10.5201/ipol.2011.bcm_nlm)]. For each pattern-preserving shift s:

1. `e(p) = (x(p) - x(p+s))² / (v(p) + v(p+s))`, v being the modeled variance. It averages 1 when only noise differs.
2. `m(p)` = the mean of e over the 5 x 5 pixels around p, by running sums.
3. weight `w = exp(-max(m - 1, 0) / k)`, k about 0.1 to 0.2.

The output is the weighted mean over all shifts, with the center pixel given the largest weight found, as IPOL
describes. The shifts and the division by variance are this note's adaptation [Suggested]; no publication of this
method for X-Trans was found.

- **Uneven spacing:** no special handling, since the shifts keep every color in place. All colors vote on similarity.
- **Detail:** the best of the simple methods. Lines, edges and strong texture survive nearly whole; faint texture
  below the noise is still lost.
- **Blotches:** cut by about 50% at ISO 3200 and 40% at 6400 with shifts up to 9 pixels, and by 65% and 55% with 15.
- **Repeating pattern** [Measured]: each pixel is averaged only with others at the same place in the pattern, so what
  noise remains tends to repeat every 3 pixels diagonally. On a flat gray the correlation at (3, 3) was 0.47, against 0
  without noise reduction, and 0.34 with shifts up to 15. It showed as a faint weave in enlarged, brightened crops. Look
  for it on skies, and after sharpening. Wider shifts, or blending in some of the original, weaken it.
- **Around edges** few patches match, so a rim of noise can remain. This is a known trait of the method.

### D. Block matching

Group up to 16 similar 6 x 6 blocks, again only at pattern-preserving shifts, transform each group in three dimensions,
zero the small coefficients, and average the overlapping results. BM3D for Bayer data does this by grouping
only blocks with the same color layout [Sourced:
[Danielyan and others 2009](https://doi.org/10.1109/LNLA.2009.5278395); known here from later papers that describe it].

- **Detail:** the best overall, most clearly in faint texture.
- **Blotches:** similar to C at ISO 3200 and 6400, but worse in deep shadows.
- It has the repeating pattern too (0.33).
- The version tested has only the first of BM3D's two passes. It is still the most code, with the most constants to tune.

### X. Color blotch pass

An optional addition after B or C [Suggested]. Average each 3 x 3 tile to get a small RGB image, smooth only red minus
green and blue minus green, widely but not across edges, and add the change back to the red and blue pixels. It needs no
second setting.

- [Measured] It halved the remaining blotches at ISO 3200 and cut them by about 60% at 6400, on top of C.
- It cost some small color detail at 6400 (62 to 56% kept) and more at 12800.

## Results

[Measured] after Markesteijn demosaicing. "Noise" and "blotches" are the spread left in flat mid grays (100 times the
cube root of the value, so lower is better). "Kept" is the percentage of true fine detail that survives; the figures without
noise reduction are the ceiling. PSNR is overall closeness to the noise-free scene, in dB.

ISO 3200, each method at a strength that leaves similar noise:

| Method | Noise | Blotches | Faint texture kept | Strong texture kept | Thin lines kept | PSNR |
|---|---|---|---|---|---|---|
| None | 1.08 | 0.23 | 96 | 99 | 92 | 34.1 |
| A, k = 1.5 | 0.27 | 0.13 | 33 | 68 | 64 | 35.4 |
| B, k = 2.5 | 0.25 | 0.18 | 33 | 74 | 70 | 36.5 |
| C, shifts to 9, k = 0.2 | 0.27 | 0.11 | 50 | 99 | 91 | 36.1 |
| C, shifts to 15, k = 0.1 | 0.22 | 0.08 | 56 | 99 | 92 | 36.2 |
| C to 15, with X | 0.23 | 0.04 | 58 | 99 | 91 | 36.2 |
| D, k = 2 | 0.29 | 0.12 | 62 | 95 | 87 | 36.7 |
| D, k = 2.4 | 0.17 | 0.12 | 49 | 93 | 85 | 37.0 |

ISO 6400:

| Method | Noise | Blotches | Faint texture kept | Strong texture kept | Thin lines kept | PSNR |
|---|---|---|---|---|---|---|
| None | 1.49 | 0.34 | 97 | 100 | 91 | 31.4 |
| A, k = 1.5 | 0.35 | 0.22 | 27 | 59 | 54 | 33.8 |
| B, k = 2.5 | 0.33 | 0.29 | 29 | 63 | 54 | 35.0 |
| C, shifts to 9, k = 0.2 | 0.36 | 0.20 | 35 | 97 | 87 | 34.7 |
| C, shifts to 15, k = 0.1 | 0.29 | 0.15 | 40 | 99 | 89 | 34.9 |
| C to 15, with X | 0.30 | 0.06 | 42 | 99 | 88 | 34.8 |
| D, k = 2.4 | 0.23 | 0.21 | 36 | 87 | 75 | 36.0 |

For scale, ISO 200 without noise reduction measured 0.26 noise and 0.07 blotches. So C brings flat areas at ISO 3200 to
about that level, and at 6400 close to it. Whether that looks "clean" and "usable" is for a person to judge on real photos.
B scores a higher PSNR than C at similar noise, because C leaves more noise at edges and in texture; a person may
weigh that differently.

## Cost

Best of three runs on a 24-megapixel image, Apple M4 Pro, 12 threads, unpolished Rust [Measured]:

| Method | Seconds |
|---|---|
| A, 4 scales | 0.15 |
| B, radius 5 | 0.36 |
| C, shifts to 9 / to 15 | 0.33 / 0.65 |
| C to 9, with X | 0.59 (X only partly threaded) |
| D | 1.03 |

All exceed the 100 ms preview target ([constraints](../architecture/constraints.md)), but with the blend the
denoising runs once per photo. The demosaicing that follows each change is #39's concern. C needs about 300 MB in
all: input, variance and output. For identical results on any number of cores, fix the tile size and never let it depend
on the core count, since running sums round differently from another starting row.

## Evidence against this order

- [Guo and others 2024](https://arxiv.org/abs/2408.06684) conclude that at moderate noise demosaicing should come first
  and denoising second. At high noise they find a modest gain from partial denoising first, then demosaicing, then
  denoising again.
- [Park and others 2009](https://ccrma.stanford.edu/~hskim08/files/pdf/Asilomar09_cfadenoise.pdf) argue for denoising
  first, as demosaicing turns noise into streaks and blotches that are harder to remove, and there is a third of the
  data. In their own results the order that won varied with the method and noise.

Both cover the Bayer layout only. ADR-0039 settles the order; this is recorded so that a disappointing prototype is
not blamed on the method alone.

## What to check in the prototype

- Whether real X-E3 noise follows the model: independent between pixels, the same for each color, and not already
  smoothed in the camera. Correlated noise would break the estimate and weaken C.
- Whether the green pixels used for autofocus on this sensor differ from the rest. They would repeat in a pattern.
- The repeating pattern, on skies and after sharpening.
- B against C at equal smoothness, with shifts to 9 and to 15.
- ISO 6400 blotches without X, then with it.

## How the measurements were made

- **Scene:** a generated 1200 x 900 image: flat grays and colors, gradients, random texture, gratings, shapes and thin
  lines. One scene and one noise sample, so small differences mean little.
- **Noise:** photon noise plus Gaussian readout noise, independent per pixel. A full scale of 26,937 electrons at ISO 200
  and readout noise of about 1 electron from ISO 3200 up, read from
  [Photons to Photos' X-E3 data](https://www.photonstophotos.net/Charts/RN_e.htm); reading its ISO axis is [Derived].
- **Demosaicing:** LibRaw 0.22.2's X-Trans interpolation at its high-quality setting, used as a tool through a synthetic DNG.
- **Code:** written for this note from the descriptions above, and not kept in the repository.

## Not verified

- Anything on a real photo, and any judgement by eye beyond a few enlarged crops.
- Danielyan 2009 and Mäkitalo and Foi 2011: neither text was read. The first could not be downloaded.
- Whether another editor or paper already uses pattern-preserving shifts on X-Trans. A brief search found none.
- ISO 12800 beyond a stress test: C to 15 left 0.44 noise and kept 28% of faint texture and 80% of thin lines.
