# Patent status of wavelet sharpening and noise reduction

Research note, 2026-12-28, for [issue 28](https://github.com/cparo/cahun/issues/28). This is not
legal advice and does not replace the judgment of legal counsel. It was made by a demonstration
workflow and records what public sources show, so a reviewer can check it. Legal statuses come from
Google Patents, whose status is Google's own estimate and not a legal conclusion.

## Planned design

Two tools in a raw photo editor that runs on a computer, not in a camera: sharpening and noise
reduction. Both work on the same multi-scale split of one still image. The design is not settled, so
an element with options lists each one; **leading** marks the options that the design research for
[issue 27](https://github.com/cparo/cahun/issues/27) suggests prototyping first
([its note](https://github.com/cparo/cahun/blob/research/wavelet-sharpening-designs/docs/research/wavelet-sharpening-designs.md)).
Neural or learned methods, blending several exposures, and tone mapping are out of scope.

Input: one demosaiced RGB image in 32-bit floating point (about 24 megapixels), with its ISO and
camera model known from the raw file. Output: an image of the same size and format.

- **D1. Luminance and color.** Process one luminance and two color channels, each independently of
  the others, with separate user amounts for luminance and color. One of:
  - **D1a. Oklab** (leading): two fixed matrices around a cube root; then the inverse.
  - **D1b. CIELAB**, or a linear luminance and color-difference space; then the inverse.
  - **D1c. Ratio** (lightness only): sharpen v = cbrt(Y), Y being linear luminance, then multiply
    R, G and B by (new v / old v)^3, fading to an equal addition where Y is near or below 0.
- **D2. Split into scales**, about 5 levels, keeping the low-pass residual. One of:
  - **D2a. À trous** (leading): smooth with the separable B3-spline kernel (1, 4, 6, 4, 1)/16, taps
    2^j samples apart at level j, no downsampling. Version 1: detail = c(j) - c(j+1), c being the
    smoothed images. Version 2: detail = c(j) - h_j * c(j+1), smoothing again in synthesis.
  - **D2b. Dyadic** (comparison): the Mallat-Zhong transform, horizontal and vertical detail per
    level, no downsampling.
  - **D2c. Hexagonal** (unlikely): a non-separable filter bank on a hexagonal lattice, three
    orientations per level, with the published downsampling or without it.
- **D3. Sharpening gain.** Change each detail coefficient y by a function f, separately per level
  (and orientation), with a user amount. One of:
  - **D3a. Constant**: f(y) = g y.
  - **D3b. At edges**: gain g where a multi-scale edge (a local maximum of coefficient magnitude
    along the gradient or orientation, within the same level) exceeds threshold T; 1 elsewhere.
  - **D3c. Adaptive (sigmoid)**: f(y) = a [sigm(c(y - b)) - sigm(-c(y + b))], with
    sigm(y) = 1/(1 + e^-y), y divided by the level's largest magnitude, and a chosen so f(1) = 1.
    It shrinks coefficients below a threshold and enlarges those above it.
  - **D3d. Noise threshold with limit** (leading): d = sign(y) max(|y| - k s, 0), then
    f(y) = y + (g - 1) d / (1 + |d|/limit). Coefficients up to k s are left unchanged, and the
    detail added never exceeds (g - 1) limit. The limit is a setting; it is not computed from
    neighboring pixels.
- **D4. Threshold.** One of:
  - **D4a** (for D3b, D3c): a constant times the standard deviation of the level's coefficients.
  - **D4b** (leading, for D3d and D5): k times a noise level s, where s is estimated once for the
    image as median(|y|)/0.6745 over the finest level, or taken from D6, and carried to the other
    levels by a fixed table of factors.
- **D5. Noise reduction**, before any gain, on the detail coefficients only: hard (0 if |y| < T,
  else y) or soft (sign(y) max(|y| - T, 0)), one user amount each for luminance and color. Lower
  priority alternative, **D5b**: the BayesShrink threshold T = s^2 / sqrt(max(sigma^2 - s^2, 0)),
  sigma being the level's standard deviation. Suggested variation, **D5c**: use more levels for the
  color channels than for luminance.
- **D6. Optional noise model.** Noise variance = a x + b (shot plus read noise) for signal x, with a
  and b looked up by camera and ISO, and x taken from the low-pass image at that pixel, carried
  through the slope of the D1 conversion; or the same model used in a variance-stabilizing transform
  (Anscombe type, square root) before D2 and undone after D7.
- **D7. Add back.** One of:
  - **D7a. Residual form** (leading): output = input + synthesis(f(y) - y), the low-pass band
    contributing 0. For D2a version 1 this is input + the sum of f(y) - y over the levels.
  - **D7b. Plain**: synthesis of the low-pass residual and the changed details.
- **D8. Edge-avoiding à trous** (lower priority alternative to D2a): each tap of the smoothing
  kernel is weighted by exp(-difference^2 / sigma_r), after Hanika and others, 2011.

Not in the design: face, subject or texture detection, classification of pixels as detail or flat,
an automatic choice of amount from image content (other than s and the statistics in D4 and D5b),
clamping to the range of neighboring pixels, or combining coefficients across levels or channels.

**Leading path** below means D1a + D2a + D3d + D4b + D7a for sharpening, with D5 (same levels in every
channel, no D6) when noise reduction is on.

## Summary

108 candidates: 57 in force, 50 lapsed for unpaid fees, 1 application withdrawn, by Google Patents
on 2026-12-28. All 57 were compared with the design: **1 Reads (with one option), 15 Unclear, 41 Do
not read**. Several claims were seen only through a page-summarizing tool (marked in their entries),
and the candidate search is unfinished. **This clears no element.**

| Verdict | Patent | Touches | Turns on |
|---|---|---|---|
| **Reads** with D5c; otherwise Unclear | N1, US 8,244,034 (Nikon), to 2029-04 | D1 + D2 + D5 + D7 | claim 25: noise found in different frequency bands for luminance and color (D5c). Claim 22 without D5c: is the "synthesis processing" different? |
| Unclear, leading path | S2, US 9,031,319 (Apple), to 2033-03 | D2a + D3d + D7a on luminance | are differences between successive blurs "differences between the ... unsharp signals and the luma component"; is a formula a "lookup table" |
| Unclear, leading path | S10, US 9,299,130 (Tufts), to 2034-05 | D1 or D2, with D3 and D7 | "secondary outputs", "different grayscale representations", "fusing" |
| Unclear, leading path | S12, US 8,712,151 (Intuitive Surgical), to 2032-04 | D1a or D1b, with D3 | is conversion plus sharpening a "first transformation" that differs from the standard one |
| Unclear, leading path | S13, US 10,762,604 (Apple), to 2038-11 | D2 + D3d + D7a | claim 13: "low resolution luma channel" |
| Unclear, leading path | N7, US 8,120,679 (Nikon), to 2030-08 | D3d + D4b + D7a; D3c | "approximates a Gaussian distribution" |
| Unclear, leading path with D5 | N8, US 8,339,484 (Nikon), to 2029-07 | D5, then D3d + D4b | "a level of the noise component" |
| Unclear, D6 only | S1, US 9,123,126 (Qualcomm), to 2033-10 | D6 + D3, more so with D5 | thresholds "based on a brightness of the image" |
| Unclear, D6 only | S17, US 8,131,103 (Philips), to 2029-06 | D6 + D3 | "luminance mask" |
| Unclear, D6 only | N6, US 8,249,341 (Nikon), to 2029-03 | D6 (slope of the D1 conversion) + D5 | a "ratio" of gradation differentials |
| Unclear, D6 only | N9, US 7,983,511 (Adobe), to 2030-11 | D6 (stabilizing transform) + D5 | "identifying detail pixels and non-detail pixels" |
| Unclear, D6 only | N14, US 9,710,896 (Apple), to 2032-06 | D2a + D5 + D6 on color | "image signal processor"; threshold from "two of the components" |
| Unclear, D2b or D8 only | S4, S6, US 8,290,292 and 8,050,513, and S39, EP 1933272 (Agfa), to 2029-06, 2030-06, 2027-09 | D2b or D8, with D3 or D5 | "center difference image" |
| Unclear, D5 then D3c only | N2, US 8,238,683 (Nikon), to 2030-01 | D5 + D3c | "virtual noise removal processing" |

By element, from the rows read:

| Element | Result | Confidence |
|---|---|---|
| D1. Luminance and color | Unclear with D3 (S12, S10); with D5 see N1. D1c avoids S12, which needs chromatic components | medium |
| D2a. À trous | Unclear only in combination (S2, S10, S13) | medium |
| D2b. Dyadic | as D2a, plus Unclear on S4, S6, S39 | medium |
| D2c. Hexagonal | least searched; closest to S13 if downsampled | low |
| D3a, D3b | Unclear on S10, S12; D3a and D3b lack S2's coring | medium |
| D3c | Unclear on S2, N7, S10, S12, N2 (after D5) | medium |
| D3d with D4b | Unclear on S2, N7, S10, S12, S13, N8 (after D5) | medium |
| D5. Noise reduction | Unclear on N1, N8; **Reads** on N1 with D5c | medium |
| D5b. BayesShrink | no claim turned on it | low: thinly searched |
| D6. Noise model | Unclear on S1, S17, N6, N9, N14 | medium |
| D7a. Residual form | meets an element of S2, S13, N1, N7, N8; decides none | medium |
| D8. Edge-avoiding | Unclear on S4, S6, S39 | low: thinly searched |

Design changes that would remove an element from a claim read here (an observation about text, not
advice): the same levels for luminance and color (N1 claim 25); no D6 (S1, S17, N6, N9, N14); no D2b
or D8 (S4, S6, S39); noise reduction without D3d in the same pass (N8); D1c instead of D1a (S12).

## Prior art

The earliest public description found for each element. "Earliest found" is not "earliest that
exists". Journal dates come from Crossref or bibliographic records; unless an entry says otherwise,
the papers were not read in full.

**Laine and others, 1994, read in full**: A. Laine, S. Schuler, J. Fan, W. Huda, "Mammographic
feature enhancement by multiscale analysis", IEEE Transactions on Medical Imaging 13(4), December
1994, from p. 725, [doi:10.1109/42.363095](https://doi.org/10.1109/42.363095). On grayscale
mammograms it publishes:

- the dyadic (D2b), "phi" (isotropic) and hexagonal (D2c) transforms, pp. 727-728;
- a gain applied at multi-scale edges above a threshold (D3b), pp. 728-730;
- a threshold of half the standard deviation of each subband (D4a), eq. 5, p. 729;
- the sigmoid adaptive gain exactly as in D3c, eq. 6, p. 730;
- reconstruction from the changed coefficients (D7b), p. 728.

It has no color, no B3-spline à trous transform and no limit on the added detail. It notes that one
threshold per band assumes noise that does not depend on position (p. 729).

Other sources, by element:

- **D1. Luminance and color.** A. Toet, "Multiscale color image enhancement", Pattern Recognition
  Letters 13(3), [March 1992](https://doi.org/10.1016/0167-8655%2892%2990056-6) (abstract; its channels
  are not independent). Pyramid noise reduction in a luminance-chrominance space: Adams and others,
  Kodak, [US 7,257,271](https://patents.google.com/patent/US7257271B2/en), filed 2003-12-17,
  published 2005-06-23. J.-L. Starck and others, "Gray and color image contrast enhancement by the
  curvelet transform", IEEE TIP 12(6), [June 2003](https://doi.org/10.1109/TIP.2003.813140)
  (abstract). Per-level gain curves for each of Y, Cb and Cr: darktable
  [`equalizer.c`](https://raw.githubusercontent.com/darktable-org/darktable/72dd4b9bd65d15d2e59faca0cc8b66c5258aa7ee/src/iop/equalizer.c),
  2009-07-22. Separate luma and chroma curves on an à trous transform: darktable 0.8
  [`atrous.c`](https://raw.githubusercontent.com/darktable-org/darktable/release-0.8/src/iop/atrous.c),
  2011-02-15.
- **D1a. Oklab.** B. Ottosson, "A perceptual color space for image processing",
  [2020-12-23](https://bottosson.github.io/posts/oklab/). It does not discuss sharpening.
- **D1c. Ratio.** W.-J. Song, Polaroid,
  [US 5,038,388](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5038388), filed
  1989-05-15: R, G and B scaled by sharpened over input luminance, without the cube root.
- **D2a. À trous.** M. Holschneider and others,
  [1989](https://doi.org/10.1007/978-3-642-97177-8_28); M. Shensa, IEEE Trans. Signal Processing
  40(10), [1992](https://doi.org/10.1109/78.157290). The B3-spline mask: ESO MIDAS user guide,
  [page dated 1999-06-15](https://www.eso.org/sci/software/esomidas/doc/user/98NOV/volb/node317.html).
  Used on photos: dcraw rev. 1.372, 2007-03-13, log: "Use the "a trous" wavelet transform instead of
  the JPEG2000 method." ([RCS history](https://dechifro.org/dcraw/RCS/dcraw.c,v)).
- **D2b. Dyadic.** S. Mallat and S. Zhong, IEEE TPAMI 14(7),
  [July 1992](https://doi.org/10.1109/34.142909).
- **D2c. Hexagonal.** E. Simoncelli and E. Adelson, Proc. IEEE 78(4),
  [April 1990](https://doi.org/10.1109/5.54805); A. Laine and others, "Hexagonal wavelet processing
  of digital mammography", Proc. SPIE 1898, [1993](https://doi.org/10.1117/12.154543).
- **D3a. Constant gain per level.** GIMP "Wavelet sharpen",
  [2008-09-29](https://dodoledev.github.io/registry.gimp.org_revived/node/9836) (plug-in archive;
  luminance only). RegiStax, [2002](https://en.wikipedia.org/wiki/Registax) (secondary source).
- **D3b, D3c.** Laine and others, 1994. Earlier non-linear gain on multi-scale detail: P. Vuylsteke
  and E. Schoeters (MUSICA), Proc. SPIE 2167, [May 1994](https://doi.org/10.1117/12.175090).
- **D3d. Threshold with limit.** No publication of the exact function was found. In parts: added
  peaking limited in amplitude, W. Harlan, RCA,
  [US 4,350,995](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4350995), filed
  1981-04-20; pixels at or below the noise variance left unsharpened, US 5,038,388 (above); wavelet
  thresholds with per-level sharpening gains, K. Berkner, Ricoh,
  [US 7,599,570](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7599570),
  continuing a 1999-12-10 application.
- **D4b. Noise level.** D. Donoho and others, "Wavelet Shrinkage: Asymptopia?", section 3.1, preprint
  presented December 1992,
  [Stanford](https://web.stanford.edu/dept/statistics/cgi-bin/donoho/wp-content/uploads/2018/08/asymp.pdf).
- **D5. Noise reduction.** D. Donoho and I. Johnstone, Biometrika 81(3),
  [1994](https://doi.org/10.1093/biomet/81.3.425); D. Donoho, "De-noising by soft-thresholding", IEEE
  Trans. Information Theory 41(3), [1995](https://doi.org/10.1109/18.382009). Without downsampling:
  R. Coifman and D. Donoho, [1995](https://doi.org/10.1007/978-1-4612-2544-7_9). In a raw developer:
  dcraw rev. 1.366, 2007-02-22, log: "Replaced bilateral filter with wavelet denoising." The
  [current source](https://dechifro.org/dcraw/dcraw.c) takes a square root, then five à trous levels
  with soft thresholds (read in the current source, not in rev. 1.366). Separate amounts per channel
  in YCbCr or CIELAB: [GIMP wavelet denoise](https://github.com/mrossini-ethz/gimp-wavelet-denoise),
  copyright 2008.
- **D5b. BayesShrink.** S. G. Chang, B. Yu, M. Vetterli, IEEE TIP 9(9),
  [2000](https://doi.org/10.1109/83.862633).
- **D6. Noise model.** F. Anscombe, Biometrika 35, [1948](https://doi.org/10.1093/biomet/35.3-4.246).
  Square root before a multiresolution noise reduction: Agfa,
  [US 5,461,655](https://uspto.report/patent/grant/5461655), filed 1993-06-11 (search excerpt).
  A. Foi and others, IEEE TIP 17(10), [2008](https://doi.org/10.1109/TIP.2008.2001399). Profiles per
  camera and ISO with wavelets: darktable,
  [2012-12-05](https://github.com/darktable-org/darktable/commits/master/src/iop/denoiseprofile.c?until=2012-12-12).
- **D7a. Residual form.** US 5,038,388 (above) for one band: output = input + amplified detail. No
  source stating it over several wavelet levels was found.
- **D8. Edge-avoiding.** H. Dammertz and others,
  [High Performance Graphics 2010](https://diglib.eg.org/handle/10.2312/EGGH.HPG10.067-075?show=full);
  J. Hanika and others, Computer Graphics Forum 30(7),
  [2011](https://www.darktable.org/2011/11/darktable-and-research/hdl11_paper.pdf), which also
  combines the B3-spline kernel, BayesShrink and a boost.

## Candidates

Patents that might cover an element of the design and might still be in force. S rows come from the
sharpening search, N rows from the noise reduction search, C rows from a search on the elements added
later. S3, S22, S26 and S34 were found by both of the first two, so N15, N52, N54 and N55 are unused.

**Status** was read by the agent from Google Patents; "agent" in **Checked** means "agent (Google
Patents), 2026-12-28". Term ends are the dates Google Patents shows. No status is blank, so step 3
of the skill (a human lookup) has nothing to look up.

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| S1 | US9123126B2, local contrast by wavelet coefficient subsets | Qualcomm | filed 2013-05-07 | 2033-10-26 | D2, D3, D4 | [link](https://patents.google.com/patent/US9123126B2/en) | **In force** | agent |
| S2 | US9031319B2, luma sharpening (multi-scale unsharp mask) | Apple | filed 2012-05-31 | 2033-03-20 | D1, D2, D3 | [link](https://patents.google.com/patent/US9031319B2/en) | **In force** | agent |
| S3 | US9641820B2, multi-band noise reduction and sharpening | Apple | filed 2015-09-30 | 2035-09-30 | D1, D2, D3 (also D5) | [link](https://patents.google.com/patent/US9641820B2/en) | **In force** | agent |
| S4 | US8290292B2, multiscale contrast enhancement | Agfa | pri. 2007-07-20; filed 2008-06-10 | 2029-06-21 | D2, D3, D7 | [link](https://patents.google.com/patent/US8290292B2/en) | **In force** | agent |
| S5 | US8081832B2, same subject | Agfa | pri. 2006-12-11; filed 2007-11-01 | 2030-09-18 | D2, D3, D7 | [link](https://patents.google.com/patent/US8081832B2/en) | **In force** | agent |
| S6 | US8050513B2, same subject | Agfa | pri. 2006-12-11; filed 2007-11-01 | 2030-06-02 | D2, D3, D7 | [link](https://patents.google.com/patent/US8050513B2/en) | **In force** | agent |
| S7 | EP1933273B1, same subject | Agfa | pri. 2006-12-11; filed 2007-10-05 | 2027-10-05 | D2, D3, D7 | [link](https://patents.google.com/patent/EP1933273B1/en) | **In force** | agent |
| S8 | US9002134B2, multi-scale normalization and enhancement | Riverain Medical | filed 2009-04-17 | 2033-01-03 | D2a, D3, D7 | [link](https://patents.google.com/patent/US9002134B2/en) | **In force** | agent |
| S9 | US10290108B2, layered low/high-frequency image processing | Shanghai United Imaging | pri. 2015-12-31; filed 2017-06-29 | 2036-12-29 | D2, D3, D7 | [link](https://patents.google.com/patent/US10290108B2/en) | **In force** | agent |
| S10 | US9299130B2, image fusion with multi-scale enhancement | Tufts | pri. 2013-03-15; filed 2014-03-14 | 2034-05-18 | D1, D2, D3 | [link](https://patents.google.com/patent/US9299130B2/en) | **In force** | agent |
| S11 | US9836433B1, multiprocessor DWT enhancement | Rockwell Collins | filed 2012-04-02 | 2034-08-24 | D2, D3, D7 | [link](https://patents.google.com/patent/US9836433B1/en) | **In force** | agent |
| S12 | US8712151B2, local contrast via modified brightness | Intuitive Surgical | filed 2011-02-14 | 2032-04-19 | D1, D2 | [link](https://patents.google.com/patent/US8712151B2/en) | **In force** | agent |
| S13 | US10762604B2, chrominance and luminance enhancing | Apple | filed 2018-08-02 | 2038-11-23 | D1, D3 | [link](https://patents.google.com/patent/US10762604B2/en) | **In force** | agent |
| S14 | US11727540B2, image sharpening (several band-pass stages) | Samsung | filed 2020-12-31 | 2041-05-05 | D2, D3 | [link](https://patents.google.com/patent/US11727540B2/en) | **In force** | agent |
| S15 | US8805114B2, content adaptive edge and detail enhancement | Texas Instruments | filed 2012-11-27 | 2033-01-10 | D1, D3 (single scale) | [link](https://patents.google.com/patent/US8805114B2/en) | **In force** | agent |
| S16 | US8761537B2, adaptive edge enhancement | ViXS | filed 2011-05-27 | 2032-05-22 | D1, D3 (single scale) | [link](https://patents.google.com/patent/US8761537B2/en) | **In force** | agent |
| S17 | US8131103B2, image detail enhancement | Philips (Top Victory listed as current) | pri. 2005-09-30; filed 2006-09-21 | 2029-06-28 | D3c (single scale) | [link](https://patents.google.com/patent/US8131103B2/en) | **In force** | agent |
| S18 | US8228560B2, image contrast enhancement with user curves | ACD Systems | pri. 2005-04-13; filed 2006-08-09 | 2029-02-01 | D3 (not multi-scale) | [link](https://patents.google.com/patent/US8228560B2/en) | **In force** | agent |
| S19 | US9349161B2, edge enhancement by saturation and brightness | Canon | pri. 2012-07-23; filed 2013-06-28 | 2033-08-02 | D1, D3 (single scale) | [link](https://patents.google.com/patent/US9349161B2/en) | **In force** | agent |
| S20 | US9466008B2, line gain from gradient and Laplacian | Samsung Display | pri. 2013-12-09; filed 2014-12-08 | 2034-12-12 | D3 (single scale) | [link](https://patents.google.com/patent/US9466008B2/en) | **In force** | agent |
| S36 | US9697588B2, sharpness transport across color channels | Intuitive Surgical | 2010-11-15 | 2035-09-07 | D1, D2, D3 | [link](https://patents.google.com/patent/US9697588B2/en) | **In force** | agent |
| S38 | US11551336B2, continuation of row S13 | Apple | 2018-08-02 / 2020-08-28 | 2039-04-15 | D1, D3 | [link](https://patents.google.com/patent/US11551336B2/en) | **In force** | agent |
| S39 | EP1933272B1, European sibling of row S6 | Agfa | 2006-12-11 / 2007-09-26 | 2027-09-26 | D2, D3, D7 | [link](https://patents.google.com/patent/EP1933272B1/en) | **In force** | agent |
| N1 | US8244034B2, noise removal on multiresolution low- and high-frequency images; claim 16 treats luminance and chrominance | Nikon | 2006-03-31 / 2008-08-25 | 2029-04-23 | D1, D2, D5, D7 | [link](https://patents.google.com/patent/US8244034B2/en) | **In force** | agent |
| N2 | US8238683B2, noise removal that differs by band (claim 1); multiresolution edge emphasis (claim 17) | Nikon | 2006-03-31 / 2008-08-25 | 2030-01-04 | D2, D5; D3 with D7 | [link](https://patents.google.com/patent/US8238683B2/en) | **In force** | agent |
| N3 | US8369640B2, noise separation with edge detection; claim 10 per luminance and chrominance plane | Nikon | 2007-02-02 / 2009-07-24 | 2030-02-16 | D1, D2, D5 | [link](https://patents.google.com/patent/US8369640B2/en) | **In force** | agent |
| N4 | US8059910B2, two high-pass filters, then Gaussian-weighted attenuation against a threshold | Nikon | 2005-03-31 / 2006-03-31 | 2029-03-31 | D2, D5, D7 | [link](https://patents.google.com/patent/US8059910B2/en) | **In force** | agent |
| N5 | US8265412B2, temporary smoothing, then re-test of the extracted noise (claim 19 multiresolution) | Nikon | 2007-02-02 / 2009-07-17 | 2029-05-02 | D2, D5 | [link](https://patents.google.com/patent/US8265412B2/en) | **In force** | agent |
| N6 | US8249341B2, noise extracted in a work color space, corrected by a ratio of gradation differentials | Nikon | 2007-02-28 / 2009-08-27 | 2029-03-07 | D1, D6 | [link](https://patents.google.com/patent/US8249341B2/en) | **In force** | agent |
| N7 | US8120679B2, edge enhancement after attenuating edge components toward a Gaussian of the noise-index width | Nikon | 2008-08-01 / 2009-07-28 | 2030-08-19 | D3c, D5, D6, D7 | [link](https://patents.google.com/patent/US8120679B2/en) | **In force** | agent |
| N8 | US8339484B2, continuation of row N7: residual noise estimated in the edge component, then edge enhancement | Nikon | 2008-08-01 / 2012-01-06 | 2029-07-28 | D3, D5, D7 | [link](https://patents.google.com/patent/US8339484B2/en) | **In force** | agent |
| N9 | US7983511B1, to a signal-independent noise space, edge-preserving filter, back | Adobe | 2010-11-29 | 2030-11-29 | D1, D6 | [link](https://patents.google.com/patent/US7983511B1/en) | **In force** | agent |
| N10 | US8374457B1, recovers structure from the noise layer of a denoised image | Adobe | 2008-12-08 / 2009-04-03 | 2031-12-14 | D5, D7 | [link](https://patents.google.com/patent/US8374457B1/en) | **In force** | agent |
| N11 | US7983503B2, serial edge-preserving filters on downscaled copies | Zoran, now Qualcomm | 2007-05-25 | 2030-05-08 | D2, D5 | [link](https://patents.google.com/patent/US7983503B2/en) | **In force** | agent |
| N12 | US9135681B2, chroma low-pass weighted by dynamic range; description uses wavelet thresholds | STMicroelectronics | 2011-09-09 / 2012-09-10 | 2033-03-18 | D1, D5 | [link](https://patents.google.com/patent/US9135681B2/en) | **In force** | agent |
| N13 | US9142012B2, chroma noise reduction with a sparse filter and noise threshold | Apple | 2012-05-31 | 2033-11-24 | D1, D2a, D5 | [link](https://patents.google.com/patent/US9142012B2/en) | **In force** | agent |
| N14 | US9710896B2, continuation of row N13 | Apple | 2012-05-31 / 2015-07-10 | 2032-06-23 | D1, D2a, D5 | [link](https://patents.google.com/patent/US9710896B2/en) | **In force** | agent |
| N16 | US8532373B2, joint noise filtering and edge enhancement in the Bayer domain, per-level thresholds | Texas Instruments | 2011-11-04 | 2032-03-12 | D2, D3, D5 | [link](https://patents.google.com/patent/US8532373B2/en) | **In force** | agent |
| N17 | US7778484B2, wavelet coefficients changed according to energy across scales | Seiko Epson, now 138 East LCD | 2007-01-05 | 2029-06-18 | D2, D5, D7 | [link](https://patents.google.com/patent/US7778484B2/en) | **In force** | agent |
| N18 | US12254603B2, wavelet threshold computed from flat blocks | Google | 2020-05-19 | 2041-06-15 | D2, D5, D7 | [link](https://patents.google.com/patent/US12254603B2/en) | **In force** | agent |
| N19 | US10223772B2, raw denoising by patch distances, then bilateral filter | Algolux, now Qualcomm | 2016-03-22 / 2017-03-22 | 2037-03-22 | D6 (description uses Anscombe) | [link](https://patents.google.com/patent/US10223772B2/en) | **In force** | agent |
| N20 | US9479744B2, Bayer shot-noise table and flatness test | Samsung | 2012-11-22 / 2013-11-13 | 2034-07-19 | D6 | [link](https://patents.google.com/patent/US9479744B2/en) | **In force** | agent |
| N21 | US12288313B2, multiscale denoise, downscale, upscale, fuse | AMD | 2021-12-24 | 2042-07-22 | D2, D5 | [link](https://patents.google.com/patent/US12288313B2/en) | **In force** | agent |
| N22 | US12254601B2, red and blue filtered from green, then sharpening | Samsung | 2021-07-15 / 2022-01-27 | 2043-06-13 | D1, D5 | [link](https://patents.google.com/patent/US12254601B2/en) | **In force** | agent |
| N23 | US8599289B2, details layer added back to a denoised image | Nikon | 2008-09-24 | 2029-10-27 | D7 | [link](https://patents.google.com/patent/US8599289B2/en) | **In force** | agent |
| N24 | US9171355B2, denoising guided by a near-infrared image | Qualcomm | 2013-04-12 / 2014-01-09 | 2034-03-02 | D5 | [link](https://patents.google.com/patent/US9171355B2/en) | **In force** | agent |
| N25 | US8149336B2, video noise reduction, chroma then luma, blended with the previous frame | Honeywell | 2008-05-07 | 2031-02-02 | D1, D5 | [link](https://patents.google.com/patent/US8149336B2/en) | **In force** | agent |
| N26 | US11164295B2, pyramid enhancement with a frequency blender and "auto throttle" | M. E. Stewart | 2015-09-17 / 2019-08-23 | 2036-09-13 | D2, D7 | [link](https://patents.google.com/patent/US11164295B2/en) | **In force** | agent |
| N27 | US11967046B2, same family and title as row N26 | M. E. Stewart | 2015-09-17 / 2020-10-07 | 2038-06-14 | D2, D7 | [link](https://patents.google.com/patent/US11967046B2/en) | **In force** | agent |
| N29 | US8310567B2, noise models of a Bayer sensor | Samsung, Hanyang University | 2009-11-03 / 2010-04-30 | 2031-03-10 | D6 | [link](https://patents.google.com/patent/US8310567B2/en) | **In force** | agent |
| N30 | US11423514B2, image processing noise reduction | Contrast Inc | 2018-08-14 / 2019-08-13 | 2039-11-19 | D5 | [link](https://patents.google.com/patent/US11423514B2/en) | **In force** | agent |
| N31 | US11888506B2, noise reduction for signal detection | Aeronix | 2021-10-19 / 2022-07-19 | 2042-07-19 | D5 | [link](https://patents.google.com/patent/US11888506B2/en) | **In force** | agent |
| N33 | EP2824638B1, noise reduction for tomography | Canon | 2013-06-06 / 2014-06-05 | 2034-06-05 | D2, D5 | [link](https://patents.google.com/patent/EP2824638B1/en) | **In force** | agent |
| C1 | US7809208B2, image sharpening with halo suppression | Microsoft | 2007-05-30 | 2029-08-04 | D3d | [link](https://patents.google.com/patent/US7809208B2/en) | **In force** | agent |
| C3 | US10846829B1, sharpening with less overshoot at edges | Ambarella | 2018-01-30 | 2038-11-01 | D3d | [link](https://patents.google.com/patent/US10846829B1/en) | **In force** | agent |
| C5 | US10600167B2, spatiotemporal filtering | Nvidia | 2017-01-18 / 2018-01-18 | 2038-07-07 | D8 | [link](https://patents.google.com/patent/US10600167B2/en) | **In force** | agent |
| C6 | US11600036B2, spatiotemporal shadow denoising | Nvidia | 2020-09-04 | 2041-01-23 | D8 | [link](https://patents.google.com/patent/US11600036B2/en) | **In force** | agent |
| S21 | US9407890B2, luma band gains and chroma sharpening | Broadcom (Avago listed) | pri. 2008-01-14; filed 2009-01-14 | 2033-06-19 | D1, D2, D3 | [link](https://patents.google.com/patent/US9407890B2/en) | **Lapsed (fees)** | agent |
| S22 | US8295632B2, edge-enhancement with edge-avoiding wavelets | Yissum (Hebrew University) | pri. 2009-01-21; filed 2010-01-21 | 2031-04-18 | D1, D2, D3, D7 | [link](https://patents.google.com/patent/US8295632B2/en) | **Lapsed (fees)** | agent |
| S23 | US8639056B2, power-function boost of Laplacian pyramid | Thomson | pri. 2009-06-29; filed 2010-06-28 | 2030-06-28 | D2, D3c | [link](https://patents.google.com/patent/US8639056B2/en) | **Lapsed (fees)** | agent |
| S24 | US8487958B2, density and contrast via multiscale gradients | Agfa | pri. 2008-11-27; filed 2009-11-25 | 2032-04-25 | D2, D3 | [link](https://patents.google.com/patent/US8487958B2/en) | **Lapsed (fees)** | agent |
| S25 | US8417050B2, multi-scale robust sharpening | Hewlett-Packard | pri. 2007-07-31; filed 2008-03-24 | 2030-03-30 | D2, D3 | [link](https://patents.google.com/patent/US8417050B2/en) | **Lapsed (fees)** | agent |
| S26 | US7783125B2, multi-resolution processing | Hewlett-Packard | filed 2005-07-05 | 2027-05-31 | D2, D3 | [link](https://patents.google.com/patent/US7783125B2/en) | **Lapsed (fees)** | agent |
| S27 | US8731318B2, unified spatial image processing with pyramids | Hewlett-Packard | pri. 2007-07-31; filed 2011-09-13 | 2028-06-16 | D2, D3 | [link](https://patents.google.com/patent/US8731318B2/en) | **Lapsed (fees)** | agent |
| S28 | US7676103B2, wavelet sharpness and contrast enhancement | Intel | filed 2005-06-20 | 2028-12-19 | D1, D2, D3 | [link](https://patents.google.com/patent/US7676103B2/en) | **Lapsed (fees)** | agent |
| S29 | US8294781B2, multi-scale unsharp mask | Apple | filed 2009-10-20 | 2030-10-24 | D1, D2, D3 | [link](https://patents.google.com/patent/US8294781B2/en) | **Lapsed (fees)** | agent |
| S30 | US8428324B2, parallel multi-scale mammogram processing | General Electric | pri. 2007-11-23; filed 2008-11-23 | 2031-07-15 | D2, D3, D7 | [link](https://patents.google.com/patent/US8428324B2/en) | **Lapsed (fees)** | agent |
| S31 | US9374478B1, adaptive image sharpening | Marvell | pri. 2013-12-03; filed 2014-10-23 | 2034-10-23 | D3 (single band) | [link](https://patents.google.com/patent/US9374478B1/en) | **Lapsed (fees)** | agent |
| S32 | US9978121B2, adaptive sharpening | Razzor | pri. 2013-12-04; filed 2014-12-03 | 2035-01-03 | D3 (single scale) | [link](https://patents.google.com/patent/US9978121B2/en) | **Lapsed (fees)** | agent |
| S33 | US8600188B2, noise reduction and enhancement | Sharp | filed 2010-09-15 | 2031-10-08 | D3 (also D5) | [link](https://patents.google.com/patent/US8600188B2/en) | **Lapsed (fees)** | agent |
| S34 | US8532429B2, same family subject | Sharp | filed 2010-09-28 | 2031-05-27 | D3 (also D5) | [link](https://patents.google.com/patent/US8532429B2/en) | **Lapsed (fees)** | agent |
| S35 | CN101882305A (granted as CN101882305B), EMD and wavelet enhancement | Sun Yat-sen University | filed 2010-06-30 | not read | D2, D7 (also D5) | [link](https://patents.google.com/patent/CN101882305A/en) | **Lapsed (fees)** | agent |
| S37 | US10089724B2, continuation of row S36 | Intuitive Surgical | 2010-11-15 / 2017-05-15 | 2030-11-15 | D1, D2 | [link](https://patents.google.com/patent/US10089724B2/en) | **Lapsed (fees)** | agent |
| N28 | US7586525B2, noise reduction before and after interpolation, per band | Fujifilm | 2004-08-23 / 2005-08-22 | 2027-03-17 | D1, D5 | [link](https://patents.google.com/patent/US7586525B2/en) | **Lapsed (fees)** | agent |
| N32 | US9769399B2, imaging data with sensor-dependent noise | Yale University | 2013-03-15 / 2014-03-14 | 2034-04-15 | D6 | [link](https://patents.google.com/patent/US9769399B2/en) | **Lapsed (fees)** | agent |
| N34 | EP1978724A3, European application of row N35's family | Sony | 2007-03-29 / 2008-03-27 | none shown | D6 | [link](https://patents.google.com/patent/EP1978724A3/en) | **Abandoned** (deemed withdrawn 2013-10-01) | agent |
| N35 | US8711249B2, per-band thresholds from a camera noise model lookup table | Sony | 2007-03-29 | 2031-01-04 | D5, D6 | [link](https://patents.google.com/patent/US8711249B2/en) | **Lapsed (fees)** | agent |
| N36 | US8108211B2, per-band noise propagation through a pipeline | Sony | 2007-03-29 | 2029-08-10 | D6 | [link](https://patents.google.com/patent/US8108211B2/en) | **Lapsed (fees)** | agent |
| N37 | US9667842B2, locally adaptive per-band noise model | Apple | 2014-08-30 | 2034-10-22 | D5, D6, D3 | [link](https://patents.google.com/patent/US9667842B2/en) | **Lapsed (fees)** | agent |
| N38 | US9525804B2, per-band luma and chroma noise model, then sharpening | Apple | 2014-08-30 | 2034-08-30 | D1, D5, D6, D3 | [link](https://patents.google.com/patent/US9525804B2/en) | **Lapsed (fees)** | agent |
| N39 | US9189833B2, constrained wavelet shrinkage | Apple | 2013-01-15 | 2033-07-01 | D5 | [link](https://patents.google.com/patent/US9189833B2/en) | **Lapsed (fees)** | agent |
| N40 | US8284271B2, chroma edge-preserving blur set from gain | Apple | 2009-06-05 | 2030-12-31 | D1, D6 | [link](https://patents.google.com/patent/US8284271B2/en) | **Lapsed (fees)** | agent |
| N41 | US8274583B2, radial chroma noise reduction | Apple | 2009-06-05 / 2010-04-07 | 2030-02-20 | D1 | [link](https://patents.google.com/patent/US8274583B2/en) | **Lapsed (fees)** | agent |
| N42 | US9111339B1, separate luminance and chrominance wavelet denoising | Marvell | 2013-07-31 / 2014-07-23 | 2034-07-23 | D1, D2, D5 | [link](https://patents.google.com/patent/US9111339B1/en) | **Lapsed (fees)** | agent |
| N43 | US9715720B1, bilateral filtering pipeline | Marvell | 2014-12-15 / 2015-09-18 | 2035-09-18 | D5 | [link](https://patents.google.com/patent/US9715720B1/en) | **Lapsed (fees)** | agent |
| N44 | US8280185B2, wavelet-domain noise model and estimator | Microsoft | 2008-06-27 | 2031-06-20 | D5, D6 | [link](https://patents.google.com/patent/US8280185B2/en) | **Lapsed (fees)** | agent |
| N45 | US7889943B1, noise profile from wavelet subbands | Picture Code | 2005-04-18 / 2006-04-18 | 2028-12-24 | D6 | [link](https://patents.google.com/patent/US7889943B1/en) | **Lapsed (fees)** | agent |
| N46 | US8059905B1, thresholding against a color-dependent noise profile | Picture Code | 2005-06-21 / 2006-06-21 | 2028-08-12 | D5, D6 | [link](https://patents.google.com/patent/US8059905B1/en) | **Lapsed (fees)** | agent |
| N47 | US10902558B2, multiscale raw denoising with noise estimation | GoPro | 2018-05-18 | 2038-12-25 | D2, D5, D6 | [link](https://patents.google.com/patent/US10902558B2/en) | **Lapsed (fees)** | agent |
| N48 | US9185376B2, Bayer noise reduction on pyramid levels | Samsung | 2012-06-29 / 2013-05-07 | 2033-07-23 | D2, D5 | [link](https://patents.google.com/patent/US9185376B2/en) | **Lapsed (fees)** | agent |
| N49 | US8675982B2, continuation in the family of row N3 | Nikon | 2007-02-02 / 2012-12-31 | 2028-02-01 | D1, D5 | [link](https://patents.google.com/patent/US8675982B2/en) | **Lapsed (fees)** | agent |
| N50 | US8885078B2, noise reduction strength from luminance variation | Olympus | 2010-12-21 / 2011-12-07 | 2032-09-12 | D5 | [link](https://patents.google.com/patent/US8885078B2/en) | **Lapsed (fees)** | agent |
| N51 | US7916187B2, noise amount estimation and reduction | Olympus | 2004-04-27 / 2006-10-25 | 2028-07-29 | D6 | [link](https://patents.google.com/patent/US7916187B2/en) | **Lapsed (fees)** | agent |
| N53 | US8482625B2, noise level from color correlation | HP | 2005-11-16 | 2032-03-17 | D6 | [link](https://patents.google.com/patent/US8482625B2/en) | **Lapsed (fees)** | agent |
| N56 | US8842930B2, restores detail within the predicted noise range | Panasonic, now Sovereign Peak | 2011-04-22 / 2012-04-09 | 2032-05-03 | D7 | [link](https://patents.google.com/patent/US8842930B2/en) | **Lapsed (fees)** | agent |
| N57 | US8824831B2, continuation of row N11 | Qualcomm | 2007-05-25 / 2011-09-13 | 2028-09-15 | D2, D5 | [link](https://patents.google.com/patent/US8824831B2/en) | **Lapsed (fees)** | agent |
| N58 | US9148593B2, continuation of row N11 | Qualcomm | 2007-05-25 / 2014-08-28 | 2027-05-25 | D2, D5 | [link](https://patents.google.com/patent/US9148593B2/en) | **Lapsed (fees)** | agent |
| N59 | US8582916B2, noise reduction of images | Medic Vision | 2007-12-25 / 2008-12-25 | 2030-09-11 | D5 | [link](https://patents.google.com/patent/US8582916B2/en) | **Lapsed (fees)** | agent |
| N60 | US8731281B2, wavelet thresholding on mosaic data and similar patches | Sony | 2011-03-29 | 2032-08-17 | D5 | [link](https://patents.google.com/patent/US8731281B2/en) | **Lapsed (fees)** | agent |
| N61 | US9262808B2, collaborative filtering with a noise variance map | Mitsubishi Electric | 2013-02-07 | 2033-07-23 | D6 | [link](https://patents.google.com/patent/US9262808B2/en) | **Lapsed (fees)** | agent |
| N62 | US8355064B2, fixed pattern noise filters (description models shot and read noise) | Sharp | 2010-09-27 / 2011-05-03 | 2030-09-27 | D6 | [link](https://patents.google.com/patent/US8355064B2/en) | **Lapsed (fees)** | agent |
| C2 | US9747514B2, noise filtering and sharpening with common spatial support | Apple | 2015-08-31 | 2035-11-06 | D1, D3, D5, D7 | [link](https://patents.google.com/patent/US9747514B2/en) | **Lapsed (fees)** | agent |
| C4 | US8760580B2, sharpness device with soft threshold and noise estimate | Silicon Integrated Systems | 2012-06-19 | 2032-09-07 | D3d, D4b | [link](https://patents.google.com/patent/US8760580B2/en) | **Lapsed (fees)** | agent |
| C7 | US7653257B2, video sharpness by adaptive peaking | Intel | 2005-07-19 | 2027-03-31 | D3c, D3d | [link](https://patents.google.com/patent/US7653257B2/en) | **Lapsed (fees)** | agent |
| C8 | US8786625B2, back-end processing in an image signal processor | Apple | 2010-09-30 | 2032-02-17 | D1, D3, D4 | [link](https://patents.google.com/patent/US8786625B2/en) | **Lapsed (fees)** | agent |
| C9 | US8531542B2, statistics in an image signal processor | Apple | 2010-09-01 | 2031-07-21 | D1, D3, D4 | [link](https://patents.google.com/patent/US8531542B2/en) | **Lapsed (fees)** | agent |
| C10 | US9699428B2, lens shading modulation | Apple | 2013-09-09 / 2014-05-05 | 2034-08-14 | D1c | [link](https://patents.google.com/patent/US9699428B2/en) | **Lapsed (fees)** | agent |
| C11 | US9368086B2, minimizing unwanted changes of color | Hewlett-Packard | 2009-03-13 | 2035-04-15 | D1c | [link](https://patents.google.com/patent/US9368086B2/en) | **Lapsed (fees)** | agent |

Expired by term (needing no check): US 5,717,791 and US 5,467,404 (Agfa, 1995 and 1992),
US 7,245,751 (Agfa, 2003), US 5,461,655 (Agfa, 1993), US 7,599,570 and US 7,564,585 (Ricoh, from 1999
and 2000), US 6,611,627 (Kodak, 2000), US 7,257,271 (Kodak, 2003), US 7,343,040 (DO Labs, 2002),
US 8,169,509 (Olympus, 2002), US 7,529,425 (Fujifilm, 2004), US 7,437,013 (General Instrument,
2004), US 8,743,208 (Micron, 2006), US 5,038,388 (Polaroid, 1989), US 4,350,995 (RCA, 1981).

Seen and left out: abandoned or withdrawn applications US20100142790A1, US20240233100A1,
US20220405886A1 and EP1150248A2; US 8,666,148 (Adobe, learned adjustment); US 8,472,748 (tone
mapping); US 9,275,446; US 9,317,930; EP 2564373 and US 8,873,880 (Bosch); US 7,120,305; US 9,626,745
and US 8,675,102 (several frames or video); US 11,403,736 (Canon, averaging).

## Claim analysis

Every candidate **In force** is here; lapsed ones are not, except S22 (US 8,295,632), which the
request named. A verdict compares claim text with **Planned design**. It is not a legal opinion on
infringement or validity, and an equivalent step could be read as meeting a claim that the words
alone do not. "OCR" means that quotes were transcribed from page images of the grant. "Page tool"
means that the claims were seen only as reported by a tool that summarizes web pages. Check a quote
against the patent before relying on it. Earlier art is listed by date and subject only.

### S1. US 9,123,126 (Qualcomm): Unclear with D6 plus D3; does not read on the leading path

Source: USPTO page images (OCR), columns 8 to 10. Independent claims: 1 (method), 11 (device),
12 (medium), with the same elements.

| Element (claim 1) | Design |
|---|---|
| "receiving a component of the image" | D1: one luminance or color channel |
| "computing wavelet coefficients based on a wavelet decomposition of the received component" | D2, any option |
| "computing a first threshold and a second threshold based on a brightness of the image" | Leading path: **missing**. D4b's s is one number from the median of the finest details, D4a's comes from the level's standard deviation, and D3d's limit is a setting. With D6: k s varies with the low-pass signal x, a brightness; D5's threshold is then a second such threshold beside D3d's |
| "determining at least three subsets of wavelet coefficients based on the first threshold, the second threshold and the computed wavelet coefficients" | D5 with D3d, D3b or D3c and two different thresholds: zeroed, kept, enhanced. D3d alone has one threshold on the magnitude (two only if +k s and -k s count separately) |
| "modifying the at least three subsets via applying a sharpening transformation on at least one of the at least three subsets" | D3 |
| "recombining the at least three subsets into final wavelet coefficients" | The design applies one function per coefficient and never separates subsets; may be equivalent |
| "reconstructing a new component based on the final wavelet coefficients" | D7a or D7b |

Deciding terms: thresholds "based on a brightness of the image", then "subsets" and "recombining".
The description supports a broad reading of the first: it takes a "classic median wavelet
estimation" for the whole image, then adjusts it "for each pixel depending on the mean value
a_D[m,n]" (column 6), which is close to D6 carried through the D1 slope. D6 as a
variance-stabilizing transform keeps constant thresholds, so it is further away. Trigger: D6
(per-pixel form) with both D5 and D3; D6 with D3d alone is weaker. Earlier art (filed 2013-05-07):
Laine et al. 1994; Donoho 1995; the patent itself cites Laine, Fan and Yang 1995.

### S2. US 9,031,319 (Apple): Unclear, including on the leading path

Source: grant, columns 249 to 252 (page images). Independent claims: 1, 14, 20.

| Element (claim 1) | Design |
|---|---|
| "a YCC processing pipeline ... a luma component and two chroma components" in "an image signal processing system" | D1a or D1b, if software and Oklab or CIELAB count; D1c has no chroma components |
| "a multi-scale unsharp mask filter configured to obtain a plurality of unsharp signals by filtering the luma component" | D2a: the smoothed images c(1), c(2), ... |
| "a plurality of sharp signals representing differences between the one or more unsharp signals and the luma component" | **Deciding.** D2a: only the first detail is luma minus a blur; the others are blur minus blur. Taking every difference from the input would meet it |
| "a plurality of sharp lookup tables configured to vary the sharp signals so as to suppress the sharp signals when the sharp signals are beneath a coring threshold to reduce sharpening of noise" | D3d (nothing added up to k s), or D3c; whether a formula is a "lookup table" is the second question. D3a and D3b have no coring of each signal |
| "output logic ... combining one or more of the sharp signals with the luma component or one of the unsharp signals" | D7a or D7b |

Claim 20 (method) needs "coring the sharp signals by subtracting a coring threshold", which D3d does,
but "determined using a lookup table indexed to the luma component or one of the unsharp signals":
missing on the leading path, close with D6 (k s from the low-pass x). It also needs "an image signal
processor". Claim 14 needs "an imaging device": missing. Earlier art (filed 2012-05-31): Laine and
others 1994; Ricoh US 7,599,570; darktable 0.8 (2011-02-15); Hanika and others 2011.

### S3. US 9,641,820 (Apple): Does not read

Source: USPTO page images (OCR), columns 10 to 12. Independent claims: 1, 11, 21, with the same core.
Missing from every option: "determining a blue-chroma metric value based on the plurality of other
channel types", and denoising and sharpening the first channel according to that metric and to "a
texture metric value". The design classifies no pixels, and D1 keeps channels independent. Claim 21
also needs "an image sensor".

### S4. US 8,290,292 (Agfa): Unclear with D2b or D8; does not read on the leading path

Source: USPTO page images (OCR), columns 10 to 12. Independent claims: 1, 19, 20, same elements.

| Element (claim 1) | Design |
|---|---|
| "at least one approximation image is created at one or multiple scales" | D2: the smoothed images c(j) |
| "translation difference images are created by pixel-wise subtracting the values of an approximation image at a scale and the values of a translated version of said approximation image" | D2a: **missing**; it subtracts a smoothed image, not a shifted copy. D2b: met if, as in the published Mallat-Zhong filters, the detail filter is a two-tap difference. D8: each weight depends on such a difference |
| "a non-linear modification is applied to the values of said translation difference images" | D2b: D3b, D3c, D3d or D5 on the details. D8: the weight exp(-difference^2 / sigma_r) times the difference |
| "at least one enhanced center difference image at a specific scale is computed by combining said modified translation difference images ... with weights", which without the modification "would be equal to the detail image" | D2b: the synthesis filters; D8: the kernel sum, except that D8 also divides by the sum of its weights |
| "an enhanced image is computed by applying a reconstruction algorithm to the enhanced center difference image" | D7 |
| at least one of: "(1) said non-linear modification ... is steered by a characteristic computed out of said approximation image", "(2) said approximation image at a scale is filtered", "(3) said enhanced center difference image is filtered" | (1) D6. (2) arguably any D2, since c(j) is filtered to make c(j+1) |

Deciding term: "center difference image" (are D2b's synthesis output and D8's weighted sum one?).
The patent describes changing the detail after the sum, as D2a with D3 does, as the state of the art
it departs from (columns 6 and 7). D2c depends on its filters: a detail filter that is a plain
two-tap difference would raise the same question. Earlier art (priority 2007-07-20): Laine et al.
1994 (gain on dyadic details); Lu et al. 1994, cited in rows S5 and S6; Tomasi and Manduchi 1998
(bilateral weights, for D8).

### S5. US 8,081,832 (Agfa): Does not read

Source: USPTO page images (OCR), columns 9 to 12. Independent claims: 1, 7, 8, 9. Missing from every
option: "computing an amplification image at least one scale as the ratio of two images", one
combining modified and one combining unenhanced translation difference images, and then modifying the
detail image "according to the amplification image". D3 applies a function to y directly; D1c's ratio
is between new and old lightness and is applied to R, G and B, not to details.

### S6. US 8,050,513 (Agfa): Unclear with D2b or D8; does not read on the leading path

Source: USPTO page images (OCR), columns 8 to 10. Independent claims: 1, 8, 9, 10. Claim 10 is the
broadest: it drops "non-linearly" and the condition on the weights.

| Element (claim 10) | Design |
|---|---|
| "creating at least one approximation image at one or multiple scales" | D2: c(j) |
| "creating translation difference images by pixel-wise subtracting the values of an approximation image at the scale and the values of a translated version of said approximation image" | D2a: **missing**, as in S4. D2b: met if its detail filter is a two-tap difference. D8: the differences inside the weights |
| "modifying the values of said translation difference image" | D2b: any D3, even D3a, or D5. D8: the weights |
| "computing at least one enhanced center difference image at a specific scale by combining said modified translation difference images at that scale or a smaller scale with weights" | D2b: synthesis filters. D8: kernel sum |
| "computing an enhanced image by applying a reconstruction algorithm to the enhanced center difference images" | D7 |

Claims 1, 8 and 9 add "non-linearly" and weights such that "if no enhancement is performed, an
equivalent of a multi-scale decomposition of said image is obtained"; D2b with D3b, D3c, D3d or D5
may meet both. Deciding term: "center difference image", as in S4. This is the closer of the two for
D2b, because it lacks S4's last element. With D2a and D3a, changing before or after the sum gives
the same numbers, but the design creates no translation differences. Earlier art (priority
2006-12-11): Laine et al. 1994 and Lu et al. 1994, "Contrast Enhancement via Multiscale Gradient
Transformation" (cited by the patent), both close to D2b with D3; Tomasi and Manduchi 1998 for D8.

### S7. EP 1933273 B1 (Agfa): Does not read

Source: EPO publication server (B1 text, 2009-12-16), read through a page summarizer that quoted
only fragments. Claim 1; claims 8 and 9 refer back to it. Missing from every option: step (d), an
amplification image computed "as the ratio of 2 images", and step (e), modifying the detail image
"according to the amplification image at that scale". Same reasoning as S5.

### S8. US 9,002,134 (Riverain): Does not read

Source: USPTO page images (OCR), columns 7 and 8. Independent claims: 1, 7. Missing from every
option: "resizing the image and adjusting the image bit depth"; "histogram matching of the multiple
component images in accordance with a target distribution corresponding to at least one histogram
obtained based on at least one other image"; and multiplying the coarse residual "by a scalar design
parameter for dynamic range reduction". The description uses D2a's B3-spline transform, but no
independent claim turns on it. Earlier art for that transform: Starck and Murtagh.

### S9. US 10,290,108 (Shanghai United Imaging): Does not read

Source: USPTO PDF (OCR). Independent claims 1, 19, 20 share the same steps. Missing from every
option: decomposing the image a second time by "a second decomposition algorithm being different from
the first", and "replacing the low frequency sub-image" of one with that of the other. The design
makes one split and never changes the low-pass image.

### S10. US 9,299,130 (Tufts): Unclear, any option, including the leading path

Source: USPTO PDF (OCR). Claim 1 is the only independent claim, and is broad:

| Element (claim 1) | Design |
|---|---|
| "receiving a first input image" | the input |
| "generating ... N secondary outputs ... using N combinations of secondary image processes and/or parameter sets derived from the first input image" | **Deciding.** D3 or D5 on each level (or channel), each with its own threshold, if a changed level is a "secondary output" |
| "fusing the intermediate outputs to yield a processed output" | D7, if a plain sum is "fusing" |
| "including decomposing the first input image into different grayscale representations, separately processing the different grayscale representation to provide outputs, and fusing the outputs" | D2's levels, or D1's channels |

The description splits an image into "N grayscale representations by bi-dimensional empirical mode
decomposition", a sum of detail layers like D2. Elsewhere its secondary outputs are whole images
enhanced in different ways, which points away. Earlier art (priority 2013-03-15): Laine and others
1994; Starck and others 2003; darktable 2009 to 2011.

### S11. US 9,836,433 (Rockwell Collins): Does not read

Source: USPTO page images (OCR), columns 8 to 10. Independent claims: 1, 9, 17. Missing from every
option: "a parallax-correcting image registration technique in conjunction with two or more images".
The design uses one image.

### S12. US 8,712,151 (Intuitive Surgical): Unclear (D1a or D1b with any D3), including the leading path

Source: USPTO PDF (OCR). Independent claims: 1, 21. Claim 21 needs a camera and a display device
coupled to the module: missing. Claim 1:

| Element (claim 1) | Design |
|---|---|
| transforming "a first plurality of the color components of the first color space into a modified brightness component using a first transformation" | **Deciding.** RGB to lightness, then D3, if both together are one "transformation" |
| the first transformation "is different from a second standards transformation that transforms all color components of the first color space into a brightness component" | The D1 conversion alone is the standard one; with D3 the result differs |
| transforming "all the color components of the first color space into the chromatic components" | D1a, D1b. D1c computes none: **missing** |
| transforming the modified brightness and the chromatic components into new color components, giving "enhanced contrast" | the inverse of D1, if sharpening is contrast enhancement |
| "transmitting ... to a device" | output to a screen |

The description's main idea is a brightness made without red, which points away; but a dependent claim
(10) adds "less than all the color components", and one embodiment scales the levels of a Laplacian
pyramid by 1.5, 1.4 and 1.3. Earlier art (filed 2011-02-14): Toet 1992; Starck and others 2003; GIMP
"Wavelet sharpen" 2008; darktable 2009.

### S13. US 10,762,604 (Apple): Unclear (claim 13), including on the leading path

Source: USPTO page images (OCR), columns 20 to 22. Independent claims: 1, 13, 17. Claims 1 and 17 do
not read: they need to "determine one or more tones within the image" and apply changes based on them
(absent). Claim 13:

| Element (claim 13) | Design |
|---|---|
| "receiving, via enhancement circuitry, a high resolution luma channel and a low resolution luma channel each corresponding to an image" | High: the D1 luminance. Low: only if a smoothed image c(j+1) counts. In D2a, D2b and D8 it has the same number of pixels; in D2c with downsampling it has fewer |
| "comparing ... the high resolution luma channel and the low resolution luma channel to generate differences" | D2a version 1: c(0) - c(1) |
| "generating ... a first change to the high resolution luma channel based at least in part on the differences" | D3 on that level |
| "a second change ... based at least in part on: a boost to a range of frequencies of the high resolution luma channel; and a correction minimizing undershoot or overshoot of the boost at edges of the image" | Boost: D3 on another level. Correction: D3d's limit may be one; D3a, D3b and D3c have none |
| "enhancing ... based at least in part on a blend of the first change and the second change" | D7a: the sum over levels |
| "outputting the enhanced luma channel" | D7, then the inverse of D1 |

Deciding term: "low resolution luma channel"; next, "a correction minimizing undershoot or overshoot".
The description's low-resolution input is the image before upscaling, or a sample of it such as "1
out of 4 pixels" (column 17), which points away from an undecimated smoothed image. Closest option:
D2c with downsampling and D3d. Earlier art (filed 2018-08-02): Laine et al. 1994; Starck and Murtagh.

### S14. US 11,727,540 (Samsung): Does not read

Source: grant (OCR). Independent claims: 1, 8, 10, 16, 22. Claim 1 needs "an edge map" (D3b comes
near) and "a bright halo mask and a dark halo mask based on the edge map" as upper and lower limits:
missing; D3d's limit is one setting and has no mask. Claim 8 is closer: "multiple Gaussian filtering
operations" and combined intermediate sharpened images, but each needs "non-local filtering for noise
reduction": missing. Claims 10, 16 and 22 need several frames from an under-display camera.

### S15. US 8,805,114 (Texas Instruments): Does not read

Source: USPTO page images (OCR), columns 8 and 9. Independent claim: 1. Missing from every option:
"applying LTI (Luminance Transient Improvement)", "applying CTI (Chrominance Transient Improvement)",
a mask "to differentiate between strong and soft transitions" and one "to differentiate between flat
and busy areas of the image".

### S16. US 8,761,537 (ViXS): Does not read

Source: USPTO page images (OCR), columns 13 to 18. Independent claims: 1, 8, 9, 12, 20, 22, 24, 27, all
for "a video signal". Missing from every option:

- Claims 1, 8, 9, 12, 20, 22: a first stage giving a "transient-adjusted pixel value" that feeds a
  second, whose output is "based on at least one adaptive gain value, a high-pass filter of the window
  of pixel values, and the transient-adjusted pixel value" (claim 12, the broadest). D3 is one stage;
  D5 before D3 shrinks details and improves no transient.
- Claims 24 and 27: output chrominance "based on the first adjusted chrominance value, the input
  chrominance value, and the input luminance value". D1 keeps channels independent.

### S17. US 8,131,103 (Philips): Unclear with D6 plus D3; does not read on the leading path

Source: USPTO page images (OCR), columns 10 to 12. Independent claims: 1, 9, 11, same elements.

| Element (claim 1) | Design |
|---|---|
| "input pixel values being limited to a range" | Floating-point input; no fixed range is stated |
| "average filtering the input pixel values to obtain average brightness values" | D2's low-pass images |
| "applying a luminance mask to the average brightness values to obtain a masked value ... being different for average brightness values in a sub-range of the range than for pixels outside the sub-range" | Leading path: **missing**; no gain or threshold depends on brightness. With D6: the noise level computed from x may be one |
| "detail filtering the input pixel values to obtain a detail value indicative for an amount of detail" | D2's detail y |
| "applying a non-linear function to the input pixel values", its gain "dependent on both the masked value and detail value", higher outside the sub-range and higher for "more high frequency content" | With D6: f depends on y and s(x), but it is applied to detail coefficients, not to pixel values |

Deciding terms: "luminance mask", and "a non-linear function to the input pixel values". The
description's function is a tone curve such as a gamma (columns 5 to 7), which points away from D3.
D3c's sigmoid alone does not trigger it. Earlier art (priority 2005-09-30): Laine et al. 1994.

### S18. US 8,228,560 (ACD Systems): Does not read

Source: grant (page images and OCR). Independent claims include 1, 14, 32, 33, 36 to 44, 53, 54, 63,
66, 71, 77, 78, 81 and 88; some formulas were not legible. The shortest (37) needs a user-adjustable
"response curve being a function of the entire range of pixel color values", and "local multipliers by
applying the response curve to the filtered image". Missing: D1c's multiplier is the ratio of new to
old lightness, not a tone curve applied to a blurred image. Claims 66 and 71 need a percentage of
pixels out of range; 77, 78 and 81 a mobile capture device; 88 a server and client.

### S19. US 9,349,161 (Canon): Does not read

Source: USPTO page images (OCR), columns 12 to 14. Independent claims: 1, 3, 4, 5, 10, 11. Missing from
every option: any use of saturation.

- Claims 1, 3, 4: enhancement "performed for a pixel, of the image, with a saturation lower than a
  predetermined threshold". The design has no saturation threshold; it treats every pixel alike.
  These claims also need the brighter pixel at an edge enhanced "by an amount of enhancement smaller
  than that of the pixel with the first luminance", which D6 could cause but the leading path does
  not aim at. If the saturation words were read as met by enhancing all pixels, low-saturation ones
  included, D6 with D3d would need a second look.
- Claims 5, 10, 11: suppression where the luminance rises and "a saturation value of the pixel of
  interest is smaller than a first saturation value".

### S20. US 9,466,008 (Samsung Display): Does not read

Source: USPTO page images (OCR), columns 11 and 12. Independent claims: 1, 10, 12. Claims 1 and 10 need
"an absolute value of Gradient and an absolute value of Laplacian of the input image" for a line gain.
Claim 12, the broadest, needs "a line gain corrector to calculate a blend coefficient based on the
input image and the line gain and to correct the line gain based on the blend coefficient". Missing
from every option: that blend coefficient. D3's gain is a user amount, and D3d's limiting depends on
the coefficient alone.

### S22. US 8,295,632 (Yissum), lapsed: read because it was named

Status: "Expired - Fee Related" on Google Patents, 2026-12-28; no dated lapse event was shown.
Source: page tool. Independent claims 1, 8 and 13 share the same steps: prediction by "computing
weighted averages of pixel values that gives more weight to pixels that are close in spatial distance
and color attributes", an update step, copying to a coarser grid, changing details "depending on their
magnitude", and going back to a "finer grid having more pixels". D2a to D2c have fixed weights, so they
lack the first; D8 has such weights but neither the update step nor the coarser grid.

### S36. US 9,697,588 (Intuitive Surgical): Does not read

Source: page tool, quoting claim 1, the only independent claim. Missing: "transporting ... sharpness
information from" one color component's level "to a same transformation level representation" of
another. D1 keeps channels independent. Adding luminance detail to the color channels would meet it.

### S38. US 11,551,336 (Apple): Does not read

Source: page tool. Independent claims: 1, 11, 18. All identify "one or more tones" or "a color tone" in
the image and adjust the areas where it appears. The design detects no tones.

### S39. EP 1,933,272 B1 (Agfa): Unclear with D2b or D8; does not read on the leading path

Source: page tool (partly paraphrased). Claim 1 is the only independent method claim. Its steps match
claim 1 of S6: "translation difference images", a non-linear change to them, a weighted combination
that would otherwise "equal the detail image at said specific scale", and reconstruction. The answer
is the same as for S6, and so is the deciding term, "center difference image". National status after
grant was not checked.

### N1. US 8,244,034 (Nikon): Reads with D5c (claim 25); otherwise Unclear (claim 22)

Source: USPTO PDF (page images and OCR). Independent claims: 1 to 9, 13 to 16, 19, 22, 25, 30, 33, 34.

Claim 25, against D1 + D2 + D5 with **D5c** (more levels for color than for luminance) and D7a:

| Element (claim 25) | Design |
|---|---|
| "an original luminance component image ... and an original chrominance component image ... are individually input" | D1a or D1b |
| "at least one luminance component band-limited image is generated by filtering", and the same for chrominance | D2, per channel |
| a luminance, and a chrominance, "noise signal is extracted by using the ... band-limited image" | D5: the part removed, y - f(y) |
| "a noise component is removed from the original luminance component image based upon the luminance component noise signal", and the same for chrominance | D7a: output = input + the sum of f(y) - y |
| the two noise signals "are made to assume frequency characteristics different from each other either by setting different frequency bands for the luminance component band-limited image and the chrominance component band-limited image or by assuming different filter characteristics" | **D5c**: color uses coarser levels that luminance does not. With the same levels and filters: **missing** |

Claim 22, without D5c, meets the same steps with "a plurality of frequency band images" and noise
signals "synthesized to generate a single ... noise signal" (D7a). It then needs that "synthesis
processing executed in the luminance component noise synthesis step is different from synthesis
processing executed in the chrominance component noise synthesis step so that different frequency
characteristics are assumed". In the design both sums are alike and only the thresholds differ, one
amount scaling every level. **Deciding:** "synthesis processing ... is different". D5c, or separate
per-level strengths for color, would bring it much closer.

The other independent claims need noise removed or extracted from the low-frequency images as well:
missing, as D5 changes detail coefficients only. Most also need "resolutions decreasing". With D7b
the noise signal is never formed as such, but the arithmetic is the same. Only luminance or only color
being denoised would lack half of claims 22 and 25. The analysis assumes that both run together.
Earlier art (priority 2006-03-31): Kodak US 7,257,271, published 2005-06-23; Donoho 1995.

### N2. US 8,238,683 (Nikon): Unclear (only D5 followed by D3c)

Source: USPTO PDF, read from page images. Independent claims 1, 3, 7, 10, 12, 13, 14, 15, 17, 18,
21, 22 (23 is an apparatus holding claim 22). Priority 2006-03-31.

Claim 1 (22 is the same method as a stored program), against D5 then D3c:

- "a plurality of band-limited images with resolutions decreasing in sequence": D2c with
  downsampling. The description uses "resolution" for pixel count (1/2, 1/4), which D2a, D2b and
  D2c without downsampling keep constant; a reading as fineness of detail would include them.
- "virtual noise removal processing is executed individually for each of the band-limited images":
  D5, if "virtual" covers a removal whose result goes on to the output. The description uses the
  word for a removal made only to extract noise.
- "actual noise removal processing ... based upon the band-limited images from which noise has been
  virtually removed": D3c, which shrinks small coefficients of D5's output.
- "a noise-free image of the original image is obtained": D7.
- the two removals "are differentiated in correspondence to a frequency band": D5's threshold and
  D3c's curve each follow their own per-level statistics; whether that is enough is also unclear.

Decisive term: **"virtual noise removal processing"**. On the leading path D3d leaves coefficients
up to k s unchanged, so there is no second noise removal and claim 1 lacks an element.

The other claims lack an element in every option:

- 3: a second step where noise is "re-extracted ... based upon the noise components" of the first.
  D5 finds the removed part once. Scaling that removed part level by level would need a new reading.
- 7, 10, 21: noise found in one band used to extract noise in another. Levels are independent.
- 12 to 15: noise from "each low-frequency image". D5 works on detail coefficients only.
- 17, 18 (sharpening): "applying a band pass filter to each low-frequency image and ... to each
  high-frequency image", with both edge images combined. D3 scales detail coefficients without
  filtering them again, and D7a adds nothing from the low-pass image.

The patent's own background says its reference 3 (US 6,754,398) already combined changed subband
parts by inverse transform and added them to, or subtracted them from, the original, as D7a does.

### N3. US 8,369,640 (Nikon): Does not read

Source: USPTO PDF, read from page images. Independent claims 1, 4, 7, 8, 9, 10 share five steps. D5
with D7a resembles two of them: "separating an original image into a temporary noise-free image and
a temporary noise component" and removing noise. Missing in every option: "determining a fine edge
component ... contained in the temporary noise component based upon a level of the extracted edge
component" and "extracting an actual noise component by excluding the fine edge component". D3b
after D5 finds edges in denoised coefficients, but uses them only for gain, never to correct what
D5 removed. Restoring detail that D5 removed near strong edges would need a new reading; claims 8
(subband image) and 10 (luminance and chrominance planes) would then fit D2 and D1.

### N4. US 8,059,910 (Nikon): Does not read

Source: USPTO PDF, read from page images. Independent claims 1, 6 (9 and 10 put claim 1 in a medium
and an apparatus). Claim 1 needs a "second high-frequency component through second high-pass filter
processing executed on the extracted first high-frequency component", then noise found "by
multiplying the second high-frequency component by a weighted Gaussian coefficient". Claim 6 needs
the noise removal, a "correction component" added back, and the whole operation "repeated at least
once", again with Gaussian weights. Missing in every option: D2 filters each band once, D5 uses
hard or soft thresholds and runs once. A Gaussian-shaped shrinkage curve would remove one of these
differences.

### N5. US 8,265,412 (Nikon): Does not read

Source: USPTO PDF (OCR). Independent claims: 1, 13, 14, 19, 24. All extract a noise component, then
compare it with the noise index "again" (or, in 14, with a noise distribution) to exclude "false"
noise before removal. Missing: D5 uses one comparison, and never tests the removed part.

### N6. US 8,249,341 (Nikon): Unclear with D6 and D5; does not read on the leading path

Source: USPTO PDF (OCR). Independent claims: 1, 16, 20.

- "converting the original image to an image in a work color space assuming specific gradation
  characteristics", removing noise there, and converting to "an output color space" (16): D1a or D1b.
- "setting smoothing intensity ... based upon a ratio between a differential of the gradation
  characteristics in the output color space and a differential of the gradation characteristics in the
  work color space" (16; claim 1 has the same ratio): **deciding**. D6 multiplies the noise level by
  the slope of the D1 conversion, which is a ratio of such differentials when the output is linear.
  The patent uses it to even out smoothing in the output; D6 uses it to state the noise in the work
  space. On the leading path no slope is used: **missing**.
- Claim 20 also needs an edge component "detected in the original image": missing.

A noise level calibrated in the work space, with no slope, would avoid the question. No earlier art
for this step was looked for (priority 2007-02-28).

### N7. US 8,120,679 (Nikon): Unclear (D3d with D4b; D3c)

Source: Google Patents page, claims as extracted by the fetch tool. Independent claims 1, 5, 6
(claims 3, 4 and 7 put claim 1 in an apparatus, a camera and a medium).

Claim 1, element by element, against D3d + D4b + D7a:

- "extracting edge components based upon the original image": the D2 detail coefficients.
- "correcting the extracted edge components by attenuating the individual edge components": D3d's d
  (soft threshold, then the limit) is an attenuated copy of y; D3c also shrinks small coefficients.
- "so that a frequency distribution related to intensity of the edge components approximates a
  Gaussian distribution with a specific width": **deciding element**. D3d has no such aim, and
  soft-thresholded coefficients pile up at 0. Whether the result "approximates" one is not settled
  by the claim text.
- "the specific width used with the Gaussian distribution matches a width of a noise fluctuation
  index value set for the original image": s is a noise level set for the image, but it sets the
  threshold, not the width of the result. The limit is a separate setting. Tying the limit to s
  would bring the design closer.
- "executing edge enhancement for the original image based upon the corrected edge components": D7a.

Claims 5 and 6 need the same Gaussian shape, and also correct the "synthesized edge components"
after the levels are combined. The design changes coefficients per level only, so that step is
missing. D3a and D3b do not attenuate, so claim 1 is not met by them. Prior art before 2008-08-01:
soft thresholds (Donoho 1995), adaptive wavelet gain (Laine 1994).

Context for the deciding element, from the description of row N8 (a continuation of this patent):
its own curve is e' = e exp(-e^2 / sigma^2), which keeps weak edges and drives strong ones to 0
("intense attenuation"). It sets this apart from related art whose output "monotonically increases"
with the input (paraphrased; it names US 6,754,398 and JP 2005-353102). D3d's d and D3c's f both
rise steadily with y, which points away from the claim, but the claim text itself does not say so.

### N8. US 8,339,484 (Nikon): Unclear (D5 followed by D3d with D4b)

Source: USPTO PDF, read from page images. Independent claims 1, 12, 14, 16 (10 and 11 put claim 1
in an apparatus and a camera; 16 is claim 1 on a medium). Priority 2008-08-01.

Claim 12, against the leading path with D5 switched on:

- "separating the original image into a noise component and a noise-free image": D5; the part it
  removes is the noise component, though the design never uses that part separately.
- "extracting a true edge component of the original image based upon the noise-free image": the
  detail coefficients left after D5, which D3 works on.
- "extracting a true edge component by eliminating a residual noise component contained in the edge
  component from the edge component based upon a level of the noise component": **deciding element**.
  D3d subtracts k s from what D5 left, and s is an estimated noise level for the image. The
  description instead uses the separated noise value at each pixel. If "a level of the noise
  component" covers one estimate such as s, this is met; if it means the separated noise, it is not.
- "executing edge enhancement for the original image based upon the true edge component": D7a.

Decisive term: **"a level of the noise component"**. Without D5 no noise-free image exists, so
sharpening alone lacks the first element. With D5, sharpening by D3a lacks the residual-noise step;
D3b and D3c take their threshold from the level's coefficients (D4a), not from a noise level.

The other claims lack an element in every option. 1 and 16: "estimating a ratio of a residual noise
component contained in the edge component to be more significant if an absolute value of the
extracted noise component is greater"; the design makes no estimate from the removed part. 14: also
"excluding a residual edge component contained in the noise component"; D5's removed part is never
corrected. Prior art before 2008-08-01: soft thresholds (Donoho 1995); this patent's background says
US 6,754,398 already removed a noise component from the edge component before adding it back.

### N9. US 7,983,511 (Adobe): Unclear (only D6's variance-stabilizing transform with D5)

Source: USPTO PDF, read from page images. Independent claims 1 (medium), 18 (method), 19 (system),
with the same steps:

- "transforming an input linear space image containing noise into flat noise space ... in which the
  noise is independent of signal values": met by D6's Anscombe or square-root transform; **missing**
  without it (the leading path, D4b with a single s; the cube root of D1a is not made for this).
- "applying an edge-preserving noise filtering technique to the flat noise space image": D5.
- "identifying detail pixels and non-detail pixels in the flat noise space image, wherein the detail
  pixels indicate edges": **deciding element**. The design classifies no pixels, but D5's hard
  threshold sorts each coefficient into kept or zeroed, and in D2a and D2b there is one per pixel.
- "a different filter is applied to the detail pixels than the filter applied to the non-detail
  pixels": the same question; D5 applies one function to all coefficients.
- "transforming the flat noise space image with reduced noise into linear space": D6's inverse.

D6's other form (variance looked up per pixel, no transform) lacks the first element. Prior art
before 2010-11-29: dcraw's wavelet denoise (square root, à trous, soft threshold, 2007-02-22).

### N10. US 8,374,457 (Adobe): Does not read

Source: grant (OCR). Independent claims: 1, 21, 31. All apply "a structure-preserving filter to the
data representing the initial noise layer to extract image structure" and add it back to the denoised
image. Missing: D5 never filters the removed part.

### N11. US 7,983,503 (Zoran, now Qualcomm): Does not read

Source: USPTO PDF, read from page images. Independent claims 1 (apparatus), 12 (method). Claim 12
needs "downscaling ... the input image data to a plurality of different levels", then, per level,
"a plurality of serially connected non-linear filter units" that are "edge preserving filters", with
one level's output "upscaled" and fed to the next. Missing: D5 applies one threshold per level, not
several filters in series. D2a, D2b and D8 also do not downscale; D2c with downsampling does, but
still lacks the serial filters.

### N12. US 9,135,681 (STMicroelectronics): Does not read

Source: USPTO PDF, read from page images. Independent claims 1, 7, 11. All need "a dynamic range of
a luminance signal" and of both chrominance signals, a weighting coefficient from those three
ranges, and a chroma average whose weights fall with "a difference between a luminance of a
respective pixel within the neighborhood and a luminance of the central pixel". Missing in every
option: no local ranges, and D1 keeps channels independent. D8 has weights that fall with a pixel
difference; if color were ever weighted by luminance differences, that element would be met, but not
the dynamic ranges.

### N13. US 9,142,012 (Apple): Does not read

Source: grant, columns 252 to 254 (page images). Independent claims: 1, 13. Both average differences
between a pixel and its neighbors, where a neighbor's difference "is included in the average only when
a second difference ... is within a noise threshold". Missing: D2a includes every tap, and D5 tests
the finished detail coefficient, not each neighbor. D8 weights each tap smoothly and never excludes
one; a cut-off in D8's weights would need a new reading. Claim 13 also bases the threshold on "two of
the three components".

### N14. US 9,710,896 (Apple): Unclear with D6 and D5 on color; does not read on the leading path

Source: grant, columns 253 and 254 (page images). Independent claims: 1, 9, 15. Claim 1:

| Element (claim 1) | Design |
|---|---|
| "receiving image data in YCC format into logic of an image signal processor" | D1; whether software on a computer is an "image signal processor" is **deciding** |
| filtering noise from a chrominance component "using a sparse filter and a noise threshold" | D2a (taps with gaps) and D5 on color |
| "the noise threshold is determined based at least in part on two of the components of the image data" | **Deciding.** Leading path: **missing**, as s comes from the channel itself. D6: noise in an Oklab or CIELAB color channel depends on the signal in several channels |
| "the sparse filter comprises a plurality of zeros employed as filter coefficients configured to avoid sampling a portion of the image data" | D2a, from the second level on |

Claim 15 is alike. Claim 9 needs "an imaging device" and a two-dimensional lookup table: missing.
Taking the color threshold from the luminance noise estimate as well would bring the leading path
closer. Earlier art (filed 2012-05-31): dcraw 2007 (à trous, soft thresholds); GIMP wavelet denoise.

### N16. US 8,532,373 (Texas Instruments): Does not read

Source: USPTO PDF, read from page images. Independent claims 1, 10. Both need "receiving a Bayer
domain image with four color channels", modifying the channels' coefficients "jointly", and
"computing joint luminance coefficient arrays at each level". Missing in every option: the input is
demosaiced RGB and D1 changes each channel independently. "Adaptive noise thresholds for each
coefficient" would be met by D6's per-pixel variance, so moving this work before demosaicing, or
steering color by luminance, would need a new reading.

### N17. US 7,778,484 (Seiko Epson, now 138 East LCD): Does not read

Source: USPTO PDF, read from page images. Independent claims 1, 11, 16. All compute
"FeatureEnergy" as "NISE + NeighborEnergy" (or "SSE + NeighborEnergy" at the last scale), NISE
being "the normalized inter-scale energy". Missing in every option: D3 and D5 look at one
coefficient, never at the next scale or at neighbors. D5b uses one variance per level, not this
formula. D2a also has one detail band per level, not "a plurality of wavelet detail subbands".

### N18. US 12,254,603 (Google): Does not read

Source: USPTO PDF, read from page images. Independent claims 1 (method), 11 (apparatus). Met: "2-D
wavelet coefficients at a plurality of levels", thresholding, and rebuilding the image. Missing in
every option: "identifying a flat region of the subband ... comprising blocks of the subband having
a variance no higher than a first threshold variance"; a "flat block set" common to the levels; and
a threshold taken from the variances of those blocks. D4b uses one median over the whole finest
level, D4a and D5b one deviation per level. An automatic noise estimate from flat blocks would need
a new reading.

### N19. US 10,223,772 (Algolux, now Qualcomm): Does not read

Source: USPTO PDF (OCR). Independent claims: 1, 14. Both compare "pixel patches" around two pixels of a
raw image, then apply a bilateral filter with a guide. Missing: the design compares no patches.

### N20. US 9,479,744 (Samsung): Does not read

Source: USPTO PDF, read from page images. Independent claims 1 (processor), 13 (mobile device). Both
need shot noise cancelling "on the Bayer image signal" by "one of a strong low pass filter and a
weak low pass filter", chosen after computing "a flatness of the Bayer image signal". Missing: the
design works on demosaiced RGB, has no pair of low-pass filters and tests no flatness. D6's lookup
of noise by brightness resembles only the claimed table of "variation values".

### N21. US 12,288,313 (AMD): Does not read

Source: USPTO PDF, read from page images. Independent claims 1, 5, 13, 18. All denoise an image
first, then need "downscaling the denoised image", "upscaling the downscaled image" and "fusing"
the result with the denoised image (claims 5 and 18: by a "residue image" per level). Missing: D2a
and D2b never downscale. D2c with downsampling splits the noisy image first and D5 then changes
only detail coefficients, so no denoised image is downscaled. Running D5 level by level on the
smoothed image, with downsampling, would come close.

### N22. US 12,254,601 (Samsung): Does not read

Source: grant (page images and OCR). Independent claims: 1, and matching device and medium claims. The
input is "a blended red-green-blue (RGB) image frame", and "the filtering of the red and blue color
channels ... is based on image data of the denoised green color channel". Missing: D1 keeps channels
independent.

### N23. US 8,599,289 (Nikon): Does not read

Source: USPTO PDF, read from page images. Independent claims 1 (system), 7 (method). Claim 7:
"generating a de-noised image ... using a de-noising algorithm" (D5); "computing a base layer from
the captured image and the de-noised image" (**missing**: D2 smooths one image and never uses the
noisy and denoised images together); "computing a details layer by subtracting the base layer from
the captured image"; "merging the details layer and the de-noised image". Claim 1 also needs "joint
bilateral filtering on both". D7a adds changed coefficients to the input, not a details layer to a
denoised image. Guiding D8's weights by a denoised copy would meet the missing element.

### N24. US 9,171,355 (Qualcomm): Does not read

Source: USPTO PDF, read from page images. Independent claims 1, 8, 18, 24. All need an infrared
image beside the visible one, and "generating a gradient scale map from the gradient vectors in the
NIR image and the gradient vectors in the visible light image". Missing in every option: the design
has one input image and no such map.

### N25. US 8,149,336 (Honeywell): Does not read

Source: USPTO PDF, read from page images. Independent claims 1, 5, 8, 11, 14. All need "blending
said first filtered output with a second filtered output" from "a previous noise-reduced video
frame" (wording varies slightly), and a "local standard deviation over non-overlapping image
blocks". Both are missing: the design handles one still image and has no blocks.

### N26. US 11,164,295 (M. E. Stewart): Does not read

Source: grant (OCR). Independent claims: 1, 12. Both need pyramid levels of "a unique parameter
sampling resolution" and an "auto throttle" using "pattern masking" or "a parameter frequency
envelope derived from the frequency isolation representation". Missing: D3d's limit is a fixed
setting that looks at one coefficient.

### N27. US 11,967,046 (M. E. Stewart): Does not read

Source: USPTO PDF (OCR). Independent claims: 1, 20. Both need a "frequency blender with dynamic
headroom management and throttling that includes modifying [the] blended representation at lower
resolutions". Missing: D7 only adds, D3d's limit is not derived from headroom, and D2a and D2b have
one resolution. A limiter that watches the available range would need a new reading.

### N29 to N31, N33, C1, C3, C5, C6: Do not read

- **N29, US 8,310,567 (Samsung)**, grant: a Bayer-domain signal, and models of dark-current, shot and
  fixed-pattern noise. The design has demosaiced RGB, and D6 has no dark-current or fixed-pattern part.
- **N30, US 11,423,514 (Contrast)**, page tool: claim 1 needs several sensors, claim 9 downsampled HDR
  video; both need a DCT and quantization.
- **N31, US 11,888,506 (Aeronix)**, page tool: signal detection in a time and frequency array, with "an
  object detection block".
- **N33, EP 2,824,638 (Canon)**, page tool: "reconstruction processing on projected images", that is,
  tomography.
- **C1, US 7,809,208 (Microsoft)**, grant: independent claims 1, 5, 13, 20 clamp to the largest and
  smallest value in a window. The design excludes this.
- **C3, US 10,846,829 (Ambarella)**, grant: detects edges and samples along a line perpendicular to one.
- **C5, US 10,600,167 (Nvidia)**, page tool: needs the prior frame and "verifying that the first sample
  and the second sample are located on a same surface".
- **C6, US 11,600,036 (Nvidia)**, page tool: needs "temporal ray-traced samples".

## Search log

All on 2026-12-28. "GP" and "Web/GP" are web searches restricted to patents.google.com, "Web" an
unrestricted one; each returns about ten links with no total. Rows named in **Result** use the numbers
above. A first try refused by Google Patents was often answered later the same day.

| Database | Query | Result |
|---|---|---|
| GP | patent wavelet image sharpening luminance chrominance separate gain per decomposition level | rows S21, S28 |
| GP | patent multi-resolution detail enhancement gain lookup table per frequency band luminance chrominance digital camera image sharpening | row S21 |
| GP | patent local contrast enhancement Laplacian pyramid detail layer gain nonlinear sigmoid coefficient amplification 2012 | rows S12, S23 |
| GP | patent undecimated "a trous" wavelet image sharpening B3 spline edge enhancement | row S22 |
| GP | patent hexagonal wavelet transform image enhancement hexagonal filter bank | no hexagonal enhancement candidate |
| GP | patent wavelet coefficient threshold standard deviation of subband edge enhancement amplify coefficients above threshold | US7599570 |
| GP | Intuitive Surgical multi-resolution sharpness transport across color channels patent Laplacian pyramid luminance chrominance sharpness | none added |
| GP | Apple patent multi-band sharpening luma chroma pyramid image signal processor detail enhancement per band gain | rows S2, S3 |
| GP | Qualcomm OR Samsung patent wavelet decomposition edge enhancement gain per level threshold image processing 2014 granted | rows S1, S15 |
| GP | Agfa MUSICA patent multiscale contrast enhancement detail images nonlinear conversion pyramid Vuylsteke 2008 2010 filed | rows S4, S24 |
| GP | CIELAB L*a*b* wavelet sharpening chroma channel separate sharpening amount patent color image multiscale | none added |
| GP | Adobe patent image detail enhancement multi-scale Laplacian slider sharpening clarity luminance patent Paris local Laplacian filters US8 | none |
| Web | "sharpness transport" multi-resolution across color channels patent US 12/946,634 | rows S36, S37 |
| GP | "local Laplacian" filtering patent detail enhancement remapping function pyramid coefficients Adobe OR MIT OR Google granted | none |
| GP | Nik Software OR Google patent selective enhancement control points multi-resolution structure detail sharpening output sharpening | none added |
| GP | Canon patent image processing apparatus sharpness correction frequency band decomposition multiple resolution gain luminance color difference 2015 | none added |
| GP | Fujifilm OR Nikon patent multiple resolution decomposition high frequency component emphasis gain per band ... 2009 filed | row S8 |
| GP | Carestream OR Philips OR Siemens patent multiscale image enhancement detail coefficients gain dependent on standard deviation radiograph 2008 2012 | none added |
| GP | CN patent wavelet transform Lab color space image sharpening enhancement nonlinear gain 小波 锐化 增强 Lab | none added |
| GP | patent edge-preserving or multi-scale decomposition detail boost "modulus maxima" wavelet edge amplification gain at edges granted 2008-2016 | US5717791 |
| GP | patent image sharpening "pyramid" "gain" each layer luminance and chrominance user adjustable detail slider raw developer software 2010 granted US DxO OR "Phase One" OR Microsoft | none added |
| GP | patent image enhancement detail layer amplification sigmoid function amplify coefficients above noise threshold multi-scale decomposition 2010s "S-shaped" gain curve wavelet | none added |
| Web (extended) | patent boosting detail coefficients multi-scale decomposition user-specified gain for each scale "sharpening" granted US 2014 2016 2018 ... Adobe "detail" "clarity" | row S25 |
| GP | Sony patent image processing sharpness enhancement multi-resolution band gain ... 帯域分割 鮮鋭化 ゲイン 多重解像度 特許 | none added |
| GP | CN granted patent image sharpening wavelet decomposition Lab channel 图像锐化 小波分解 细节增益 专利 B3样条 à trous 增强 | rows S8, S35 |
| Web (extended) | "local contrast enhancement" OR "clarity" patent multi-scale detail layers amplify granted Google OR Apple OR Nvidia OR Huawei 2016 2019 ... | row S18 |
| GP | patent image sharpening undecimated multi-scale decomposition gain determined from standard deviation of detail coefficients of each level filed 2012 granted | none added |
| GP | patent ultrasound OR endoscope OR x-ray multiscale detail enhancement sigmoid gain function subband coefficients granted filed 2010 2015 | none added |
| GP | patent mammography multiscale edge enhancement wavelet threshold gain adaptive nonlinear dyadic wavelet filed 2007 2012 granted US EP | none added |
| GP | Marvell OR Nvidia OR Intel patent multi-band sharpening pyramid image signal processor per level sharpening strength luma chroma granted 2016 2020 | row S26 |
| GP | Apple patent chrominance and luminance enhancing systems and methods multi-scale sharpening US10762604 | rows S13, S38 |
| GP | EP patent image enhancement decomposition into frequency bands amplification per band color channel separately Philips "detail enhancement" 2011 granted ... | row S17 |
| GP | patent hexagonal lattice image processing multiresolution filter bank resampling square to hexagonal sharpening granted | no candidate |
| GP | Olympus OR Panasonic OR Ricoh patent 多重解像度 エッジ強調 輝度 色差 ゲイン 階層 画像処理装置 鮮鋭化 ウェーブレット | row S19 |
| GP | Adobe patent texture slider enhance medium frequency detail multi-scale image editing 2019 2020 granted "frequency bands" detail adjustment raw | none |
| GP (extended) | stationary wavelet transform image sharpening patent color image luminance detail coefficients multiplied by gain granted claim 2010-2020 | none added |
| GP | Canon radiation image multi-frequency processing enhancement coefficient each frequency band ... filed 2008 2014 granted US | not triaged: JP6121013B2, US10292672B2 |
| GP (two) | Samsung OR Qualcomm patent Laplacian pyramid sharpening luma detail gain per layer image signal processor granted 2017 2022 | row S20 |
| GP | methods and systems for image processing US10290108 multi-scale decomposition enhancement normalize radiological | rows S9, S30 |
| GP | patent image enhancement "multi-scale" detail amplification luminance and chrominance ... L a b ... 细节增强 分层增益 亮度 色度 专利 授权 | none added |
| Web | EP1933273 Agfa "contrast enhanced image using multiscale analysis" US patent Vuylsteke translation difference images ... | row S39 |
| Web (extended) | Adobe Eric Chan OR Sylvain Paris patent "Laplacian pyramid" detail tone adjustment "clarity" ... US8666148 | none added |
| Web | US9317930 Apple ... multi-scale unsharp mask luma sharpening radial gain granted | row S29; claim excerpt for row S2 |
| GP | patent halo-free sharpening multi-band image "each band" gain "user" sharpening "frequency bands" luma chroma Nikon OR Olympus ... | row S14 |
| Web | Adobe patent "Laplacian pyramid" edge-aware filtering remapping "local Laplacian" Paris Hasinoff patent US 8,9 granted ... | paper only |
| GP | patent sharpening only at edge pixels wavelet coefficient local maxima multiply gain exceed threshold each scale ... filed after 2007 | no new candidate |
| GP | patent sharpening threshold proportional to standard deviation of detail layer of each pyramid level ... 2016 | no new candidate |
| GP | patent convert RGB to CIELAB multi-scale decompose L channel and a b channels separately enhance detail ... granted | row S10 (already listed) |
| GP page | status and summary: US9407890, US8295632, US7599570, US7564585, US8639056, US8712151, US9641820, US9002134, US8805114, US8487958, US8290292, US9031319, US7676103, US8532429, US8600188, US8472748, US8417050, US5717791, US7783125, US10762604, US9374478, US8131103, US8731318, US9123126, US8228560, US7245751, US20100142790, CN101882305A, WO2014106470A1, EP1150248A2, US9349161, US20120301046 (grant US8761537), US8428324, US8761537, US9466008, US10290108, US9299130, EP1933273, US8081832, US8050513, US9978121, US11727540, US9836433, US20240233100, US20220405886, EP2564373A1, US8294781, US9275446, US8666148 | loaded |
| GP page | EP2017786B1 | HTTP 404 |
| GP page | US20140184916A1, US8873880B2, US9697588B2, EP1933272A1, US7809208B2 | refused: redirect to google.com/sorry, not followed |
| Web | prior-art queries: Holschneider 1989; Shensa 1992; Mallat Zhong 1992; Simoncelli Adelson 1990; Toet 1992; Starck et al. 2003; Vuylsteke Schoeters 1994; Laine et al. 1993 SPIE; darktable atrous history; GIMP wavelet sharpen (2); Hanika et al. 2011; Starck Murtagh multiresolution support; Starck Murtagh 1994; à trous B3 mask; RegiStax history; Laine Fan Yang 1995; EP 0527525 | see Prior art |
| Crossref | 10.1016/0167-8655(92)90056-6, 10.1109/34.142909, 10.1109/5.54805, 10.1117/12.175090, 10.1117/12.154543, 10.1109/42.363095, 10.1109/51.464770, 10.1109/78.157290, 10.1007/978-3-642-97177-8_28, 10.1109/TIP.2003.813140 | loaded (two after an HTTP 429 and a retry; TIP on first try) |
| Crossref | 10.1117/12.148666 | HTTP 429 |
| darktable on GitHub | commit lists and files: `equalizer.c`, `atrous.c`, `develop.h`, 0.8 commit; `eaw.cl` (empty list); `atrous.cl` (404) | see Prior art |
| Web pages | ESO MIDAS node317; Wikipedia RegiStax; plug-in registry archive; darktable post; TNO repository; ar5iv astro-ph/9707305; STScI starckj; Debian sources | loaded |
| Web pages | link.springer.com chapter (503); pure.hud.ac.uk (403); aanda.org (403); uspto.report (403); ADS abstract (redirect, not followed) | refused |
| Web/GP | wavelet noise reduction luminance chrominance subband threshold separately | rows N3, N12, N35, N42 |
| Web/GP | noise reduction threshold from sensor noise model ISO multi-resolution decomposition coring | row N35 |
| Web/GP | variance stabilizing transform Anscombe square root before multiscale denoising raw | row N19 |
| Web/GP | multi-scale sharpening and noise reduction same pyramid user slider luminance color Adobe OR Apple | rows N15, N40; Kodak |
| Web | undecimated wavelet "a trous" noise reduction threshold per scale digital photograph granted US | rows N17, N39 |
| Web/GP | raw converter wavelet luminance and color noise slider DxO noise model ISO | row N44 |
| Web/GP | signal dependent noise shot read ISO threshold wavelet low-pass local intensity | rows N32, N62 |
| Web/GP | multiresolution noise reduction luminance color difference Laplacian pyramid coring Fujifilm Nikon Canon 2010 | Nikon family |
| Web | Imagenomic Noiseware patent noise reduction noise profile | row N45; no Imagenomic patent seen |
| Web | Adobe noise reduction wavelet raw luminance detail color noise slider noise model (Web/GP) | none added |
| Web/GP | Qualcomm OR Intel OR Nvidia wavelet denoising luma chroma thresholds | row N24 |
| Web/GP | Samsung noise level by ISO wavelet threshold luminance chrominance KR US | row N48 |
| Web/GP | FotoNation OR ArcSoft OR Huawei multi-scale denoising shrinkage luminance chrominance | none added |
| Web/GP | noise reduction and edge enhancement by modifying wavelet coefficients shrink below amplify above | row N16; Ricoh |
| Web/GP | DO Labs DxO noise model capture device noise reduction raw | none granted US seen |
| Web/GP | Fujifilm multiple frequency bands coring luminance color difference ISO | rows N28, N50 |
| Web/GP | Canon wavelet noise reduction threshold ISO subband 2010 2015 | none |
| Web/GP | Olympus noise estimation shot noise table ISO frequency decomposition coring Tsuruoka | Olympus JP2005303802A (not listed: term) |
| Web/GP | Sony wavelet coring Y C per level threshold from noise model | rows N13, N14 |
| Web/GP | US7916187 Olympus Tsuruoka noise estimation | row N51 |
| Web/GP | Microsoft wavelet denoising noise level function signal-dependent threshold per subband | none added |
| Web/GP | Google raw noise reduction shot read variance multi-scale wavelet Wiener shrinkage | row N61 |
| Web | "Adobe" noise reduction raw "noise model" wavelet "Eric Chan" OR "Sylvain Paris" | rows N9, N10 |
| Web/GP | interband denoising and sharpening Samsung US12254601 | row N22 |
| Web/GP | Sharp US8532429 noise-control parameter wavelet multiscale | row N54 |
| Web/GP | user adjustable luminance noise and color noise independently multiresolution editing software | Nikon family |
| Web/GP | CIELAB wavelet soft threshold separately printer scanner 2008 2012 | row N31 |
| Web/GP | 小波 降噪 亮度 色度 分别 阈值 噪声模型 ISO (CN) | no granted CN candidate established |
| Web/GP | Apple chroma noise reduction pyramid multi-scale YCbCr 2012 2013 | rows N13, N14, N40 |
| Web/GP | Kodak OR Intellectual Ventures noise table per pyramid level sharpening 2007 2009 | only expired-era filings |
| Web/GP | EP granted noise reduction and sharpening multiresolution luminance chrominance 2010 2016 | row N33 |
| Web, ext | soft thresholding per level luminance chrominance granted 2008 2010 | rows N46, N53 |
| Web, ext | raw converter wavelet thresholds per-camera per-ISO profile variance stabilizing | none added |
| Web/GP | Eastman Kodak noise reduction and sharpening multiresolution noise table 2007 | none added |
| Web | Picture Code thresholding signal level and color dependent wavelet | row N46 |
| Web/GP, ext | Canon frequency decomposition luminance color difference per level threshold | none added |
| Web/GP | Intel OR Nvidia OR Mediatek multi-scale wavelet coring noise curve | none added |
| Web | DxO "taking into account its noise" | US7343040 |
| Web/GP, ext | multiresolution in variance stabilized domain square root 2008 2012 | US5461655 |
| Web/GP, ext | joint denoising and sharpening multi-scale per-level gain and threshold 2018 2022 | row N55 |
| Web/GP, ext | non-neural Laplacian pyramid shrinkage noise profile 2019 2023 | none added |
| Web | Apple 9142012 claim "coring threshold" "sparse filter" | claim text not obtained |
| Web/GP | Nikon Ishiga EP B1 multiple resolution luminance chrominance | row N7 lead; no EP grant confirmed |
| Web/GP | EP wavelet denoising camera noise model per scale ST OR Sony OR Samsung OR Thomson | row N34 |
| Web/GP | 特許 ウェーブレット変換 ノイズ低減 輝度 色差 閾値 ISO感度 JP B2 | JP4822773B2 seen (see Open uncertainties) |
| Web/GP, ext | Fujifilm OR Sony multiresolution per band luminance color difference 2008 2014 | rows N30 lead; no new granted |
| Web | prior art: Donoho-Johnstone and Donoho; Murtagh-Starck-Bijaoui; Foi and Anscombe; Anscombe DOI; Chang-Yu-Vetterli; Coifman-Donoho; Simoncelli-Adelson and Mallat-Zhong; Laine; Holschneider and Shensa; Watson-Ahumada; darktable history; GIMP plugin; US5461655 and US5526446 dates; US8120679 status (14 searches) | see Prior art |
| GP page | status read: rows N1 to N27 and N35 to N62; also US7257271, US7343040, US8169509, US7437013, US8743208, US7599570, US7564585, US20060038899A1, US20070071353A1, US20080199100A1, US20130114895A1, US20150317772A1, US7436539 | read |
| GP page | claims (second window): US8059910, US8120679, US8244034, US8238683, US8249341, US8265412, US8339484, US8369640, US7983503, US7983511, US8374457, US9111339, US9171355, US10223772, US12254601, US12254603, US8532429, US8059905, US9479744, US11164295, US11967046 | read |
| GP page | claims of US9142012 and US9710896 (2 windows each) | page text has no claim section as returned |
| GP page | US5461655, US6807300, US5526446, US11423514, US11888506, US20140280417A1, US8310567 | refused (robot-check redirect, not followed) |
| GP page | US8120679 (first try) | refused; a later single try succeeded |
| USPTO | patent PDFs 9142012 and 9710896 | fetch aborted |
| dcraw | RCS/dcraw.c,v (parts at offsets 0, 500000, 600000) and dcraw.c (parts) | dates and logs above |
| GitHub | darktable denoiseprofile.c history and release-1.2 source; gimp-wavelet-denoise | read |
| Web search (Google Patents only) | image sharpening coring and limiting high-frequency detail, overshoot, halo, threshold, noise unchanged | leads |
| Web search | Ottosson Oklab | D1a source |
| Web search | Dammertz, Hanika edge-avoiding à trous | D8 sources |
| Web search | Donoho Johnstone 1994 median absolute deviation | D4b sources |
| Web search | Chang Yu Vetterli BayesShrink | D5b source |
| Web search (Google Patents only) | sharpening cube root luminance, RGB ratio | US5038388A, others |
| Web search (Google Patents only) | Oklab sharpening patent | no patent naming Oklab found |
| Web search, extended | video peaking coring clipping limiter, 2010-2015 | C7 |
| Web search, extended | wavelet sharpening, noise threshold unchanged, maximum boost | Ricoh family |
| Web search, extended | soft limiter overshoot coring, Adobe, Apple, Qualcomm, Intel | leads |
| Web search, extended | sharpening noise estimate, median absolute finest wavelet coefficients | C4 and leads |
| Web search | à trous edge-avoiding filtering patent, NVIDIA SVGF | C5, C6 |
| Web search, extended | RGB ratio luminance sharpening cube root | C10, C11 |
| Web search | 9747514; 8760580; Ambarella 10846829 (three queries) | C2 to C4 |
| Web search | Apple image signal processor coring threshold | C8, C9 |
| Web search | sigmoid soft clipping band-pass boost limit halo | no new row |
| Web search | edge-avoiding à trous patent claims | no new row |
| Web search | BayesShrink camera patent | no new row |
| Web search (Google Patents only) | television aperture correction coring limiter peaking | US4350995A |
| Google Patents | US11727540B2 (already listed by an earlier pass) | loaded, active |
| Google Patents | US9697588B2, US8310567B2, US7809208B2 (twice each) | refused |
| Google Patents | US10089724B2, US11551336B2, EP1933272A1, US9769399B2, US7599570B2, US9747514B2, US10846829B1 | refused |
| USPTO image server | grants 4350995, 5038388, 7599570, 7809208, 8310567, 9747514, 10846829 | read |

Later the same day:

- **Google Patents**, status: rows S36 to S39, N28 to N34 and C1 to C11, all answered. Claims through
  the page tool: S22, S36, S38, S39, N30, N31, N33, C5, C6.
- **Grant PDFs linked from Google Patents**: claims of S2, S14, S18, N10, N13, N14, N22, N26.
- **USPTO** (`image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/<number>`): claims of S1, S3 to
  S6, S8 to S13, S15 to S17, S19, S20, N1 to N6, N8, N9, N11, N12, N16 to N21, N23 to N25, N27, N29, C1
  and C3. Many downloads were cut off, and were repeated.
- **EPO publication server**: S7, in fragments.

Refused or failed: Google Patents at times redirected to a robot check, which was never followed; one
page (N1) was requested once more straight after a refusal, and refused again. Justia,
FreePatentsOnline, RPX and uspto.report answered 403; 9235.net showed a login page.

## Open uncertainties

**For a human to decide** (skill step 5; nothing here is decided):

1. **N1 (Nikon), in force to 2029-04.** Claim 25 reads on noise reduction that uses more levels for color
   than for luminance (D5c). Drop D5c, wait, or take advice? Without D5c, is claim 22's "synthesis
   processing ... different" met by different thresholds alone?
2. **The leading path for sharpening** is Unclear on S2, S10, S12, S13 and N7. The deciding terms are in
   the Summary table.
3. **Noise reduction and D3d in one pass**: N8, claim 12.
4. **Whether D6 is wanted**: it alone brings in S1, S17, N6, N9 and N14.
5. **Whether D2b or D8 is wanted**: they alone bring in S4, S6 and S39.

**Status.** No row is blank, so no human lookup is required. Google's status is an estimate. These
would be worth confirming in USPTO Patent Center or the European register before relying on them:
S39, S7 and N33 (one status covers every European country); C2, S22, S28, N35, N37 and N38 (lapsed
patents close to the design, which could be revived on petition; S24 lapsed only on 2025-07-16).

**Search limits.**

- The candidate search is **unfinished for every element**: new numbers were still appearing when it
  stopped, and most citation and "Similar documents" lists were not followed.
- Not searched: Espacenet, USPTO full text, J-PlatPat, CNIPA, and any classification (CPC) search.
  Japanese, Chinese and European counterparts were not listed family by family, the Nikon and Apple
  families included.
- Least searched: D3d (coring and limiting are widely patented in video), D8, D5b, D7a (no query of its
  own) and D2c.
- Pending applications were not looked for systematically.
- Seen as numbers only, and not screened: JP6121013B2, US10292672B2, EP2740101A1, US9087382B2,
  US8982950B1, US10210599B2, US8103120B2, CN112365431A, US20090285480A1, US20140219578A1,
  US20160253787A1, US20140280417A1, US8165420, US10181181, US9123103, US8639027, JP4822773B2,
  JP6525700B2, CN110246089A, US6647252B2, US7176983B2, US7333671B2, US8629913, US8693798,
  US11587209B2, EP1480449B1, EP1982305B1, US20110090370, US20110286666A1, US20140184916A1,
  US20180367775A1.

**Sources.**

- S7, S36, S38, S39, N7, N30, N31, N33, C5 and C6 rest on what the page tool reported, not on the whole
  claim text. N7 matters most of these, as it is open on the leading path.
- Lapsed patents' claims were not read, apart from S22, C2 and a few summaries.
- The 1989 and 1992 à trous papers were not read; the oldest source read for the B3-spline mask is from
  1999. The RegiStax date rests on Wikipedia.

**Changes to the design that need a new reading**, beyond D5c: differences taken from the input rather
than between successive blurs (S2); computing the limit in D3d from s, or a Gaussian-shaped shrinkage
curve (N4, N7); a limit that follows the available range (N27) or neighboring pixels (C1); adding
luminance detail to color (S36); restoring detail that D5 removed (N3, N8, N10); a per-neighbor cut-off
or a guide image in D8 (N12, N13, N23); noise estimated from flat blocks (N18); combining levels (N17);
denoising before downsampling (N21); working before demosaicing (N16, N20).
