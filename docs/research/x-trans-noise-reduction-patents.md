# Patent status of X-Trans noise reduction before demosaicing

Research note, 2026-12-28. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

## Planned design

Noise reduction of one still photo's X-Trans sensor values (a mosaic, one color per pixel, in a 6x6
pattern) on a desktop computer, before demosaicing: mosaic in, mosaic out. Demosaicing is then
unchanged Markesteijn. Not in the design: neural or learned methods, several frames, in-camera
hardware, near-infrared.

In the [methods note](https://github.com/cparo/cahun/blob/research/x-trans-noise-reduction/docs/research/x-trans-noise-reduction-methods.md), M1 is A, M2 is B, M3 is C, M4 is D and X1 is X.
The methods are options. Exactly one of M1 to M4 would be built, on the common elements E1 to E4.

- **E1. Position.** Black level subtracted, values kept in floating point with negatives; noise
  reduction; then white balance; then demosaicing.
- **E2. Noise model.** Variance = a x + b for signal x, one (a, b) per color or shared. Source:
  - **E2a** (leading): estimated from the photo itself. In each solid 2x2 block of green pixels,
    r = (p00 - p01 - p10 + p11)/2. Over small areas of such blocks, take the variance of r; in each
    brightness bin keep a low quantile of those variances, corrected by a constant; fit a line.
  - **E2b:** a table by camera and ISO.
- **E3. Use of the model.**
  - **E3a:** a per-pixel sigma from a smoothed local value of x.
  - **E3b:** a variance-stabilizing square root (generalized Anscombe) before, the exact unbiased
    inverse after.
- **E4. Amount.** One user number q from 0 to 1. **Leading:** output = input + q (denoised - input),
  the same q for every pixel. Alternative: q multiplies sigma. 0 bypasses the step.
- **M1. À trous wavelet per color.** Each color's sparse samples are filled by normalized
  (mask-weighted) B3-spline smoothing, split by an undecimated à trous transform into about 4 to 5
  levels, details soft-thresholded at k sigma per level, recombined, and read back at the original
  sample sites only.
- **M2. Same-color range-weighted average** (bilateral or sigma filter). Each pixel becomes the
  weighted average of same-color pixels in a window (radius about 4 to 6), weight = distance
  Gaussian times exp(-(difference/(k sigma))^2), sigma from E2. Neighbor offsets come from a table
  for each position of the 6x6 pattern.
  - **M2b:** the difference is taken between small same-color local means, or a rough luminance made
    from neighboring red, green and blue samples, instead of single pixels (joint or cross
    bilateral).
- **M3. Patch-distance average** (non-local means) on the mosaic, the **leading** option. Patches are
  compared directly on the mosaic only at shifts s that map the X-Trans pattern onto itself
  (combinations of (3,3) and (3,-3) pixels, up to 9 or 15), so every pixel is compared with one of its
  own color, and all three colors in the patch count. With v the modeled variance:
  e = (x(p) - x(p+s))^2 / (v(p) + v(p+s)); m = mean of e over the 5x5 pixels around p; weight =
  exp(-max(m - 1, 0)/k), k a constant; output = weighted mean of the center pixels, the center itself
  weighted by the largest weight found. One pass, no guide image, no preliminary denoising.
- **M4. Group shrinkage.** Similar mosaic patches at such pattern-preserving shifts are grouped and
  shrunk jointly in a transform (CFA-BM3D, or PCA/SVD of the group), then aggregated.
- **X1. Optional, with M2 or M3, against color blotches.** Low-frequency color differences (red
  minus green, blue minus green, from local means of the mosaic) are smoothed more widely than the
  brightness, and the correction is added back to the red and blue samples.

## Summary

**The leading design is not clear of patents.** On its text, a Microsoft patent in force until 2031
(row 2, US8417047B2) reads on M3, the patch-distance average. Three more are unclear for the leading
design: row 16 (Micron, how the noise model is used), row 18 (Samsung, any per-color local average)
and row 36 (Nikon, blending the result with the input). Only row 2 depends on choosing M3.

- **Adding X1** makes row 18 read, on its broad claim 18.
- **Adding E2b** adds nothing while E3a is used. With E3b it makes row 22 (Nikon) read.
- **M2 instead of M3** drops row 2. Rows 16, 18 and 36 stay unclear, and none of the
  36 patents then reads.

55 candidates: 36 in force, 18 lapsed for unpaid fees, 1 with no status (a human must look it up).
Of the 36: 4 read on some option (rows 2, 7, 18, 22), 2 are unclear (16, 36), 30 do not read.
The candidate search is unfinished for every element (see **Open uncertainties**), so "no patent
read" never means that none exists. Nothing here clears a technique or accepts a risk.

| Technique | Verdict on the rows read | Confidence |
|---|---|---|
| **Leading design** (E1 + E2a + E3a + E4 blend + M3, no X1) | **Reads**: row 2. **Unclear**: rows 16, 18, 36 | medium |
| E1. Position | No row reads on it alone; it meets the "raw image" words of row 2 | low: thin search |
| E2a. Noise from the photo | Does not read; closest are rows 23, 27 | medium |
| E2b. Table by camera and ISO | Does not read alone. **Reads** with E3b: row 22 | medium |
| E3a. Sigma from the smoothed signal | **Unclear**: row 16 (with M3, M2, M2b), row 18 | medium |
| E3b. Stabilizing square root | **Reads** with E2b, **Unclear** with E2a: row 22 | medium |
| E4. Blend by q | **Unclear**: row 36 | low: description not read |
| E4. q multiplies sigma | Does not read | medium |
| M1. À trous wavelet | **Reads**: row 18, claim 18 | low: rests on one very broad claim |
| M2. Range-weighted average | **Unclear**: rows 16, 18; closest others are 13, 14, 15 | medium |
| M2b. Joint or cross form | **Unclear**: rows 2, 16, 18 | medium |
| M3. Patch-distance average | **Reads**: row 2. **Unclear**: rows 16, 18 | medium |
| M4. Group shrinkage | **Reads**: row 7. **Unclear**: row 18 with E3a | medium |
| X1. Color blotches | **Reads**: row 18, claim 18 | medium |

## Prior art

The earliest public description found for each element. "Earliest found" is not "earliest that
exists". Unless an entry says otherwise, the publication was not read in full.

- **E1. Denoise before demosaicing.** O. Kalevo and H. Rantanen, "Noise reduction techniques for
  Bayer-matrix images", Proc. SPIE 4669, [April 2002](https://doi.org/10.1117/12.463440) (compares
  filtering before and after interpolation). In a raw developer: dcraw rev. 1.366, 2007-02-22, log
  "Replaced bilateral filter with wavelet denoising" ([RCS history](https://dechifro.org/dcraw/RCS/dcraw.c,v));
  the [current source](https://dechifro.org/dcraw/dcraw.c) calls `wavelet_denoise()` inside
  `scale_colors()`, which runs before interpolation. Keeping negative values: no source searched.
- **E2. Model a x + b, and E2a.** A. Foi, M. Trimeche, V. Katkovnik, K. Egiazarian, "Practical
  Poissonian-Gaussian noise modeling and fitting for single-image raw-data", IEEE TIP 17(10),
  [2008](https://doi.org/10.1109/TIP.2008.2001399). It fits the model from one raw image; its
  estimator differs from E2a's.
- **E2b. Table.** Per-color noise tables indexed by pixel value, with kernel chosen by ISO: Kodak,
  [US 6,934,056](https://patents.google.com/patent/US6934056B2/en), filed 2002-12-31. Profiles per
  camera and ISO: darktable `denoiseprofile.c`,
  [2012-12-05](https://github.com/darktable-org/darktable/commits/master/src/iop/denoiseprofile.c?until=2012-12-12).
- **E3a. Per-pixel noise level from the signal.** US 6,934,056 (above).
- **E3b. Stabilizing transform.** F. Anscombe, Biometrika 35,
  [1948](https://doi.org/10.1093/biomet/35.3-4.246). Exact unbiased inverse: M. Mäkitalo and
  A. Foi, IEEE TIP 20(1), [2011](https://doi.org/10.1109/TIP.2010.2056693); for the generalized
  form, IEEE TIP 22(1), [2013](https://doi.org/10.1109/TIP.2012.2202675). A plain square root on
  raw color planes: dcraw (above).
- **E4. Amount.** A user threshold for raw denoising: dcraw's `-n` option (above). Blending back by
  amount: no source found.
- **M1. À trous on raw color planes.** dcraw (above): square root, five à trous levels, soft
  thresholds. On X-Trans: darktable commit
  [f2a3c5b](https://github.com/darktable-org/darktable/commit/f2a3c5b), "raw denoise for x-trans",
  [2014-07-08](https://github.com/darktable-org/darktable/commits/master/src/iop/rawdenoise.c?until=2015-01-01):
  each color filled by nearest-neighbor copying (not B3 smoothing), square root, five levels, soft
  threshold, read back at that color's sites.
  - À trous itself: M. Holschneider and others, [1989](https://doi.org/10.1007/978-3-642-97177-8_28);
    M. Shensa, [1992](https://doi.org/10.1109/78.157290). Soft thresholding: D. Donoho,
    [1995](https://doi.org/10.1109/18.382009).
  - Normalized (mask-weighted) smoothing of sparse samples: H. Knutsson and C.-F. Westin,
    "Normalized and differential convolution", CVPR [1993](https://doi.org/10.1109/CVPR.1993.341081).
- **M2.** J.-S. Lee, "Digital image smoothing and the sigma filter", CVGIP 24,
  [1983](https://doi.org/10.1016/0734-189X(83)90047-6) (DOI as listed by the
  [ImageJ wiki](https://imagej.net/plugins/sigma-filter)); C. Tomasi and R. Manduchi, "Bilateral
  filtering for gray and color images", ICCV [1998](https://ieeexplore.ieee.org/document/710815).
  Same-color adaptive filter on Bayer data: STMicroelectronics,
  [EP 1289309](https://patents.google.com/patent/EP1289309B1/en), filed 2001-08-31. A table of
  offsets per 6x6 position: no source found.
- **M2b.** Guide from another image: G. Petschnigg and others, ACM TOG 23(3),
  [2004](https://doi.org/10.1145/1015706.1015777) (not on a mosaic). Raw values corrected using
  differences of another color's neighbors: Nokia,
  [US 6,904,169](https://patents.google.com/patent/US6904169B2/en), filed 2001-11-13. Guide from
  2x2 Bayer luminance: US 10,223,772 (row 1), priority 2016-03-22; no earlier one looked for.
- **M3.** A. Buades, B. Coll, J. M. Morel, Multiscale Modeling and Simulation 4(2),
  [2005](https://doi.org/10.1137/040616024). On mosaic data: P. Chatterjee, N. Joshi, S. B. Kang,
  Y. Matsushita, CVPR [2011](https://doi.org/10.1109/CVPR.2011.5995371); US 8,417,047 (row 2).
  Comparing only blocks of the same color arrangement: Danielyan and others, below. Shifts by (3,3)
  on X-Trans: no source found.
  - The application behind row 38, [EP 1749278 A2](https://patents.google.com/patent/EP1749278A2/en),
    published 2007-02-07, describes a camera whose processor applies patch-weighted averaging to
    "the signals acquired by the camera's sensor or sensors" (machine translation). It does not
    mention a color mosaic in the parts read.
  - J. Mairal and others, "Non-local sparse models for image restoration", ICCV
    [2009](https://www.di.ens.fr/~fbach/iccv09_mairal.pdf): groups similar patches, with a learned
    dictionary, and its abstract says it restores raw images. Only the first page was read.
- **M4.** K. Dabov, A. Foi, V. Katkovnik, K. Egiazarian, IEEE TIP 16(8),
  [2007](https://doi.org/10.1109/TIP.2007.901238). On mosaic data: A. Danielyan, M. Vehviläinen,
  A. Foi, V. Katkovnik, K. Egiazarian, "Cross-color BM3D filtering of noisy raw data", LNLA
  [2009](https://typeset.io/pdf/cross-color-bm3d-filtering-of-noisy-raw-data-1ulldiih5q.pdf)
  (blocks of one color configuration). PCA of CFA patches: L. Zhang, R. Lukac, X. Wu, D. Zhang,
  IEEE TIP 18(4), [2009](https://doi.org/10.1109/TIP.2008.2011384).
- **X1.** Color-noise removal on raw data through differences from a green reference, before
  demosaicing: Sony, [WO 2008/072406](https://patents.google.com/patent/WO2008072406A1/en),
  priority 2006-12-15, published 2008-06-19. See also US 6,904,169 (above).
- **Related, not read.** K. Hirakawa and T. Parks, "Joint demosaicing and denoising", IEEE TIP
  15(8), [2006](https://researchr.org/publication/HirakawaP06). Park and others, "A case for
  denoising before demosaicking color filter array data", Asilomar 2009
  ([PDF](https://ccrma.stanford.edu/~hskim08/files/pdf/Asilomar09_cfadenoise.pdf), unreadable to
  the fetch tool).

## Candidates

Patents that might cover an element of the design and might still be in force. Status is read from
Google Patents by the agent. Term ends are the dates Google Patents shows. In **Checked**, "agent"
means "agent (Google Patents), 2026-12-28" and "earlier" means "earlier note, agent (Google
Patents), 2026-12-28" (an earlier search for a demosaiced-RGB design on the same date).
"Priority / filing" gives one date where only one was seen or both are the same. Descriptions come
from page summaries, not from a claim comparison.

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 1 | US10223772B2, raw denoising by same-color patch distances, then bilateral filter with a guide | Algolux, now Qualcomm | 2016-03-22 / 2017-03-22 | 2037-03-22 | M2b, M3, E3b | [link](https://patents.google.com/patent/US10223772B2/en) | **In force** | earlier |
| 2 | US8417047B2, similar-patch weighted average on a raw image | Microsoft | 2011-03-01 | 2031-06-03 | E1, M3 | [link](https://patents.google.com/patent/US8417047B2/en) | **In force** | agent |
| 3 | CN110246089B, non-local means on Bayer data with stabilizing transform and noise add-back | Sunny Optical institute | 2018-03-07 | 2038-03-07 | E2, E3b, M3, E4 | [link](https://patents.google.com/patent/CN110246089B/en) | **In force** | agent |
| 4 | CN114519676B, Bayer denoising device with neighborhood similarity weights and noise add-back | Fullhan Microelectronics | 2022-02-15 | 2042-02-15 | M2, M3, E4 | [link](https://patents.google.com/patent/CN114519676B/en) | **In force** | agent |
| 5 | CN112884667B, Bayer noise reduction by same-channel neighborhood weights | Hunan Xingxin Microelectronics | 2021-02-04 | 2041-02-04 | M2, M3 | [link](https://patents.google.com/patent/CN112884667B/en) | **In force** | agent |
| 6 | US9454807B2, block grouping and shrinkage with a sensor noise profile; description covers CFA data | Spreadtrum | 2014-03-25 | 2034-03-25 | M4, E2b | [link](https://patents.google.com/patent/US9454807B2/en) | **In force** | agent |
| 7 | US9123103B2, 3D block-matching with assessed noise variance | Xueshan Technologies | 2013-12-26 | 2034-03-25 | M4 | [link](https://patents.google.com/patent/US9123103B2/en) | **In force** | agent |
| 8 | US9454806B2, collaborative filtering after recursive clustering of patches in tiles | Nvidia | 2014-01-21 / 2015-02-26 | 2035-01-20 | M4, M3 | [link](https://patents.google.com/patent/US9454806B2/en) | **In force** | agent |
| 9 | US8345971B2, CFA video: PCA denoising of similar blocks, then demosaicing | Hong Kong Polytechnic Univ. | 2010-06-28 | 2031-02-09 | E1, M4 | [link](https://patents.google.com/patent/US8345971B2/en) | **In force** | agent |
| 10 | US10643308B2, non-local means weights applied twice | GoPro | 2017-10-11 | 2037-10-11 | M3 | [link](https://patents.google.com/patent/US10643308B2/en) | **In force** | agent |
| 11 | US9489720B2, non-local means blended with the input by texture score | Intel | 2014-09-23 | 2035-05-09 | M3, E4 | [link](https://patents.google.com/patent/US9489720B2/en) | **In force** | agent |
| 12 | US9576346B2, non-local means with an edge-directed spatial filter | Tahoe Research (from Intel) | 2015-03-24 | 2035-07-11 | M3 | [link](https://patents.google.com/patent/US9576346B2/en) | **In force** | agent |
| 13 | US7929798B2, same-color average within a gain-based threshold | Micron | 2005-12-07 | 2027-09-20 | M2, E2b | [link](https://patents.google.com/patent/US7929798B2/en) | **In force** | agent |
| 14 | US8400534B2, same-color weighted average; second color through differences from estimates | Aptina | 2009-02-06 | 2031-12-05 | M2, M2b, X1 | [link](https://patents.google.com/patent/US8400534B2/en) | **In force** | agent |
| 15 | US8135237B2, Bayer noise removal before or during demosaicing by a count-indexed weight matrix | Aptina | 2008-02-25 | 2031-01-13 | E1, M2 | [link](https://patents.google.com/patent/US8135237B2/en) | **In force** | agent |
| 16 | US8160381B2, signal-dependent noise threshold from a noise model, used for aperture correction | Micron | 2006-08-30 | 2029-12-15 | E2, E3a | [link](https://patents.google.com/patent/US8160381B2/en) | **In force** | agent |
| 17 | US11816858B2, bilateral filter on raw data with an edge direction and interpolated other-color neighbors | Apple | 2021-02-10 | 2041-09-08 | M2, M2b | [link](https://patents.google.com/patent/US11816858B2/en) | **In force** | agent |
| 18 | US12225330B2, CFA denoising by local per-color averages and offset values | Samsung | 2021-04-29 / 2023-12-21 | 2041-11-19 | M2b, X1 | [link](https://patents.google.com/patent/US12225330B2/en) | **In force** | agent |
| 19 | US10848730B2, in-camera demosaicing with edge detection; luminance and chrominance images in dependent claims | Blackmagic Design | 2017-06-15 / 2018-06-13 | 2038-06-13 | X1 | [link](https://patents.google.com/patent/US10848730B2/en) | **In force** | agent |
| 20 | US9129393B2, Bayer chroma noise: central value corrected from per-color block means | STMicroelectronics | 2011-03-15 / 2012-03-15 | 2032-12-03 | X1 | [link](https://patents.google.com/patent/US9129393B2/en) | **In force** | agent |
| 21 | US8457433B2, filtering of sampled sub-images; Bayer claim with strong color and weak luminance filters | Texas Instruments | 2010-01-28 | 2031-07-22 | M1, M2, X1 | [link](https://patents.google.com/patent/US8457433B2/en) | **In force** | agent |
| 22 | US7957588B2, offset plus square-root space, processing, then inverse (Bayer description) | Nikon | 2004-07-07 / 2005-06-24 | 2028-08-25 | E3b | [link](https://patents.google.com/patent/US7957588B2/en) | **In force** | agent |
| 23 | US10719916B2, noise statistics from the image's own qualifying pixels, used for enhancement | Apple | 2018-08-02 | 2038-11-30 | E2a | [link](https://patents.google.com/patent/US10719916B2/en) | **In force** | agent |
| 24 | US8532373B2, joint noise filtering and edge enhancement in the Bayer domain, per-level thresholds | Texas Instruments | 2011-11-04 | 2032-03-12 | M1, E3a | [link](https://patents.google.com/patent/US8532373B2/en) | **In force** | earlier |
| 25 | US9479744B2, Bayer shot-noise table and flatness test | Samsung | 2012-11-22 / 2013-11-13 | 2034-07-19 | E2b | [link](https://patents.google.com/patent/US9479744B2/en) | **In force** | earlier |
| 26 | US8310567B2, noise models of a Bayer sensor | Samsung, Hanyang Univ. | 2009-11-03 / 2010-04-30 | 2031-03-10 | E2 | [link](https://patents.google.com/patent/US8310567B2/en) | **In force** | earlier |
| 27 | US12254603B2, wavelet threshold computed from flat blocks | Google | 2020-05-19 | 2041-06-15 | E2a, M1 | [link](https://patents.google.com/patent/US12254603B2/en) | **In force** | earlier |
| 28 | US7983511B1, to a signal-independent noise space, edge-preserving filter, back | Adobe | 2010-11-29 | 2030-11-29 | E3b, M2 | [link](https://patents.google.com/patent/US7983511B1/en) | **In force** | earlier |
| 29 | US8249341B2, noise removal in a work space, strength set by a ratio of gradation differentials | Nikon | 2007-02-28 / 2009-08-27 | 2029-03-07 | E3a | [link](https://patents.google.com/patent/US8249341B2/en) | **In force** | earlier |
| 30 | US9710896B2, chroma noise filter; raw mode with same-color bilateral or non-local means | Apple | 2012-05-31 / 2015-07-10 | 2032-06-23 | M1, M2, M3, X1 | [link](https://patents.google.com/patent/US9710896B2/en) | **In force** | earlier |
| 31 | US9142012B2, chroma noise reduction with a sparse filter and noise threshold | Apple | 2012-05-31 | 2033-11-24 | M1, M2, X1 | [link](https://patents.google.com/patent/US9142012B2/en) | **In force** | earlier |
| 32 | US9135681B2, chroma low-pass weighted by dynamic range | STMicroelectronics | 2011-09-09 / 2012-09-10 | 2033-03-18 | X1 | [link](https://patents.google.com/patent/US9135681B2/en) | **In force** | agent |
| 33 | US8244034B2, noise removal on multiresolution images, luminance and chrominance | Nikon | 2006-03-31 / 2008-08-25 | 2029-04-23 | M1 | [link](https://patents.google.com/patent/US8244034B2/en) | **In force** | earlier |
| 34 | US8369640B2, noise separation that excludes a fine edge component | Nikon | 2007-02-02 / 2009-07-24 | 2030-02-16 | M1, E4 | [link](https://patents.google.com/patent/US8369640B2/en) | **In force** | earlier |
| 35 | US7778484B2, wavelet coefficients changed by energy across scales | Seiko Epson, now 138 East LCD | 2007-01-05 | 2029-06-18 | M1 | [link](https://patents.google.com/patent/US7778484B2/en) | **In force** | earlier |
| 36 | US8599289B2, details layer added back to a denoised image | Nikon | 2008-09-24 | 2029-10-27 | E4 | [link](https://patents.google.com/patent/US8599289B2/en) | **In force** | earlier |
| 37 | EP2174289B1, denoise a raw image, apply a neighborhood transform, re-introduce noise | DxO Labs | 2007-08-07 / 2008-08-07 | 2028-08-07 | E1, E4 | [link](https://patents.google.com/patent/EP2174289B1/en) | | status ambiguous: Google Patents shows "Not-in-force", which maps to no Status value |
| 38 | US8253825B2, the Buades-Coll-Morel non-local means patent | Balearic Islands Univ., CNRS, ENS | 2004-05-05 / 2005-04-13 | 2027-12-22 | M3 | [link](https://patents.google.com/patent/US8253825B2/en) | **Lapsed (fees)** | agent |
| 39 | US8139650B2, fast patch-distance noise reduction | Caltech | 2009-08-07 | 2030-11-06 | M3 | [link](https://patents.google.com/patent/US8139650B2/en) | **Lapsed (fees)** | agent |
| 40 | US8295595B2, raw values referred to green, denoised, converted back, then demosaiced | Sony | 2006-12-15 / 2007-09-20 | 2030-07-14 | E1, M2b, X1 | [link](https://patents.google.com/patent/US8295595B2/en) | **Lapsed (fees)** | agent |
| 41 | US8456544B2, Bayer noise reduction with rebuild from R-G and B-G differences | Olympus | 2007-08-13 / 2010-02-11 | 2029-07-06 | X1 | [link](https://patents.google.com/patent/US8456544B2/en) | **Lapsed (fees)** | agent |
| 42 | US8345130B2, CFA denoising by weighted same-channel and cross-channel differences | Kodak | 2010-01-29 | 2031-07-10 | M2, M2b, X1 | [link](https://patents.google.com/patent/US8345130B2/en) | **Lapsed (fees)** | agent |
| 43 | US8295631B2, two-stage (iterative) form of row 42 | Kodak | 2010-01-29 | 2031-04-24 | M2, X1 | [link](https://patents.google.com/patent/US8295631B2/en) | **Lapsed (fees)** | agent |
| 44 | US8693801B2, neighbor selection from a noise-model distribution | Panasonic | 2010-09-28 / 2011-09-15 | 2032-01-30 | E2, M2 | [link](https://patents.google.com/patent/US8693801B2/en) | **Lapsed (fees)** | agent |
| 45 | US10210600B2, method of removing noise from image data (claims not seen) | Samsung | 2016-03-15 / 2017-02-17 | 2037-03-19 | M3 | [link](https://patents.google.com/patent/US10210600B2/en) | **Lapsed (fees)** | agent |
| 46 | US9159121B2, grouped blocks denoised by PCA with a noise table | Signal Processing Inc. | 2014-02-18 | 2034-02-18 | M4, E2a | [link](https://patents.google.com/patent/US9159121B2/en) | **Lapsed (fees)** | agent |
| 47 | US8731281B2, wavelet thresholding on mosaic data and similar patches | Sony | 2011-03-29 | 2032-08-17 | M1, M4 | [link](https://patents.google.com/patent/US8731281B2/en) | **Lapsed (fees)** | agent |
| 48 | US9262808B2, collaborative filtering with a noise variance map | Mitsubishi Electric | 2013-02-07 | 2033-07-23 | M4, E3a | [link](https://patents.google.com/patent/US9262808B2/en) | **Lapsed (fees)** | earlier |
| 49 | US8280185B2, wavelet-domain noise model, raw data before demosaicing | Microsoft | 2008-06-27 | 2031-06-20 | M1, E2 | [link](https://patents.google.com/patent/US8280185B2/en) | **Lapsed (fees)** | agent |
| 50 | US7586525B2, noise reduction before and after interpolation, per band | Fujifilm | 2004-08-23 / 2005-08-22 | 2027-03-17 | E1, M1 | [link](https://patents.google.com/patent/US7586525B2/en) | **Lapsed (fees)** | earlier |
| 51 | US10902558B2, multiscale raw denoising with noise estimation | GoPro | 2018-05-18 | 2038-12-25 | M1, E2a | [link](https://patents.google.com/patent/US10902558B2/en) | **Lapsed (fees)** | earlier |
| 52 | US9185376B2, Bayer noise reduction on pyramid levels | Samsung | 2012-06-29 / 2013-05-07 | 2033-07-23 | M1, M2 | [link](https://patents.google.com/patent/US9185376B2/en) | **Lapsed (fees)** | earlier |
| 53 | US8711249B2, per-band thresholds from a camera noise model table | Sony | 2007-03-29 | 2031-01-04 | E2b, M1 | [link](https://patents.google.com/patent/US8711249B2/en) | **Lapsed (fees)** | earlier |
| 54 | US7889943B1, noise profile from wavelet subbands | Picture Code | 2005-04-18 / 2006-04-18 | 2028-12-24 | E2a | [link](https://patents.google.com/patent/US7889943B1/en) | **Lapsed (fees)** | earlier |
| 55 | US8482625B2, noise level from color correlation, possibly on CFA data | HP | 2005-11-16 | 2032-03-17 | E2a | [link](https://patents.google.com/patent/US8482625B2/en) | **Lapsed (fees)** | agent |

Expired by term (filing date + 20 years, plus any printed term adjustment, is in the past), listed
for completeness and needing no check. Dates are from Google Patents:

- [US 8,427,559](https://patents.google.com/patent/US8427559B2/en), Buades-Coll-Morel, filed 2012-06-22 as a later case of the 2005-04-13 filing, end 2025-04-13: non-local means.
- [US 7,369,165](https://patents.google.com/patent/US7369165B2/en) (end 2024-12-12), [US 8,013,917](https://patents.google.com/patent/US8013917B2/en) (2024-04-14), [US 8,675,104](https://patents.google.com/patent/US8675104B2/en) (2023-12-25) and [EP 1289309](https://patents.google.com/patent/EP1289309B1/en) (2021-08-31), STMicroelectronics, priority 2001-08-31: same-color adaptive Bayer filter.
- [US 8,442,345](https://patents.google.com/patent/US8442345B2/en) and [US 8,391,629](https://patents.google.com/patent/US8391629B2/en), Micron, divisionals of the 2006-08-30 filing, end 2026-08-30: noise-model thresholds.
- [US 6,934,056](https://patents.google.com/patent/US6934056B2/en), Kodak, filed 2002-12-31, end 2019-08-16: CFA noise tables.
- [US 6,904,169](https://patents.google.com/patent/US6904169B2/en), Nokia, filed 2001-11-13, end 2023-07-13: cross-color adjustment on raw data.
- [US 6,781,625](https://patents.google.com/patent/US6781625B2/en), Fujifilm, filed 2003-03-14, end 2023-03-14: two-threshold noise reducer.
- [US 7,352,911](https://patents.google.com/patent/US7352911B2/en), HP, filed 2003-07-31, end 2025-12-09: bilateral filter.
- [US 7,418,130](https://patents.google.com/patent/US7418130B2/en), HP, filed 2004-04-29, end 2026-05-31: joint denoising and interpolation.
- [US 7,257,271](https://patents.google.com/patent/US7257271B2/en), Kodak, filed 2003-12-17: pyramid color-noise reduction (from the earlier note).
- [US 6,621,937](https://patents.google.com/patent/US6621937B1/en), Kodak, priority 1999-10-08 (filing date not read): chroma blotch removal.

## Claim analysis

Every independent claim of the 36 in-force rows was compared with the design. Quotes are from Google
Patents' text, which may contain OCR errors. Chinese claims are quoted from its machine translation.
"Met" means that the words fit, nothing more. A program on a desktop computer is taken to meet
"system", "device", "processor" and "medium" claims. Prior art is listed by date only; whether it
affects a patent's validity is not judged.

### Patents that read or are unclear

**Row 2, US8417047B2 (Microsoft, priority 2011-03-01): Reads on M3.** Claim 1:

| Element | Design |
|---|---|
| "receiving a raw digital image comprising pixel information" | Met: E1. The description includes any "single sensor and a color filter array" |
| "identifying a first patch comprising a plurality of pixels" | Met: the 5x5 pixels around p |
| "identifying a plurality of patches similar to said first patch" | Met, with an argument: M3 takes every patch in a fixed set of shifts and lets the weight fall with distance. Claim 16 removes patches that fail a "similarity threshold" from this same plurality, which suggests that no prior selection is needed |
| "for each of said plurality of patches, determining a similarity" | Met: m, the mean of e |
| "determining a weighted average for said plurality of patches based on said similarity" | Met: M3 averages center pixels only, and so does the description ("the vectorized center nodes of the similar patches") |
| "using said weighted average to determine a denoised version of said raw digital image" | Met: the denoised mosaic, before E4 |

- Claim 11 (system) has the same steps: Reads. Claim 18 also needs "Bayer filtered pixel
  information", which X-Trans is not; claims 1 and 11 have no such limit.
- **M2b: Unclear.** Decided by whether comparing two local means is "determining a similarity between"
  patches. **M1, M2, M4, X1: Does not read.** M2 compares single pixels, not patches. M1 and X1
  compare no patches. M4 shrinks coefficients; it has no "weighted average ... based on said
  similarity".
- Earlier prior art: Buades and others (2005) and row 38 (priority 2004-05-05) for the patch average;
  Danielyan and others (2009) for comparing same-arrangement mosaic blocks. Chatterjee and others
  (2011) is not shown to be earlier.

**Row 16, US8160381B2 (Micron, priority 2006-08-30): Unclear on E3a with M3, M2 or M2b.** Claim 3,
the only independent claim without "aperture correction":

| Element | Design (M3) |
|---|---|
| "receiving a target pixel signal and at least one neighboring pixel signal" | Met: x(p) and x(p+s) |
| "formulating a dynamic noise signal based at least in part on a value of the target pixel signal and pixel processing system noise" | Met: v(p) + v(p+s), where b is the signal-independent noise |
| "controlling a noise reduction operation using a noise adjustment signal" formed from the noise signal and both pixels | Met if the weight is the "noise adjustment signal" |
| "subtractively combining the target pixel signal and the at least one neighboring pixel signal" and relating the result to the noise signal | Met: (x(p) - x(p+s))^2 divided by v(p) + v(p+s) |
| "a threshold (T AP )" equal to "Y pixel *k Npixel +Y surround *k Nsurround +T N0" | **Unclear.** v(p) + v(p+s) = a x(p) + a x(p+s) + 2b has this form. But it is a variance dividing a squared difference, not plainly a "threshold", and x is smoothed first |
| "Y Pixel is a luminance component of the target pixel signal" | **Unclear.** The design uses one-color sensor values. The description says that Ypixel "can be replaced by the pixel value itself", but the claim says luminance |

- **M2 and M2b: Unclear**, more weakly: sigma is the center's own, so a neighbor's term enters only
  through the smoothing of x. **M1, M4: Does not read:** no such formula (M1's threshold is k times a
  square root).
- Claims 1, 4 and 6 do not read: no "aperture correction". Claim 1's formula, (|Yd| - T) k sgn(Yd),
  resembles M1's soft threshold, so M1 must not also sharpen.
- E3b avoids this claim, since no signal-dependent term remains, but brings in row 22. Earlier prior
  art: US 6,934,056 (2002), Lee (1983).

**Row 18, US12225330B2 (Samsung, priority 2021-04-29): Reads on X1 and M1; Unclear on E3a, M2, M2b, M3
and M4.** Claim 18, the broadest:

| Element | X1 | Leading design |
|---|---|---|
| "A device for reducing noise in an input image corresponding to a color filter array" | Met; the description allows "program instructions" and other arrays | Met |
| "set, as a local window ... a target pixel and neighboring pixels adjacent to the target pixel", and "provide color pixel values" for them | Met: the local-mean window | Met: the window that smooths x (E3a) |
| "generate local color average values by averaging, color by color, the color pixel values" | Met: local means of red, green and blue | **Unclear.** E3a and M3 average only the target's own color at each pixel. Decided by whether averages of every color in the window are needed |

- **M1** reads on claim 18 because its smoothing gives a local average of each color at every pixel,
  if a weighted average counts as "averaging". **M2, M2b, M3 and M4** are unclear for the same reason
  as the leading design. E2a alone has no such average.
- Claim 1 adds "offset color pixel values" for the target and its neighbors, then adjusts the target
  "based on the offset color pixel values". The leading design has none. X1 is **Unclear**: the order
  is not fixed. If X1 corrects the samples before M2 or M3 averages them, the words come close; if it
  runs last, they are not met.
- Claim 13 also needs "an edge detector configured to generate edge information": not in the design.
- Earlier prior art is plentiful for claim 18: dcraw (2007) and darktable's X-Trans code (2014) smooth
  each color; Sony's WO 2008/072406 uses color differences; row 20 (priority 2011-03-15) claims a mean
  per color channel of a raw block.

**Row 36, US8599289B2 (Nikon, priority 2008-09-24): Unclear on the E4 blend, with any method.** Claim 7:

| Element | Design |
|---|---|
| "capturing an image of a scene, the image including noise" | Done by the user's camera, not by Cahun |
| "generating a de-noised image from the captured image using a de-noising algorithm" | Met: M1 to M4 |
| "computing a base layer from the captured image and the de-noised image" | **Unclear.** The design computes no such layer. But its output equals the claimed result for a base layer of (1 - q) denoised + q input |
| "computing a details layer by subtracting the base layer from the captured image" | Not computed as such; (1 - q)(input - denoised) is equivalent |
| "generating the adjusted image by merging the details layer and the de-noised image" | Met in effect: output = denoised + (1 - q)(input - denoised) |

- Claim 8 adds joint bilateral filtering, so claim 7's base layer is not limited to that. Claim 1 does
  not read: it needs "joint bilateral filtering on both the de-noised image and the captured image".
- The other form of E4 (q multiplies sigma) makes no blend and does not read. No earlier prior art for
  blending is in the note. The description could not be fetched.

**Row 22, US7957588B2 (Nikon, priority 2004-07-07): Reads on E3b with E2b; Unclear on E3b with E2a. Not
on the leading design (E3a).** Claim 15, a program medium:

| Element | Design (E3b + E2b) |
|---|---|
| "converting each of linear gradation image signals ... to a nonlinear gradation image signal in an image processing space" | Met: the square root |
| "a predetermined image processing with image signals corresponding to a plurality of pixels" | Met: any of M1 to M4 |
| "converting the image signals ... to linear gradation image signals in an output color space" | Met: the inverse, if sensor color counts as an output color space |
| "altering nonlinear gradation characteristics in correspondence to an imaging sensitivity setting" | Met: a and b come from a table by ISO. **Unclear** with E2a, where they follow the photo's noise |

- Claim 3 (apparatus) has the same elements. Claims 1 and 11 need an added "predetermined positive
  quantity" that is later subtracted. The generalized Anscombe root has such an offset; its exact
  unbiased inverse does not subtract the same amount: Unclear. Claim 2 needs a "common color component
  signal for each pixel", which is interpolation: does not read.
- Earlier prior art: Anscombe (1948). dcraw's square root (2007) is later than the priority date.

**Row 7, US9123103B2 (Xueshan, priority 2013-12-26): Reads on M4. Not on the leading design.** Claim 1:

| Element | Design (M4, CFA-BM3D form) |
|---|---|
| "selecting one reference patch" from "a noisy image" | Met: a mosaic patch |
| "determining assessed noise variance associated with a patch set", from its "noise variance" or "content characteristics" | Met: E2 and E3a |
| "transforming the patch set into frequency domain" | Met by BM3D's transform. Unclear for PCA or SVD, which are not plainly a "frequency domain" |
| "applying noise reduction to the patch set in the frequency domain according to the assessed noise variance" | Met: the shrinkage |
| "inverse transforming the patch set back to spatial domain" | Met |

- Claim 21 (apparatus) adds grouping and aggregation, which M4 has: Reads. Claims 15 and 22 transform a
  single patch and derive its variance "according to at least one of the frequency coefficients", which
  M4 does not. M1, M2 and M3 do not transform patches.
- Earlier prior art: Dabov and others (2007); Danielyan and others (2009), on mosaic data.

### Close misses on the leading design

All **Does not read**. Each names the element that keeps the design out, so a change there reopens it.

- **Row 1, US10223772B2.** Every claim needs "a first plurality of pixel patches", each "containing the
  first pixel (p)"; M3 compares one 5x5 patch per pixel. It also needs a second stage, "applying a
  Bilateral Filter method with the multi-dimensional guide"; M3 has one pass and no guide. M2b has a
  guide but not the patch-distance stage before it. With E3b: the same.
- **Row 3, CN110246089B.** Steps met: noise values per color, non-local means on raw data, and adding
  back a reduced part of the removed noise (the E4 blend does this). Missing from all three independent
  claims (1, 8, 9): a "rectangular image block" for red and blue but a "diamond image block" for green
  (M3 uses 5x5 for every color); also "variance-stabilized forward transformation" (only E3b has it).
  Priority 2018-03-07.
- **Row 4, CN114519676B.** Missing: "8 different types of neighborhoods", "local texture information"
  used for "correcting the weight", and a "local noise adding back ratio corresponding to each pixel"
  (q is one number). Claim 15 (method) uses the same units. Priority 2022-02-15.
- **Row 5, CN112884667B.** Missing: a pixel outside its neighbors' range is "a dead pixel" given "dead
  pixel removing processing", and domains made of the 8 nearest same-color pixels (M3 uses all colors in
  5x5). Claim 8 is the same. M2 and M2b: no dead-pixel step. Priority 2021-02-04.
- **Row 10, US10643308B2.** All claims "apply the set of weights to the first denoised image to obtain a
  second denoised image". M2 and M3 run one pass.
- **Row 11, US9489720B2.** All claims need "a texture score" and a blend with the input "inversely with
  the level of texture". q is the same everywhere. M3's rule for the center pixel shifts the balance
  in textured areas, but through patch weights; the description calls the texture score "independent
  of patch weighting computations" and defines it as a dispersion.
- **Row 12, US9576346B2.** All claims need "an edge metric" that sets the "directionality of a spatial
  filter function". No option has one.
- **Row 21, US8457433B2.** Claims 1 and 14 need "generating a plurality of sub-images", every m-th column
  and n-th row, each filtered and then merged. M3's shifts all lie on a grid of step 3, but no
  sub-images are made and the weights come from the full mosaic. Splitting the mosaic into nine such
  images to run faster would remove most of this difference. Claim 8 also needs the "Bayer domain" and
  a "luminance recovery factor map".
- **Row 23, US10719916B2** (E2a). Claim 1 needs image features with "frequency signatures", claim 11
  "recognizing one or more frequency bands", claim 17 that "the noise statistics corresponds to image
  features in the image". E2a measures noise only and finds no features.
- **Row 26, US8310567B2** (E2a, E2b). Claims 1 and 11 need separate "dark-current", "shot" and
  "fixed-pattern" noise models, from a "Bayer domain signal". E2 has one line, a x + b, and no
  fixed-pattern term.
- **Row 27, US12254603B2** (E2a, M1). Claims 1 and 11 find flat blocks in wavelet subbands "at a
  plurality of levels" and keep "blocks that are common to respective flat regions". E2a's r is like
  one Haar subband and its low quantile favors flat areas, but there is one level and no common set.
  M1 must take its thresholds from the model, not from flat blocks of its own levels.
- **Row 34, US8369640B2** (E4). All claims need "executing edge detection on the temporary noise-free
  image" and "excluding the fine edge component" from the removed noise. E4 scales it evenly.

### Other options

All **Does not read**.

- **Row 13, US7929798B2** (M2, E2b). All claims use "values of previously de-noised, same-color
  neighboring pixels", and a "less than or equal to the noise amplitude threshold" test. M2 must read
  only the original mosaic, never its own output in place; its weights are smooth.
- **Row 14, US8400534B2** (M2, X1, E2b). Claims 1, 6 and 21 need a "weighted average of a plurality of
  difference and sum values" of the two colors. X1 uses differences and no sums. Claim 23 computes a
  noise floor and coefficient from read noise, conversion gain and saturation; E2b holds measured
  values. Building the table by that formula would need a new look.
- **Row 15, US8135237B2** (M2). Claims need a "Bayer patterned pixel array" and a "weight matrix" row
  chosen by a "count" of small differences. M2 has neither count nor matrix.
- **Row 17, US11816858B2** (M2, M2b). Claims need "an edge direction" and neighbors of another color
  "determined by interpolating". M2 averages same-color pixels only and M2b has no edge direction.
- **Row 19, US10848730B2** (X1). Claims 1 and 11 are "in a camera" and need demosaicing with "edge and
  line detection". X1 does no demosaicing.
- **Row 20, US9129393B2** (X1). Claims 1 and 12 replace a pixel only when it exceeds the other colors'
  means and its own color's mean does not. X1's correction has no such condition.
- **Rows 30 and 31, US9710896B2 and US9142012B2** (X1, M2, M3). Every independent claim works on "YCC"
  image data. The raw mode is only in the description. X1 works on the mosaic and has no "sparse
  filter" with a two-component "noise threshold".
- **Row 32, US9135681B2** (X1). Claims need "dynamic ranges" of chrominance and luminance signals to
  set a "weighting coefficient". X1 has none.
- **Row 6, US9454807B2** (M4). Claim 1 needs "clean patches" from "a second image without the noise
  profile"; claim 11 needs "estimating a patch type" and a mean "RGB value". M4 has neither.
- **Row 8, US9454806B2** (M4, M3). Claims need tiles and dividing patches "recursively until a size of
  a cluster is below a threshold value". Neither option clusters.
- **Row 9, US8345971B2** (M4). Claims are for "video", with "adjacent CFA frames". One photo only.
- **Row 24, US8532373B2** (M1). Claims need "computing joint luminance coefficient arrays" from four
  Bayer channels. M1 treats each color alone.
- **Row 33, US8244034B2** (M1, X1). Its 19 independent claims remove or extract noise from the
  "low-frequency image" as well as the high-frequency ones, or take in separate luminance and
  chrominance images. M1 thresholds details only, and the input is a mosaic. X1 with claim 25 is the
  nearest: it needs "an original chrominance component image" as input.
- **Row 35, US7778484B2** (M1). Claims need the "FeatureEnergy" formula across scales. M1 uses a plain
  soft threshold.
- **Row 25, US9479744B2** (E2b). Claims 1 and 13 need "a flatness of the Bayer image signal" and a choice
  of "strong" or "weak low pass filter". The design has neither.
- **Row 28, US7983511B1** (E3b). All claims identify "detail pixels and non-detail pixels" and apply a
  "different filter" to each. Every method here treats all pixels alike.
- **Row 29, US8249341B2** (E3a). Claims 1, 16 and 20 need a "ratio between a differential of" output and
  work space gradation characteristics. The design uses none.

### Rows that are not in force or have no status

No verdict is needed; read for context only.

- **Row 37, EP2174289B1.** Claims add processed noise back after a step such as demosaicing
  ("introducing the transformed noise object into the transformed object"). E4 blends before
  demosaicing, so the step is absent.
- **Row 38, US8253825B2.** Its claims need a distance averaged over several nested window sizes; M3 uses
  one size.

## Search log

All on 2026-12-28. "GP" is a web search restricted to patents.google.com, "Web" an unrestricted one,
"ext" the extended mode. Each returns about ten links with no total. "Row" means the table above.

| Database | Query | Date | Hits | Result |
|---|---|---|---|---|
| GP | X-Trans CFA noise reduction before demosaicing Fujifilm mosaic 6x6 | 2026-12-28 | ~10 | rows 1, 20, 32; no Fujifilm X-Trans patent |
| GP | non-local means denoising Bayer CFA raw before demosaicing | 2026-12-28 | ~10 | rows 1, 3 |
| GP | BM3D block matching collaborative filtering CFA raw Tampere Foi Noiseless Imaging | 2026-12-28 | ~10 | row 6 |
| GP | bilateral filter Bayer raw same color signal dependent noise threshold sigma filter | 2026-12-28 | ~10 | rows 13, 30; US7369165 |
| GP | color noise reduction CFA domain low-frequency chroma blotch color difference local means | 2026-12-28 | ~10 | rows 20, 32; US6621937 |
| GP | signal-dependent noise model from single raw image, variance linear in intensity | 2026-12-28 | ~10 | no new row |
| GP | generalized Anscombe stabilizing transform raw denoising inverse before demosaicing | 2026-12-28 | ~10 | rows 3, 49 |
| GP | wavelet denoising each color plane of mosaic before interpolation, per-level threshold | 2026-12-28 | ~10 | rows 49, 55 |
| GP | PCA SVD denoising CFA before demosaicking similar blocks | 2026-12-28 | ~10 | rows 9, 46 |
| GP | non-Bayer CFA noise reduction same color weighted average pattern offsets | 2026-12-28 | ~10 | US6934056 |
| Web | Buades Coll Morel non-local means US patent | 2026-12-28 | ~10 | row 38 |
| GP ext | Fujifilm raw noise reduction same color difference 6x6 | 2026-12-28 | ~10 | no new row |
| GP ext | Bayer noise table ISO same-color weights Canon Nikon Sony | 2026-12-28 | ~10 | no new row |
| GP ext | Apple raw non-local means same color patch differences | 2026-12-28 | ~10 | rows 12, 30 |
| GP ext | Qualcomm Samsung Omnivision raw denoise luminance-guided joint bilateral | 2026-12-28 | ~10 | row 1; US11763423 (neural) |
| GP ext | grouping similar blocks mosaic transform shrinkage CFA-aligned matching | 2026-12-28 | ~10 | rows 7, 9 |
| Web | cross-color BM3D Danielyan 2009; Park 2009 denoising before demosaicking; darktable X-Trans raw denoise | 2026-12-28 | ~10 each | prior art |
| darktable on GitHub | `rawdenoise.c` history to 2015-01-01; commit f2a3c5b | 2026-12-28 | | prior art |
| GP | Micron Aptina Bayer same color noise threshold | 2026-12-28 | ~10 | row 13 |
| GP | Kodak sparse CFA same color noise threshold | 2026-12-28 | ~10 | US6934056 |
| GP ext | Adobe Google raw noise profile ISO shot read single frame | 2026-12-28 | ~10 | row 53; US8493473 |
| GP | DxO noise model raw before demosaicing | 2026-12-28 | ~10 | rows 37, 49 |
| GP | cross-color filtering raw block matching Nokia | 2026-12-28 | ~10 | row 6 |
| GP | CN Bayer denoising non-local means wavelet (拜耳 原始图像 降噪 非局部均值 同色像素) | 2026-12-28 | ~10 | rows 3, 4, 5 |
| GP ext | Texas Instruments Intel Nvidia non-local means Bayer | 2026-12-28 | ~10 | rows 8, 11 |
| Web ext | Fujifilm 6x6 raw noise reduction Hayashi Tanaka | 2026-12-28 | ~10 | no new row |
| GP | 富士フイルム モザイク画像 ノイズ低減 同色画素 6×6 デモザイク前 | 2026-12-28 | ~10 | no new row |
| GP ext | noise level from raw same color differences, intensity bins, line fit | 2026-12-28 | ~10 | row 55 |
| GP ext | low-frequency color noise R-G B-G correction added back before interpolation | 2026-12-28 | ~10 | row 21 |
| GP ext | undecimated wavelet on raw color planes Nikon Olympus Canon | 2026-12-28 | ~10 | no new row |
| GP ext | Canon color filter array similarity weights raw non-local | 2026-12-28 | ~10 | no new row |
| GP ext | Sony RAW same color weighted noise reduction ISO | 2026-12-28 | ~10 | row 40 |
| GP | Hong Kong Polytechnic PCA CFA denoising patent | 2026-12-28 | ~10 | row 9 |
| GP ext | Samsung raw multi-scale color noise Bayer pyramid | 2026-12-28 | ~10 | row 52 |
| GP | Google Hasinoff noise model raw single image denoise | 2026-12-28 | ~10 | no new row |
| Web and GP | X-Trans noise reduction patent, RawTherapee, Capture One, Iridient; X-Trans Markesteijn 6x6 offsets | 2026-12-28 | ~10 each | row 18; no X-Trans patent |
| GP ext | quad Bayer non-Bayer mosaic noise reduction before demosaic | 2026-12-28 | ~10 | no new row |
| GP | raw spatial noise filter luminance difference Apple 2013 | 2026-12-28 | ~10 | no new row |
| GP | patch similarity raw Bayer weights, citations of US8417047 | 2026-12-28 | ~10 | no new row |
| GP ext | similar-region weighted average CFA Canon Panasonic Olympus Casio; raw patch search Canon Panasonic | 2026-12-28 | ~10 each | no new row |
| GP ext | Fujifilm mosaic noise reduction same color direction weights | 2026-12-28 | ~10 | no new row |
| GP | square root transform raw Bayer filter inverse before demosaicing | 2026-12-28 | ~10 | no new row |
| GP | user slider blend original and denoised mosaic | 2026-12-28 | ~10 | row 37 |
| GP ext | Nikon Ishiga CFA noise reduction before interpolation | 2026-12-28 | ~10 | row 34; lead to row 22 |
| Web and GP | Ishiga application 11/631,170 (two queries) | 2026-12-28 | ~10 each | row 22; US8036457, US8194984 (not triaged in) |
| Web ext and GP | Foi Maggioni Noiseless Imaging raw patent (two queries) | 2026-12-28 | ~10 each | US9635220 (video) |
| Web | Egiazarian Katkovnik Foi Dabov Nokia block matching patent | 2026-12-28 | ~10 | none seen |
| GP ext | non-local means shifts by CFA pattern period | 2026-12-28 | ~10 | row 39 lead |
| GP | denoising CFA images using weighted pixel differences | 2026-12-28 | ~10 | rows 42, 43 |
| GP ext | OmniVision Marvell Qualcomm raw Bayer noise reduction | 2026-12-28 | ~10 | no new row |
| GP ext | Bayer chroma noise color difference Kodak Hamilton Adams | 2026-12-28 | ~10 | no new row |
| GP | transform-domain denoising of mosaic, DCT blocks | 2026-12-28 | ~10 | no new row |
| GP ext | different strength red blue wider window before interpolation 2018-2022 | 2026-12-28 | ~10 | no new row |
| GP ext | noise variance linear in intensity fitted from image, granted US | 2026-12-28 | ~10 | no new row |
| Web | prior art: Hirakawa-Parks; Zhang PCA; Mäkitalo-Foi; Lee and Tomasi (two); Hirakawa-Wolfe; Foi 2008; Dabov and Buades; Chatterjee 2011; Kalevo-Rantanen; Knutsson-Westin; Murtagh-Starck; Petschnigg; dcraw | 2026-12-28 | ~10 each | see Prior art |
| Citation lists on GP pages | US10223772, US9129393, US7929798, US8417047, US7369165, US8280185, US8345130, US8400534 | 2026-12-28 | | rows 42, 43, 45, 23; partial, see below |
| Crossref | 10.1109/TIP.2007.901238, 10.1137/040616024, 10.1117/12.463440 | 2026-12-28 | | loaded |
| dcraw | dcraw.c (parts at offsets 0, 100000, 150000, 250000) | 2026-12-28 | | prior art |
| GP page | status fetched for every row marked "agent", and for EP1749278A2, US7369165, EP1289309B1, US8013917, US8675104, US8427559, US6934056, US6904169, US6781625, US7352911, US7418130, US8442345, US8391629 | 2026-12-28 | | loaded |
| GP page | also read and left out: US7580589, US8054348, US8493473, US8358319, US8873847, US8279306, US9407938, US11763423, US9635220, US8036457, US8194984, US8145014, US7710470, US8000523, US8164661, US10417749, US8031963, US7558423, US20120154596, US20160277721, US20100092082, US20160098820, US20080056607, US20050244052, US20120224789, US20180367775, US20190108622, US20220254050, CN102742280A, WO2006006373, WO2008072406 | 2026-12-28 | | loaded |
| GP page text | full claims of the 36 in-force rows and rows 37, 38, saved as text by the coordinating session and read in full for Claim analysis | 2026-12-28 | | loaded |
| GP page | description passages, through a summarizing tool: US8417047, US8160381, US12225330, US10719916, US9489720, US7957588 (the last four cut at 100,000 characters) | 2026-12-28 | | loaded |

Refused or failed:

- Description of US8599289 (row 36): Google Patents answered with an anti-bot page, and
  freepatentsonline.com with HTTP 403. Not read.
- Google Patents `EP1749278B1`: HTTP 404.
- Crossref: HTTP 429 for 10.1016/0734-189X(83)90047-6, 10.1109/ICCV.1998.710815,
  10.1109/CVPR.1993.341081 and 10.1006/gmip.1995.1014; HTTP 400 for a repeat of the ICCV one.
- The Park 2009 PDF came back as binary and could not be rendered.

## Open uncertainties

**What a person must decide:**

1. **Row 2 and M3.** Drop M3, seek legal advice or a license, or accept the risk through `flag-risk`.
   Is M3's fixed set of shifts "identifying a plurality of patches similar"?
2. **Row 16 and E3a.** Are raw one-color values a "luminance component", and is a variance that divides
   a squared difference a "threshold"?
3. **Row 18, claim 18.** Does averaging only the target's own color meet "color by color"? If so, it
   touches nearly any same-color filter. X1 and M1 meet it either way.
4. **Row 36 and the E4 blend.** Is a plain blend a "base layer" and "details layer"? The description
   should be read. Using q to scale sigma avoids the question.
5. **Row 22**, only if E3b is wanted: is sensor color an "output color space"?
6. **Row 37:** its status (below).
7. Whether to finish the search before deciding.

**For a human to look up:** row 37, EP2174289B1 (DxO). The European register would show whether it
is in force in any country.

**Search limits.** The candidate search is **unfinished for every element**: new numbers were still
appearing when it stopped, at a working size set by the request.

- Not searched: Espacenet, USPTO full-text search, J-PlatPat, CNIPA, KIPRIS, and any CPC
  classification search. Japanese, Korean, Chinese and European counterparts were not listed family
  by family.
- Citation lists were followed only for the eight patents in the Search log, and the page tool cut
  most long pages, so those lists may be incomplete.
- Fujifilm was searched by keyword only, in English and Japanese. No Fujifilm X-Trans noise
  reduction patent turned up; that is not evidence that none exists.
- Thinly searched: E1 (negative values), E2a, E4 (blend), the offset table of M2, X1 outside Bayer
  chroma filters, and pattern-preserving shifts of M3 and M4.
- Pending applications were not looked for systematically.
- Seen as numbers or titles only, and not screened: US9892517B2, US8098964B2, US8111299B2,
  US20090066820A1, US9094565B2, US8879841B2, US20120200754A1, US9087382B2, CN111784603A,
  CN116912132A, CN102663703B, CN105144232B, CN103491280A, US20150071561, US8675982, US7982503.

**Left out by judgment**, though an earlier design's search or this one saw them: US8238683,
US8059910 and US8265412 (multiresolution noise steps the design lacks),
US7983503 and US12288313 (downscaled pyramids), US8374457 (filters the removed noise), US8108211,
US9715720 and US8059905 (lapsed), US8054348 (rank clipping), US7580589 (defective pixels, in force
to 2027-10), US9635220 (video), US11763423 (neural), US9344690 (learned).

**Assumed.** Methods that need learned models, several frames, infrared or camera hardware claims
only were treated as outside the design; rows 4, 9 and 17 were kept because their filtering steps
touch it. Chinese and European patents are listed beside US ones without regard to where the
software would be distributed.

**Sources not read in full.**

- The claims of the 36 in-force rows and of rows 37 and 38 were read in full. Their descriptions were
  not, except the passages listed in the Search log, which came through a page-summarizing tool.
- Rows 39 to 55 (lapsed) were read only through that tool, often cut at 100,000 characters; for some
  the claims were not reached. Their claims were not compared with the design.
- The status of rows marked "earlier" was not looked up again.
- The publications in **Prior art** were not read, except where a search result quoted them; dcraw
  and darktable code were read through the tool's summary. Dates for Lee and Tomasi rest on
  secondary listings.

**Changes to the design that need a new look:** adding sharpening, multiscale downscaling, noise
estimated from flat blocks, restoring removed noise or detail (rows 3, 4, 34, 36, 37), or any
step inside camera hardware. Also: a second pass (row 10), a strength that follows texture (row 11)
or edges (row 12), filtering in place (row 13), splitting the mosaic into sub-images (row 21), several
patch sizes or a guide (row 1), patch shapes by color (row 3), or dead-pixel removal in this step
(row 5).
