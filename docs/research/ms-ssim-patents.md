# Patent status of SSIM and MS-SSIM for comparing rendered output

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

> **State of this note.** Statuses were read from Google Patents for 67 of 72 candidate rows; the other 5
> have a reason in place of a status. 32 rows are in force (30 granted patents). Their independent claims were
> compared with the design: **none of the 30 reads on it as written**, 23 judged from exact claims (OCR) and 7 from a
> paraphrase. This compares text and is not a legal opinion. The candidate search stopped on its page budget, not
> because it ran out of new results, so this clears nothing it did not find.

> **Outcome.** A person approved building it with the remaining uncertainty, and adopted the list in
> [What to keep out of the design](#what-to-keep-out-of-the-design) as rules ([ADR-0103](../adrs/0103-cahun-builds-its-own-ms-ssim-for-tests-only.md)).

## Planned design

Used only in a photo editor's automated regression tests and developer tooling, never in the product the
user runs ([Baselines](../architecture/baselines.md#comparison-with-baselines)).

- **M1. SSIM.** Between a stored reference image and a new image: local means, variances and covariance in a
  sliding window (11 x 11 Gaussian, sigma 1.5, as in the published method), combined into luminance,
  contrast and structure terms with constants C1 = (0.01 L)^2 and C2 = (0.03 L)^2.
- **M2. MS-SSIM.** Repeated low-pass filtering and downsampling by 2, five scales, contrast and structure at
  each scale, luminance at the coarsest, combined as a product of fractional powers (published weights
  0.0448, 0.2856, 0.3001, 0.2363, 0.1333).
- **M3. Color.** M2 computed separately on the three Oklab channels (lightness, a, b). a and b get +0.5
  first. Dynamic range L is 1.0 for lightness and 0.5 for a and b. No clamping of the input. Negative
  structure scores are set to 0. 64-bit floats.
- **M4. Difference.** The weighted mean of (1 - MS-SSIM) per channel, weights 4:1:1.
- **M5. Use.** The difference is compared with a per-reference-image threshold that starts at 0. Anything
  above it is flagged, and a person accepts or rejects the change and may raise that image's threshold.
  PSNR is reported for information only.

## Summary

**No patent in force read here reads on the design, and none is unclear.** Every independent claim of
all 30 has at least one element the design lacks. Seven of these verdicts rest on a paraphrase (rows 9, 10, 11, 13, 14, 33 and
45). The candidate search is unfinished, so this says nothing about patents it did not find.

| Element | What the search shows | In force, rows | Verdict on those rows | Search stopped on |
|---|---|---|---|---|
| M1, SSIM | No patent by the method's authors on the index itself found. Patents of ÉTS, SSIMWAVE (now IMAX) and others build on SSIM | 1, 7 to 14, 19, 20, 21/37, 32/36, 45, 50 | Does not read | Page budget |
| M2, MS-SSIM | No patent on the published method itself found. ÉTS, SSIMWAVE and Alibaba patents concern wavelet-level, scale-aware or MS-SSIM quality | 1, 12 to 14, 21/37, 45, 50 | Does not read. Closest: rows 1 and 45 | Page budget |
| M3, per-channel color | Color quality patents by Dolby (a color difference metric) and Netflix (features from color and brightness) | 7, 17, 48, 49 | Does not read. Closest: row 49 | Page budget |
| M4, weighted mean 4:1:1 | No patent found whose title or claims as read name these weights. Row 62 (lapsed) weights per-channel similarities | 49, by its combined score | Does not read | The weights search added nothing new; one lead (row 62) came from the M3 pass |
| M5, test use and thresholds | Many patents on rendering and screenshot tests | 27 to 29, 31, 32/36, 33, 51 to 54, 68, 69, 71 | Does not read. Closest: row 69 | Page budget, with leads left |
| M1 to M5 together | No claim found that combines them | all of the above | Does not read | As above |

**Narrowest misses**, where few words make the difference:

| Row | The design has | The design lacks |
|---|---|---|
| 49 (Netflix) | a value per color and brightness channel, combined into one score; no trained model is needed | a reconstructed **video**, and a source it is derived from |
| 1 (ÉTS) | a low-pass, downsampled image per scale, and an SSIM score | **detail subbands**, an aggregate of them and an edge measure |
| 45 (ÉTS, Japan; paraphrase) | the same over several levels | **edge maps** from the subbands |
| 69 (FMR) | a stored baseline and a comparison in tests | **interface screenshots** in test reports with matched steps; a stored difference image |
| 12 (IMAX) | local values over position and scale, combined into one number | a **viewing resolution factor**; a video |

### What to keep out of the design

These verdicts hold only while the design stays as written. Each of these would need a new look first:

- **M2:** wavelet, band-pass or other detail layers, or edge maps, in the comparison (rows 1, 45); a second pass on shifted
  images or another alignment of the downsampling grid (row 50); scale weights from screen size, resolution, viewing
  distance or a contrast sensitivity function (rows 12 to 14).
- **M3 and M4:** ITP or ICtCp, and filtered difference images (row 17); scoring video (rows 12, 20, 48, 49); scoring a
  compressed image against its own source (row 49); weights or thresholds learned from people's judgments (row 48); weights by
  saliency (row 20).
- **Use of the score:** choosing encoder settings, or changing an image to improve its score (rows 7 to 11, 19, 37).
- **M5:** screenshots of the interface, of an app or of a web page (rows 28, 29, 31, 33, 36, 51, 54, 68, 69, 71); saved or
  shown difference images and highlighted regions (rows 36, 51, 52, 69, 71); masked or cropped regions (rows 28, 54, 71); a
  search for the best alignment or the most similar reference (rows 29, 51, 52); references that are added automatically, and
  tests of a graphics processor (row 27); greyscale, HSV or feature descriptors (row 36).

The ÉTS decomposition family (rows 2 and 3 and their foreign members) has lapsed in the US, China and Korea,
but its Japanese patent (row 45) shows as active. The first ÉTS patent (row 1) is also in force.

**Authors' statements.** No patent, royalty or royalty-free statement by the authors or their institutions
was found on the pages read. The [LIVE SSIM page](http://live.ece.utexas.edu/research/quality/ssim/) and
the [NYU SSIM page](https://www.cns.nyu.edu/~lcv/ssim/) say of the MATLAB code: "You can download it for
free, change it as you like and use it anywhere", and ask for citation. The header of
[`ssim_index.m`](https://raw.githubusercontent.com/utlive/ssim/main/ssim_index.m) (copyright 2003 Zhou
Wang) permits "educational and research purposes only" and bars commercial products without permission.
These are terms on code, not patent statements. The two disagree, so copying that code needs care.

[Zhou Wang's publication list](https://ece.uwaterloo.ca/~z70wang/publications.htm) has 26 patents and one
PCT application. None is titled as a patent on the SSIM or MS-SSIM index itself. The oldest,
US 7,170,933 (granted 2007), is a no-reference method. The rest concern video coding, streaming and video
quality products.

## Prior art

Dates only. Whether any of this affects a patent's validity is a legal question. The PDFs of the papers
could not be rendered, so **no paper below was read in full**.

- **M1.** Z. Wang and A. C. Bovik, "A universal image quality index", IEEE Signal Processing Letters 9(3),
  March 2002 ([author page](https://ece.uwaterloo.ca/~z70wang/publications/uqi.html)): distortion as loss of
  correlation, luminance distortion and contrast distortion.
- **M1.** Z. Wang, A. C. Bovik, H. R. Sheikh, E. P. Simoncelli, "Image quality assessment: from error
  visibility to structural similarity", IEEE Trans. Image Processing 13(4), April 2004
  ([doi](https://doi.org/10.1109/TIP.2003.819861)). The
  [authors' page](http://live.ece.utexas.edu/research/quality/ssim/) shows it as accepted May 2003.
  [`ssim_index.m`](https://raw.githubusercontent.com/utlive/ssim/main/ssim_index.m) has the 11 x 11
  Gaussian of sigma 1.5, K1 = 0.01, K2 = 0.03, C1 = (K1 L)^2 and C2 = (K2 L)^2.
- **M2.** Z. Wang, E. P. Simoncelli, A. C. Bovik, "Multi-scale structural similarity for image quality
  assessment", 37th Asilomar Conference, November 2003
  ([author page](https://ece.uwaterloo.ca/~z70wang/publications/msssim.html),
  [PDF](https://www.cns.nyu.edu/pub/eero/wang03b.pdf)). The five weights were confirmed only from
  [TensorFlow's source](https://raw.githubusercontent.com/tensorflow/tensorflow/master/tensorflow/python/ops/image_ops_impl.py),
  which attributes them to Wang and others.
- **M2 (low-pass and downsample by 2).** P. Burt, E. Adelson, "The Laplacian pyramid as a compact image
  code", IEEE Trans. Communications 31(4), April 1983 ([doi](https://doi.org/10.1109/TCOM.1983.1095851)).
- **M3 and M4 (per channel, then weighted).** Z. Wang, L. Lu, A. C. Bovik, "Video quality assessment using
  structural distortion measurement", ICIP, September 2002
  ([author page](https://ece.uwaterloo.ca/~z70wang/publications/icip02b.html)). A search summary of the paper
  says Y, Cr and Cb are scored independently and averaged with weights 0.7, 0.15 and 0.15. The page's
  abstract does not say so, and the paper was not read.
- **M3 and M4 (decorrelated color space).** A. Toet, M. P. Lucassen, "A universal color image quality
  metric", SPIE, August 2003 ([doi](https://doi.org/10.1117/12.484836)), and "A new universal colour image
  fidelity metric", Displays 24, December 2003 ([doi](https://doi.org/10.1016/j.displa.2004.01.006)). A
  search summary says the index is computed on the l, alpha and beta channels and combined with weights.
  Not read.
- **M3 (Oklab).** B. Ottosson, [A perceptual color space for image processing](https://bottosson.github.io/posts/oklab/),
  23 December 2020. Its code is offered as public domain or MIT. No patent statement.
- **M3 (negative structure scores set to 0).** A report of 2019-09-09 that MS-SSIM gives NaN on
  anti-correlated images ([pytorch-msssim issue 7](https://api.github.com/repos/VainF/pytorch-msssim/issues/7)).
  TensorFlow's `ssim_multiscale` applies ReLU to these terms (date of that change not established).
- **M3 (+0.5 offset, L = 0.5 for a and b).** No earlier source found.
- **M4 (4:1:1).** [FFmpeg's `vf_ssim.c`](https://raw.githubusercontent.com/FFmpeg/FFmpeg/master/libavfilter/vf_ssim.c),
  added 2015-06-21 ([history](https://api.github.com/repos/FFmpeg/FFmpeg/commits?path=libavfilter/vf_ssim.c&until=2016-01-01T00:00:00Z&per_page=100)),
  weights each plane's SSIM by its pixel count. By this note's arithmetic that is 4:1:1 for 4:2:0 video.
  It is single scale, on Y'CbCr.
- **M5 (rendering tests against a reference).** H. Yee, "A perceptual metric for production testing",
  Journal of Graphics Tools, 2004 ([project page](https://pdiff.sourceforge.net/metric.html)): nightly renders
  compared with a stored canonical image by a perceptual difference test (not SSIM), to cut false failures.
- **M5 (threshold raised by a person, per test).** No dated early source established.
- **PSNR** is a long-standing textbook measure; no source was sought.

## Candidates

Status, assignee, dates and term end are from each number's Google Patents page (the link in the row).
"Adjusted" and "anticipated" say which expiration the page showed. The dates are Google's estimates; for a
lapsed row they are what the term would have been.

| Status | Rows | Count |
|---|---|---|
| In force | 1, 7 to 14, 17, 19 to 21, 27 to 29, 31 to 33, 36, 37, 45, 48 to 54, 68, 69, 71 | 32 |
| Lapsed (fees) | 2 to 6, 15, 16, 18, 22, 23, 26, 30, 34, 38 to 40, 44, 46, 55 to 62, 66, 67, 70, 72 | 30 |
| Abandoned | 41 to 43, 63, 65 | 5 |
| Blank (reason in Checked) | 24, 25, 35, 47, 64 | 5 |
| Expired (term), deferred | none | 0 |

Rows 21 and 32 are application publications whose grants are rows 37 and 36, so the 32 rows in force are
30 granted patents.

| # | Patent | Assignee | Priority / filing | Term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 1 | US8326046B2, structural similarity in the wavelet domain | ÉTS | 2009-02-11 / 2009-07-09 | 2031-10-04 (adjusted) | M1, M2 | [link](https://patents.google.com/patent/US8326046B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 2 | US8515182B2, quality measure by multi-level decomposition (continuation-in-part of row 1) | ÉTS | 2009-02-11 / 2010-10-17 | 2030-12-25 (adjusted) | M1, M2 | [link](https://patents.google.com/patent/US8515182B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 3 | US8515181B2, variable number of decompositions | ÉTS | 2009-02-11 / 2010-10-17 | 2032-03-31 (adjusted) | M1, M2 | [link](https://patents.google.com/patent/US8515181B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 4 | US8532396B2, structural similarity between images | ÉTS | 2009-02-11 / 2012-12-03 | 2029-07-09 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/US8532396B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 5 | US8660363B2, variable number of decompositions | ÉTS | 2009-02-11 / 2013-07-09 | 2029-07-09 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/US8660363B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 6 | US8660364B2, quality measure by multi-level decomposition | ÉTS | 2009-02-11 / 2013-07-09 | 2029-07-09 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/US8660364B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 7 | US9615085B2, SSIM rate-distortion optimization for video coding | IMAX (current); filed by Zhou Wang, then SSIMWAVE | 2011-06-14 / 2012-06-14 | 2032-11-24 (adjusted) | M1, M3 (weighted color SSIM in the text) | [link](https://patents.google.com/patent/US9615085B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 8 | US10021383B2, SSIM-based perceptual video coding | IMAX (current); originally SSIMWAVE | 2011-06-01 / 2012-05-29 | 2033-05-07 (adjusted) | M1 | [link](https://patents.google.com/patent/US10021383B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 9 | CA2837755C, SSIM-based video coding | IMAX (current); originally SSIMWAVE | 2011-06-01 / 2012-05-29 | 2032-05-29 (anticipated) | M1 | [link](https://patents.google.com/patent/CA2837755C/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 10 | CN103918262B, SSIM rate-distortion optimization | IMAX (current, as listed) | 2011-06-14 / 2012-06-14 | 2032-06-14 (anticipated) | M1 | [link](https://patents.google.com/patent/CN103918262B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 11 | CN103918271B, SSIM-based video coding | IMAX (current, as listed) | 2011-06-01 / 2012-05-29 | 2032-05-29 (anticipated) | M1 | [link](https://patents.google.com/patent/CN103918271B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 12 | US10165281B2, objective perceptual video quality assessment | IMAX (current); originally SSIMWAVE | 2013-09-06 / 2014-09-05 | 2035-04-12 (adjusted) | M1, M2 | [link](https://patents.google.com/patent/US10165281B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 13 | CN105981384B, same title and priority as row 12 | IMAX (current); originally SSIMWAVE | 2013-09-06 / 2014-09-05 | 2034-09-05 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/CN105981384B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 14 | CA2958720C, same title and priority as row 12 | IMAX (current); originally SSIMWAVE | 2013-09-06 / 2014-09-05 | 2034-09-05 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/CA2958720C/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 15 | US8760578B2, quality assessment of HDR and wide gamut images (description uses SSIM per channel) | Dolby | 2010-04-19 / 2011-04-19 | 2031-04-19 (anticipated) | M1, M3 | [link](https://patents.google.com/patent/US8760578B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 16 | US8743291B2, same area, scaled brightness and color differences | Dolby | 2011-04-12 / 2012-04-12 | 2032-04-12 (anticipated) | M3 | [link](https://patents.google.com/patent/US8743291B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 17 | US11776099B2, image quality metric for HDR | Dolby | 2021-06-10 / 2021-06-10 | 2042-04-05 (adjusted) | M3 | [link](https://patents.google.com/patent/US11776099B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 18 | US8340415B2, multi-resolution pyramids built with a structural similarity step | Microsoft Technology Licensing | 2010-04-05 / 2010-04-05 | 2031-03-25 (adjusted) | M1, M2 | [link](https://patents.google.com/patent/US8340415B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 19 | US10325346B2, downscaling by optimizing a perceptual similarity | ETH Zurich | 2015-07-24 / 2016-07-25 | 2036-07-25 (anticipated) | M1 | [link](https://patents.google.com/patent/US10325346B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 20 | US10699396B2, saliency-weighted video quality (SSIM as the base metric) | Disney (current also Walt Disney Co Switzerland) | 2015-11-30 / 2018-02-01 | 2036-11-08 (adjusted) | M1 | [link](https://patents.google.com/patent/US10699396B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 21 | US20210329256A1, optimizing SSIM and MS-SSIM in video coding (application; granted as row 37) | Alibaba | 2020-04-18 / 2021-04-16 | 2041-04-16 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/US20210329256A1/en) | **In force** | agent (Google Patents), 2026-12-31; "Active", see row 37 |
| 22 | CN101853504B, quality evaluation by visual characteristics and SSIM | Xiamen University | 2010-05-07 / 2010-05-07 | 2030-05-07 (anticipated); terminated 2021-05-07 | M1 | [link](https://patents.google.com/patent/CN101853504B/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 23 | CN102421007A, weighted multi-scale structural similarity (application; granted as row 38) | Zhejiang University | 2011-11-28 / 2011-11-28 | 2031-11-28 (anticipated); terminated 2015-11-28 | M2 | [link](https://patents.google.com/patent/CN102421007A/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 24 | CN104346810A, assessment by quality class, using MS-SSIM (application; no grant listed) | Shanghai Jiao Tong University | 2014-09-23 / 2014-09-23 | none shown | M2 | [link](https://patents.google.com/patent/CN104346810A/en) | | Ceased (application rejected 2018-04-06), agent (Google Patents), 2026-12-31 |
| 25 | CN102982535A, stereo quality from PSNR and per-channel weighted SSIM (application; no grant listed) | Tianjin University | 2012-11-02 / 2012-11-02 | none shown | M1, M3, M4 | [link](https://patents.google.com/patent/CN102982535A/en) | | Withdrawn (deemed, 2015-10-28), agent (Google Patents), 2026-12-31 |
| 26 | US8379027B2, rendering engine test system (reference image, differences recorded) | Red Hat | 2007-06-20 / 2007-06-20 | 2029-07-26 (adjusted); lapse entry 2025-03-24 | M5 | [link](https://patents.google.com/patent/US8379027B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 27 | US8063908B1, validating a graphics processor against reference images | Nvidia | 2007-11-08 / 2007-11-08 | 2030-09-21 (adjusted) | M5 | [link](https://patents.google.com/patent/US8063908B1/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 28 | US9009669B2, visual user interface validator (expected against test image) | Salesforce | 2010-05-07 / 2010-12-15 | 2032-10-01 (adjusted) | M5 | [link](https://patents.google.com/patent/US9009669B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 29 | US8971642B2, testing the rendering of visual content | Google | 2012-04-26 / 2012-04-26 | 2032-12-14 (adjusted) | M5 | [link](https://patents.google.com/patent/US8971642B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 30 | US8682083B2, webpage regression testing by screenshot comparison | Liberty Peak Ventures (current, as listed); originally American Express | 2011-06-30 / 2011-06-30 | 2031-08-26 (adjusted) | M5 | [link](https://patents.google.com/patent/US8682083B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 31 | US9448908B2, "model based session management": received screenshots compared with a model's | Applitools | 2012-09-10 / 2012-09-10 | 2032-12-27 (adjusted) | M5 | [link](https://patents.google.com/patent/US9448908B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 32 | US20230377309A1, cross-browser UI testing with SSIM and a range (application; granted as row 36) | FMR | 2022-05-17 / 2022-05-17 | 2043-01-20 (as the grant) | M1, M5 | [link](https://patents.google.com/patent/US20230377309A1/en) | **In force** | agent (Google Patents), 2026-12-31; "Active", see row 36 |
| 33 | CN109885480B, interface tests against baseline screenshots | Zhuhai Xishanju and Zhuhai Kingsoft Digital Network (current) | 2019-01-14 / 2019-01-14 | 2039-01-14 (anticipated) | M5 | [link](https://patents.google.com/patent/CN109885480B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 34 | US20080091365A1, image verification with tiered tolerance (application; granted as row 39) | Microsoft Technology Licensing | 2006-10-11 / 2006-10-11 | 2031-11-03 (adjusted); lapse entry 2026-03-30 | M5 | [link](https://patents.google.com/patent/US20080091365A1/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 35 | WO2017165071A1, visual regression analysis (PCT application, not a patent) | Microsoft | 2016-03-22 / 2017-02-24 | national grants only, about 2037 | M5 | [link](https://patents.google.com/patent/WO2017165071A1/en) | | Ceased (PCT application; no national grant listed on the visible part of the page), agent (Google Patents), 2026-12-31 |
| 36 | US12165384B2, cross-browser UI testing with SSIM and a range (grant of row 32) | FMR | 2022-05-17 / 2022-05-17 | 2043-01-20 (adjusted) | M1, M5 | [link](https://patents.google.com/patent/US12165384B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 37 | US11546607B2, optimizing SSIM and MS-SSIM in video coding (grant of row 21) | Alibaba | 2020-04-18 / 2021-04-16 | 2041-04-16 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/US11546607B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 38 | CN102421007B, weighted multi-scale structural similarity (grant of row 23) | Zhejiang University | 2011-11-28 / 2011-11-28 | 2031-11-28 (anticipated); terminated 2015-11-28 | M2 | [link](https://patents.google.com/patent/CN102421007B/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 39 | US8659654B2, image verification with tiered tolerance (grant of row 34) | Microsoft Technology Licensing | 2006-10-11 / 2006-10-11 | 2031-11-03 (adjusted); lapse entry 2026-03-30 | M5 | [link](https://patents.google.com/patent/US8659654B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 40 | US9773165B2, webpage regression testing (continuation of row 30) | Liberty Peak Ventures (current, as listed) | 2011-06-30 / 2014-01-31 | 2032-08-23 (adjusted) | M5 | [link](https://patents.google.com/patent/US9773165B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 41 | US20180075298A1, webpage regression testing (application; continuation of row 30) | Liberty Peak Ventures | 2011-06-30 / 2017-09-25 | none shown | M5 | [link](https://patents.google.com/patent/US20180075298A1/en) | **Abandoned** | agent (Google Patents), 2026-12-31 |
| 42 | US20140189576A1, visual matching of application screenshots (application; related to row 31) | Applitools | 2012-09-10 / 2014-01-29 | none shown | M5 | [link](https://patents.google.com/patent/US20140189576A1/en) | **Abandoned** | agent (Google Patents), 2026-12-31 |
| 43 | US20140218385A1, visual segmentation of application screenshots (application; related to row 31) | Applitools | 2012-09-10 / 2014-01-29 | none shown | M5 | [link](https://patents.google.com/patent/US20140218385A1/en) | **Abandoned** | agent (Google Patents), 2026-12-31 |
| 44 | CN102754126B, quality measure by multi-level decomposition (family of rows 2, 3) | ÉTS | 2010-02-12 / 2010-10-27 | 2030-10-27 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/CN102754126B/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 45 | JP5510688B2, quality measure by multi-level decomposition (family of rows 2, 3) | ÉTS | 2010-02-12 / 2010-10-27 | 2030-10-27 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/JP5510688B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 46 | KR101664913B1, quality measure by multi-level decomposition (family of rows 2, 3) | ÉTS | 2010-02-12 / 2010-10-27 | 2030-10-27 (anticipated) | M1, M2 | [link](https://patents.google.com/patent/KR101664913B1/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 47 | EP2534639A4, European application of the ÉTS decomposition measure (family of rows 2, 3; no grant listed) | ÉTS | 2010-02-12 as listed / 2010-10-27 | none shown | M1, M2 | [link](https://patents.google.com/patent/EP2534639A4/en) | | Withdrawn (deemed, 2019), agent (Google Patents), 2026-12-31 |
| 48 | US11557025B2, perceptual quality model using color and brightness features | Netflix | 2020-08-17 / 2020-08-17 | 2041-02-27 (adjusted) | M3 | [link](https://patents.google.com/patent/US11557025B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 49 | US11532077B2, perceptual video quality from brightness and color components | Netflix | 2020-08-17 / 2020-08-17 | 2040-09-04 (adjusted) | M3 | [link](https://patents.google.com/patent/US11532077B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 50 | US8983206B2, visual quality metrics made robust by spatial shifting | ÉTS | 2011-05-04 / 2012-05-03 | 2033-04-06 (adjusted) | M1, M2 | [link](https://patents.google.com/patent/US8983206B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 51 | US9251435B2, screenshot database for application verification (US20150086115A1) | Oracle | 2013-09-20 / 2014-06-02 | 2034-06-02 (anticipated) | M5 | [link](https://patents.google.com/patent/US9251435B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 52 | US9424481B2, screenshot database (continuation of row 51) | Oracle | 2013-09-20 / 2016-01-06 | 2034-06-02 (anticipated) | M5 | [link](https://patents.google.com/patent/US9424481B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 53 | US10902644B2, image testing by a model of the display and the eye | Samsung Display | 2017-08-07 / 2020-07-28 | 2038-08-01 (anticipated) | M5 | [link](https://patents.google.com/patent/US10902644B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 54 | US9298598B2, automated visual testing (screenshots against stored patterns, masked) | Red Hat | 2010-03-22 / 2010-03-22 | 2033-05-04 (adjusted) | M5 | [link](https://patents.google.com/patent/US9298598B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 55 | US10599399B2, screenshot against a reference UI design image | IBM | 2016-12-20 / 2018-06-07 | 2036-12-20 (anticipated) | M5 | [link](https://patents.google.com/patent/US10599399B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 56 | US10127689B2, screenshot against a reference UI design image (parent of row 55) | IBM | 2016-12-20 / 2016-12-20 | 2036-12-28 (adjusted) | M5 | [link](https://patents.google.com/patent/US10127689B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 57 | US8229230B2, image comparison for imaging software development | Konica Minolta | 2008-07-30 / 2008-07-30 | 2028-10-24 (adjusted); lapsed 2024-07-24 | M5 | [link](https://patents.google.com/patent/US8229230B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 58 | US9135151B2, verification by comparing user interface images | Altaba and others as listed (originally Yahoo) | 2013-09-18 / 2013-09-18 | 2033-09-18 | M5 | [link](https://patents.google.com/patent/US9135151B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 59 | US9852049B2, screenshot validation testing | IBM | 2014-05-27 / 2014-05-27 | 2036-03-21 (adjusted) | M5 | [link](https://patents.google.com/patent/US9852049B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 60 | US9703770B2, validating GUI appearance, tester assesses differences | IBM | 2014-03-19 / 2014-03-19 | 2034-12-11 (adjusted) | M5 | [link](https://patents.google.com/patent/US9703770B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 61 | US8433142B2, detecting differences between images | Nielsen | 2010-04-05 / 2010-04-05 | 2031-06-06 (adjusted) | M5 | [link](https://patents.google.com/patent/US8433142B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 62 | CN106558047B, color image quality by complementary color wavelet, SSIM per channel and level | Fudan University | 2016-11-10 / 2016-11-10 | 2036-11-10 (anticipated); terminated 2024-11-08 | M2, M3, M4 | [link](https://patents.google.com/patent/CN106558047B/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 63 | US20240054607A1, multi-scale video quality metric with shared decomposition (application; no grant) | Meta Platforms | 2021-09-20 / 2021-09-20 | none shown | M2 | [link](https://patents.google.com/patent/US20240054607A1/en) | **Abandoned** | agent (Google Patents), 2026-12-31 |
| 64 | JP2024067743A, image comparison by SSIM score and weighted per-pixel count (application) | Kyocera Document Solutions | 2022-11-07 / 2022-11-07 | about 2042 if granted | M1, M5 | [link](https://patents.google.com/patent/JP2024067743A/en) | | Pending, agent (Google Patents), 2026-12-31 |
| 65 | US20240153236A1, US counterpart of row 64 (application) | Kyocera Document Solutions | 2022-11-07 / 2023-11-03 | none shown | M1, M5 | [link](https://patents.google.com/patent/US20240153236A1/en) | **Abandoned** | agent (Google Patents), 2026-12-31 |
| 66 | CN104079925A, weighted block SSIM for ultra-high-definition video (application; granted as row 67) | Communication University of China | 2014-07-03 / 2014-07-03 | 2034-07-03 (anticipated); terminated 2017-07-03 | M1 | [link](https://patents.google.com/patent/CN104079925A/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 67 | CN104079925B, grant of row 66 | Communication University of China | 2014-07-03 / 2014-07-03 | 2034-07-03 (anticipated); terminated 2017-07-03 | M1 | [link](https://patents.google.com/patent/CN104079925B/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 68 | US9934129B1, grouping test screenshots by metadata | Google | 2017-03-17 / 2017-03-17 | 2037-03-17 (anticipated) | M5 | [link](https://patents.google.com/patent/US9934129B1/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 69 | US11734165B1, screenshot differences between baseline and recent test reports | FMR | 2022-02-04 / 2023-02-03 | 2043-02-03 (anticipated) | M5 | [link](https://patents.google.com/patent/US11734165B1/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 70 | US9122943B1, differences between label rendering engines (compares recognized text) | Amazon | 2013-06-27 / 2013-06-27 | 2033-08-10; lapsed 2023-10-09 | M5 | [link](https://patents.google.com/patent/US9122943B1/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| 71 | US10909024B2, screenshot tests against baselines, user validates a change into the new baseline | Think Research | 2018-04-19 / 2018-04-19 | 2038-04-19 (anticipated) | M5 | [link](https://patents.google.com/patent/US10909024B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| 72 | US10901726B2, visual regression on code changes, user accepts or rejects the commit | IBM | 2018-10-12 / 2018-10-12 | 2038-10-12 (anticipated); lapsed 2025-03-03 | M5 | [link](https://patents.google.com/patent/US10901726B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |

Expired by term (20 years from filing is past), listed for completeness and needing no check:

- [US 5,974,159](https://eureka.patsnap.com/patent-US5974159A), filed 1997-03-28: visibility of differences
  between two image sequences (a perceptual metric, not SSIM).
- [US 6,137,904](https://eureka.patsnap.com/patent-US6137904A), filed 1998-04-03: the same subject.

Any US patent filed before 2006-12-31 has passed 20 years from filing, before any term adjustment.

Seen and left out, judged from titles, abstracts or search summaries only unless the page is said to have
been read:

- Use SSIM only as one number inside another process: US10313679B2 and US10091507B2 (encoder settings),
  US8908984B2 (recompression), US11599983B2 (catalogue images), US12101458B2 (codec performance).
- Not SSIM: [US 7,170,933](https://eureka.patsnap.com/patent-US7170933B2) (Wang a co-inventor,
  no-reference quality from the bitstream), CN104318577A (phase spectrum and gradient similarity).
- Testing, with no image metric in the abstract: CN104536888A (game test scheduling; its description
  mentions SSIM).
- Titles only, from Wang's list: US11736699B2 and other SSIMWAVE streaming, banding, blocking and latency
  patents.
- Page read, then left out:
  [US10410330B2](https://patents.google.com/patent/US10410330B2/en) (ranks images against key images by
  gradient-based structure differences),
  [US9338463B2](https://patents.google.com/patent/US9338463B2/en) (a PSNR-like measure; SSIM only as
  background), [US10078626B1](https://patents.google.com/patent/US10078626B1/en) (layout rules on a page's
  element tree, no image comparison), [US11989120B2](https://patents.google.com/patent/US11989120B2/en)
  (reproducing a set-top box test issue remotely).
- Testing applications not followed: US20140189491A1, US20180267885A1, US20180349252A1.
- Other forms of rows above, not checked: WO2010091494A1, WO2011097697A1, US20110038548A1, CA2783879C (ÉTS);
  WO2012171113A1, WO2012162806A1, EP2716048A1, WO2015031982A1 (SSIMWAVE); US20170154415A1, US20180158184A1
  (Disney); CN102845071B (Dolby); WO2021211978A1 (Alibaba); US20110231823A1, US20110276946A1, US20150082280A1
  (publications of rows 54, 28 and 58).

## Claim analysis

**Result: all 30 granted patents in force do not read on the design as written.** 23 verdicts rest on exact
claims, 7 on a paraphrase.

**Basis.** For the 23 US grants, every independent claim was read in full from **OCR text** of the patent PDF
(the USPTO's, except row 36, whose PDF came from its Google Patents page). Quotes join words split at line ends and drop stray
line numbers; plain OCR slips are corrected. For rows 9, 10, 11, 13, 14, 33 and 45 only a **paraphrase** by a
page-summarizing tool was available, which may drop or alter a limitation; the US sibling's exact claims are named where
there is one. Descriptions were not read, so a special meaning given to a word there would not show here.

**How to read a verdict.** It compares text only and is not an opinion on infringement or validity. "Does not read" means each
independent claim has at least one element with no counterpart in M1 to M5. It does not say whether something different could
count as equivalent, which is a legal question. That the design runs only in tests and developer tools decided nothing.
"None" in a table means the design has no such element. Rows 21 and 32 are judged with their grants, rows 37 and
36. Entries are not in row order.

### SSIM and quality measures

**Row 1, US8326046B2** (OCR, exact). Independent claims 1, 17 and 25; claim 24 (medium) refers back to claim 1.
**Does not read.** Missing: detail subbands and an aggregate of them. The closest row on M2.

| Claim 1 | Design |
|---|---|
| "applying a one level multiresolution decomposition to the image X, producing an approximation subband containing main content of the image X and detail subbands containing fine edges of the image X" (and the same for Y) | In part. M2's low-pass filter and downsampling give something like the approximation subband. Nothing gives detail subbands: what the filter removes is never formed or kept |
| "determining an approximation similarity measure ... by processing the approximation subband of the image X and the approximation subband of the image Y" | Arguably M2, which compares the reduced images |
| "aggregating the detail subbands of the image X, producing an aggregate for the image X" (and for Y) | **None** |
| "determining an edge similarity measure ... by processing the aggregate for the image X and the aggregate for the image Y" | **None.** M2's contrast and structure terms are about detail, but come from variances and covariance of the images at each scale |
| "determining a Structural Similarity (SSIM) score ... by processing the approximation similarity measure and the edge similarity measure" | In part: M2 gives a score, without an edge similarity measure as defined |

- **The widest reading considered.** A local variance is the average energy of what is left after subtracting the local mean. One
  could call that remainder "detail", the variance an "aggregate", and the contrast term an "edge similarity measure".
  The claim still asks that one decomposition produce both the approximation and the detail, and that there be several detail
  **subbands** to aggregate. The 11 x 11 window is a different operation from the downsampling step, makes no
  subband, and the variance pools over positions, not over subbands. Scales cannot stand in for the subbands either, since
  the decomposition is "one level".
- **Claim 17** is narrower: "performing a two dimensional discrete wavelet decomposition" with "three detail subbands, including a
  horizontal subband, a vertical subband, and a diagonal subband", giving a "Wavelet Structural Similarity (WSSIM) score".
  None of these is in M2.
- **Claim 25** (system) has modules for the steps of claim 1, including "a module for aggregating the detail subbands of the
  image X". Same result.
- **Depends on:** M2 never making detail layers. Averaging 2 x 2 pixels and downsampling equals, up to a constant, the
  approximation band of a Haar wavelet. With that filter, the verdict rests only on the missing detail bands and what is built
  from them. The design does not name its filter.

**Row 45, JP5510688B2** (paraphrase in English of Japanese claims, read twice; the claim numbers are the tool's inference).
Independent claims 1 (method), 10 (system) and one medium claim (16 in the first reading, 18 in the second).
**Does not read, on a paraphrase.** Missing: edge maps built from intermediate and detail subbands.

| Claim 1, paraphrased | Design |
|---|---|
| Apply an N-level multiresolution decomposition to a reference and a distorted image | In part: M2 repeats low-pass and downsampling over five scales, but makes no intermediate or detail subbands |
| Apply a quality metric to the level-N approximation subbands | Arguably M2 at its coarsest scale |
| Build an edge map of each image by aggregating the intermediate and detail subbands | **None** |
| Apply the metric to the two edge maps | **None** |
| Combine the two scores | In part: M2 multiplies scores of five scales, none of them from an edge map |

- Claim 10 and the medium claim have the same steps. Both readings agree on the edge maps. Unlike row 1, this claim covers several
  levels, so the edge maps carry the whole verdict. The exact Japanese claims should be read by a person.
- Its US relatives (rows 2, 3, 5 and 6) have lapsed, and their claims are not recorded here. Row 1 is the nearest exact text.

**Row 50, US8983206B2** (OCR, exact). Independent claims 1 and 18. **Does not read.** Missing: the spatial shift.

| Claim 1 | Design |
|---|---|
| "transforming the distorted image Y and the undistorted reference image X by a transformation process", one "having a blindness property of not containing all information regarding an image to be transformed" | Open: a low-pass filter with downsampling loses information, so M2 might be called such a process |
| "spatially shifting pixels in the reference image X and the distorted image Y by a spatial shift, having the same predefined amount of pixels, to generate a spatially shifted version X2 ... and a spatially shifted version Y2" | **None.** A sliding window moves over the image; the image is not shifted |
| "transforming the spatially shifted version Y2 and the spatially shifted version X2" | **None** |
| a measure "as a function of" all four transforms | **None** |

- Claim 18 (system) has the same steps.
- **Depends on:** computing M2 once, at one alignment of the downsampling grid.

**Row 12, US10165281B2** (OCR, exact). Independent claims 1, 16, 31 and 32. **Does not read.** Missing: the viewing
resolution factor, and a video.

| Claim 1 | Design |
|---|---|
| "producing a multi-dimensional quality map of a video being assessed", over "one or more of two spatial dimensions, one scale dimension, one time dimension, and one distortion type dimension" | In part: M2 makes local values over position and scale, for a still image and not a video |
| "determining a viewing resolution factor in the unit of pixels per degree of visual angle" from screen and viewing parameters | **None** |
| "utilizing the viewing resolution factor in the combination of the multi-dimensional quality map into a scalar or vector-valued measure" | **None.** M2 combines scales with fixed published weights |

- Claim 16 (system) has the same elements. Claims 31 and 32 add "a spatial or spatiotemporal contrast sensitivity
  function (CSF)", which the design also lacks.
- **Depends on:** scale weights that never come from a screen or a viewing distance.

**Row 13, CN105981384B** (paraphrase in English; claims 1 and 16) and **row 14, CA2958720C** (paraphrase; claims 1, 16,
31 and 32). **Does not read, on a paraphrase**, for both: the paraphrases give row 12's steps, including the viewing
resolution factor. Basis: that and row 12's exact claims.

**Row 7, US9615085B2** (OCR, exact). Independent claims 1 and 10; claim 9 (medium) refers to the method claims.
**Does not read.** Missing: everything about encoding.

| Claim 1, "method of video coding with rate-distortion optimization" | Design |
|---|---|
| "estimating ... a derivative of the structural similarity (SSIM) quality measure with respect to a quantization step Q using a reduced-reference SSIM model that utilizes a source video only" | **None.** M1 compares two full images |
| "estimating ... a derivative of the data rate R" | **None** |
| "minimizing ... a joint cost function defined as a sum of the data rate and one minus SSIM" | **None.** M4 also uses 1 minus a score, but adds no data rate and minimizes nothing |
| "utilizing ... a Lagrange parameter"; determining the optimal one from the two derivatives; using it "to encode the source video" | **None** |

- Claim 10 (system) has the same elements.

**Row 10, CN103918262B** (paraphrase in English; claims 1, 8 and 15). **Does not read, on a paraphrase:** a video encoding
method that minimizes rate plus an SSIM-based distortion and adjusts the quantization of groups of pictures. The design has
no encoder, rate or quantization. Basis: the paraphrase and row 7's exact claims.

**Row 8, US10021383B2** (OCR, exact). Independent claims 1 and 11; claim 9 (medium) refers to claim 1.
**Does not read.** Missing: every step.

| Claim 1, "method of perceptual video coding" | Design |
|---|---|
| "producing a prediction residual by subtracting a current frame of video footage from a prediction"; transforming it "to form a set of transform coefficients" | **None** |
| "utilizing a transform domain structural similarity index to determine a divisive normalization factor for each transform coefficient" | **None.** M1 works on pixels and sets no such factor |
| "adjusting a quantization parameter"; "quantizing the transform coefficients"; "performing a rate-distortion optimization and entropy coding" | **None** |

- Claim 11 (system) has the same elements.

**Row 9, CA2837755C** (paraphrase; claims 1, 9 and 17) and **row 11, CN103918271B** (paraphrase in English; claims 1, 10
and 19). **Does not read, on a paraphrase**, for both: video encoding of a prediction residual, with a normalization factor
from SSIM, quantization and entropy coding. Basis: the paraphrases and row 8's exact claims.

**Row 37, US11546607B2** (OCR, exact; the grant of row 21). Independent claims 1, 11 and 19. **Does not read.** Missing:
training, a model and video.

| Claim 1, "video data processing method" | Design |
|---|---|
| "generating training data based on one or more video sequences, the training data including a rate-distortion cost function dependent on a similarity index comprising at least one of structure similarity index (SSIM) or multi-scale structural similarity index (MS-SSIM)" | **None.** M2 computes MS-SSIM, but there is no training data, video or rate |
| "training a rate-distortion optimization (RDO) model using the training data" | **None** |
| "processing the one or more video sequences using the rate-distortion optimization model" | **None** |

- Claims 11 (apparatus) and 19 (medium) have the same steps.

**Row 19, US10325346B2** (OCR, exact). Claim 1 is the only independent claim. **Does not read.** Missing: the upscaled
third image and the optimization.

| Claim 1, "downscaling images" | Design |
|---|---|
| "generating a second image ... by downscaling the first image" | M2, as its downsampling step |
| "upscaling the second image to a third image" of the first image's size | **None** |
| sampling matching areas of the first and third images and "measuring a similarity" | **None.** M1 compares a reference and a new image, not an image with its own reduced copy |
| "recursively adjusting values of third set of pixels until the image perception value matches a perceptual standard value within a pre-defined threshold" | **None.** The comparison changes no image |
| "adjusting individual pixel values in the second image"; "storing the individual pixel values as the second image" | **None** |

**Row 20, US10699396B2** (OCR, exact). Independent claims 1 and 11. **Does not read.** Missing: every step but a
comparison with a threshold.

| Claim 1 | Design |
|---|---|
| "receiving an encoded video" | **None** |
| "determining a saliency-weighted image quality metric for each video frame" | **None.** M1 to M4 weight scales and channels, not places in the image |
| determining frames whose metric "is below a threshold" | In part: M5 compares one number per image with a threshold |
| "assembling a playlist including the video frames" below the threshold | **None** |

- Claim 11 (system) has the same elements.

### Color

**Row 17, US11776099B2** (OCR, exact, with its certificate of correction). Independent claims 1 and 10; claims 15 (medium) and 16
(apparatus) are tied to claim 1. **Does not read.** Missing: the ITP color space, difference images and their squares.

| Claim 1 | Design |
|---|---|
| "receiving input images comprising a reference image and a test image" | M1, M3 |
| "converting the reference image and the test image to an ITP reference image and an ITP test image in the ITP color space" | **None.** M3 uses Oklab |
| "generating difference images" by "subtracting corresponding pixel values in the ITP reference image and the ITP test image for the I, T, and P color channels" | **None.** M1 takes statistics of each image and their covariance |
| filtering the I difference "with an intensity low-pass filter" and the T and P differences "with a chroma low-pass filter" | **None** |
| "generating sums of squared values based on corresponding pixel values" of the filtered differences | **None** |
| "generating the image quality metric as a function of the sums of squared values" | **None.** M4 adds three MS-SSIM differences |

- **Is the claim limited to ITP?** By its words, yes. Both independent claims say "in the ITP color space" and none speaks of
  a lightness and color space in general. Claim 3 ties ITP to another named space: its T is the Ct channel "in the ICtCp color space"
  divided by 2. Oklab is a different space with other formulas.
- **Claim 10** filters first and subtracts after. This is closer: M1's local means are low-pass filtered channels, and 1 minus the
  luminance term holds the square of their difference. But M1 makes no difference images, adds no squares across the three
  channels, and the claim again needs ITP.
- **Depends on:** Oklab, not ITP or ICtCp, including for the reported PSNR, whose color space the design leaves open.

**Row 49, US11532077B2** (OCR, exact; the OCR drops claim 20's opening line). Independent claims 1, 11 and 20.
**Does not read.** Missing: a reconstructed video. The closest row on M3 and M4.

| Claim 1, "estimating the perceived quality of reconstructed videos" | Design |
|---|---|
| a first feature value "based on a first color component associated with a first reconstructed video and a second color component associated with a first video from which the first reconstructed video is derived" | In part: M3 compares channel a (or b) of two images. **No video, and the new image is not derived from the reference**: both come from the same test input |
| a second feature value "based on a first brightness component associated with the first reconstructed video" | In part: M3 on lightness, again with no video |
| "computing a first perceptual quality score based on the first feature value and the second feature value", for "at least one frame included in the first reconstructed video" | In part: M4 combines the channels, for a still image |

- Claim 1 needs **no trained model**. That is only in claim 3 and in independent claim 20 ("inputting ... into a trained machine
  learning model"). So the fixed 4:1:1 weights do not separate the design from claim 1; the words about video do.
- Claim 11 (media) has claim 1's elements with one combined feature vector. Same result.
- **Depends on:** comparing still test images with a stored reference. Scoring decoded video against its source by M3 and M4
  would meet the missing words. Scoring a decoded JPEG against the image it was made from would come closer, though it
  is still no video.

**Row 48, US11557025B2** (OCR, exact). Independent claims 1, 11 and 20. **Does not read.** Missing: a training video,
distortion over frames, machine learning and a subjective score.

| Claim 1, "generating a perceptual video quality model" | Design |
|---|---|
| a first and a second feature value from a color and a brightness component of "a first reconstructed training video" | In part: M3 has a value per channel. No video, and nothing is for training |
| a third feature value "based on an amount of distortion ... across a first sequence of frames" | **None** |
| "performing one or more machine learning operations" on these values and "a first subjective quality score", "to generate a trained perceptual quality model" | **None.** M4's weights are fixed |

- Claims 11 (media) and 20 (system) also need the sequence of frames, the subjective score and the trained model.
- **Depends on:** weights and thresholds that are never learned. A person raising a threshold sets one number for one
  reference; no model comes out of it.

### Testing (M5)

**Row 51, US9251435B2** (OCR, exact; claims 1, 9 and 15) and **row 52, US9424481B2** (OCR, exact; claims 1, 19 and 20).
**Does not read**, for both. Missing: choosing the most similar reference, and balancing.

| Row 51 claim 1; row 52 claim 1 | Design |
|---|---|
| 51: "receiving ... an image, the image depicting a screenshot of results of an application test"; 52: only "receiving an image" | 51: in part, since a rendered photo is not a screenshot. 52: M5 |
| "comparing ... the image to a plurality of reference images" | **None.** Each output has its own baseline |
| selecting a reference image "that is the most similar to the image" | **None** |
| "generating ... a delta image representing a difference between the reference image and the image"; storing it "with a reference to the reference image" | **Open:** the design does not say whether a difference image is made or saved |
| balancing the number of reference images with the number of delta images to maintain "a predetermined ratio" of counts or of average sizes | **None** |

- The other independent claims have the same steps. The open point does not decide the verdict.
- **Depends on:** a fixed pairing of each output with one baseline, and no store that trades references for differences.

**Row 53, US10902644B2** (OCR, exact). Independent claims 1 and 11. **Does not read.** Missing: the models of the display and the eye.

| Claim 1 | Design |
|---|---|
| "applying at least one display property to a test image" and to a reference image | **None** |
| "converting the display modified test image from a spectral domain to 3-color space" | **None.** M3 converts colors, never spectra |
| "applying a cone absorption mosaic ... for a plurality of eye positions"; "generating an eye modified test image" | **None** |
| comparing the eye modified images "to determine human perceivable differences" | In part: M5 compares two images, not eye modified ones |

- Claim 11 (system) has the same elements.

**Row 54, US9298598B2** (OCR, exact). Independent claims 1, 8 and 15. **Does not read.** Missing: interface screenshots,
masks and version-specific changes.

| Claim 1 | Design |
|---|---|
| "generating ... a screenshot of each of a plurality of images of a graphical user interface (GUI) of the application" | **None.** M5 compares rendered photos, not the interface |
| "masking ... time-variant changes in the screenshot" | **None** described |
| comparing with "a plurality of patterns comprising images previously generated by the application" | In part: a baseline is earlier output, but there is one for each image |
| "rendering a difference ... when the difference is below a threshold" | **None.** M5 acts when the difference is **above** the threshold, and does not say a difference is drawn |
| "determining whether there are version-specific changes"; masking them out, or "hiding background of the screenshot" | **None** |

- Claims 8 (apparatus) and 15 (medium) have the same steps. A user accepting an image as a new pattern is only in dependent claims
  (5, 6, 12, 13, 19 and 20).

**Row 68, US9934129B1** (OCR, exact). Independent claims 1, 9 and 13. **Does not read.** Missing: everything but
comparing test results.

| Claim 1 | Design |
|---|---|
| two sets of screenshots of "a graphical user interface of the application", from tests "at a first target device" and "at a second target device" | **None.** M5 takes no screenshots |
| each with "respective metadata" that is "non-pixel information" | **None** |
| deciding similarity from the metadata "and not based on the respective image" | **None**, and the opposite of M1 to M4, which use only pixels |
| assigning a screenshot to "a cluster"; showing "a graphical indication of the cluster" | **None** |

- Claims 9 (system) and 13 (medium) have the same steps.

**Row 69, US11734165B1** (OCR, exact). Independent claims 1 (system) and 11 (method). **Does not read.** Missing:
interface screenshots and test reports with matched steps. The closest row on M5.

| Claim 1 | Design |
|---|---|
| receiving "a baseline test report" and "a recent test report", each "comprising a plurality of test steps" | **None.** What is kept is an image, not a report |
| "match each test step of the baseline test report with a corresponding test step of the recent test report" | **None.** In a loose sense, each output is paired with its baseline |
| comparing "a first user interface screenshot captured during execution of the test step" with a second | **None.** A baseline holds "the edit's direct output in Oklab, values above white included", or the exported image ([Baselines](../architecture/baselines.md#test-images-for-baselines)), not a picture of the interface |
| determining "one or more differences" between them | In part: M4, on other images |
| "generate a differential image based upon the one or more differences" | **Open:** not described. The local SSIM values inside M1 could be called one |
| "store the differential image in a data store" | **Open:** not described |

- Claim 11 (method) has the same steps.
- **Depends on:** no interface screenshots. If the same tool later compared pictures of the window, step by step from
  two test reports, and saved difference images, every element could be met. Not saving difference images is a second safeguard.

**Row 71, US10909024B2** (OCR, exact). Independent claims 1, 5 and 9. **Does not read.** Missing: the web form, cropping,
difference images and the second test. It is the closest to M5's step where a person decides.

| Claim 1, "developing and testing a web-based form" | Design |
|---|---|
| "generating a possible update for a testing form in an application builder" | **None** |
| testing that "automatically executes upon generating the possible update" | **Open** when tests start; there is no form or builder |
| a "baseline screenshot" and an "updated screenshot" from "baseline artifacts" and "local artifacts" | **None.** The baseline is a stored image, not artifacts a screenshot is made from |
| "identifying coordinates of edges of a content portion of interest" and "cropping the content portion" | **None.** Some test **inputs** are crops of sensor values; the images compared are not cropped |
| "a spatial unit-by-unit comparison"; "displaying the first differential image" | **Open** whether a difference image is shown. Flagging by single pixels or small tiles is ruled out ([Baselines](../architecture/baselines.md#comparison-with-baselines)) |
| "receiving a first input validating or rejecting the one or more changes" | M5: a person accepts or rejects |
| when validated, "setting the first set of updated local artifacts as a second set of baseline artifacts" | In part: one of the four outcomes makes the new image the baseline ([Flagged changes](../architecture/baselines.md#flagged-changes)) |
| when validated, testing again "in an application deployment environment", with a second difference image and a second input | **None** |

- Claims 5 (system) and 9 (medium) have the same steps.

**Row 27, US8063908B1** (OCR, exact). Independent claims 1, 15, 16, 18, 19, 20, 21, 22 and 23. **Does not read.** Missing:
a graphics processor design, and automatic adding to a set of references.

| Claim words | Design |
|---|---|
| "identifying a test image" (claims 1, 15, 18 to 21) | M5 |
| "selecting a selection mode" such as "a channel match mode, a downsample match mode, and an upsample match mode" (1, 15, 16), or one "based on a number of reference images" (18, 20, 22) | **None** |
| "automatically selecting ... a reference image from a set of reference images" (all) | Open: looking up an output's own baseline could be called this |
| selection by "an enabled/disabled color buffer indicator" or "an enabled/disabled Z-buffer indicator" (19, 21, 23) | **None** |
| "validating a graphics processor design using the test image and the selected reference image" (all) | **None.** M5 tests photo processing code |
| "automatically and conditionally adding the test image to the set of reference images, based on a result of the validation" (all) | **None** for a flagged change: a person picks the outcome. **Open** for output that is not flagged: nothing says whether it is ever stored as a reference |

- The open points do not decide the verdict, since all nine claims also need the graphics processor design and a mode or buffer
  indicator.
- **Depends on:** testing Cahun's code and not a graphics processor, and no automatic adding of references.

**Row 28, US9009669B2** (OCR, exact). Independent claims 1, 10 and 17. **Does not read.** Missing: an interface component,
servers that simulate a client, and crop or mask.

| Claim 1, "testing a user interface component" | Design |
|---|---|
| "retrieving, by one or more server computing systems, client-executable code for rendering a user interface component" and executing it, "simulating the rendering" by the client | **None** |
| "storing ... the rendered portion of the user interface component as a test image" | **None.** M5's image is a processed photo |
| "retrieving ... an expected image" | M5, as the stored reference, but of no interface |
| "cropping or masking ... one or more portions of the test image to produce one or more exempted portions to not be compared" | **None** described. M1 to M4 use the whole image |
| "determining ... whether the test image matches the expected image"; if not, "an indication of an error condition" | M5, by flagging |

- Claims 10 (system) and 17 (media) have the same steps. Storing the test image as the new expected image when a user says so is
  only in dependent claims (8, 9, 15, 16, 22 and 23).
- **Depends on:** no interface tests of this kind, and no masked regions.

**Row 29, US8971642B2** (OCR, exact). Independent claims 1, 10 and 19. **Does not read.** Missing: a webpage, and the search for the
best matching portion.

| Claim 1 | Design |
|---|---|
| "receiving input specifying a change to a parameter relating to display of a visual content in a webpage" and, in response, "generating a test image of the webpage" | **None** |
| comparing it with "a predetermined target image" that "is stored in a repository" | M5, as the stored reference |
| "selecting a plurality of different portions of the generated test image, where each portion has a same size as the predetermined target image" | **None.** The two images have one size and are compared once |
| "identifying a portion of the plurality of different portions having a smallest difference" and checking it against "a threshold difference" | In part: M5 has a threshold, but no smallest of several |
| "selectively providing a failure notification" | M5, by flagging |

- Claims 10 (medium) and 19 (system) have the same steps. A user finding the test image acceptable, so that the target is updated, is
  only in dependent claims (6, 15 and 24).
- **Depends on:** never searching for the best alignment or position before scoring.

**Row 31, US9448908B2** (OCR, exact). Independent claims 1 and 14. **Does not read.** Missing: screens, interactions and the model.

| Claim 1, "recording a session" | Design |
|---|---|
| "a plurality of screenshots of a respective plurality of screens displayed by an application" | **None** |
| "first transition information" and "second transition information", each with "information describing" an interaction; including them "in a model" | **None** |
| receiving "a set of screenshots and events" of a session and "relating the received screenshot to a screenshot included in the model" | **None** |
| "determining a difference between the received screenshot and the screenshot included in the model" | In part: M4, on other images |
| "producing a recorded session by recording the difference and a reference to the screenshot included in the model" | **Open** whether the difference value is stored for each baseline; there is no session |

- Claim 14 (medium) has the same steps.

**Row 36, US12165384B2** (OCR, exact; the grant of row 32). Independent claims 1 and 13. **Does not read.** Missing: a web
application, greyscale or HSV, descriptors and highlighting. The only testing claim that names structural similarity.

| Claim 1, "automated cross-browser user interface testing" | Design |
|---|---|
| a first and a second image file of a "user interface view of a web application", on "a first testing platform" and "a second testing platform" | **None.** A baseline may come from another system than the new output, but shows no interface |
| "converting the first image file and the second image file to greyscale images or to a hue-saturation-value (HSV) representation" | **None.** M3 uses Oklab. Its lightness channel is never used alone |
| "using a structural similarity index measure, including locating a plurality of local features ..., generating descriptors for each of the plurality of local features, and comparing the descriptor" of each | In part: M1 is a structural similarity measure, from window statistics at every position. **No features or descriptors** |
| finding "a common user interface view when the structural similarity index measure is within a predetermined range" | In part: M5 has a threshold, on other images |
| "highlighting ... one or more corresponding regions" that "visually diverge from each other" | **None** described |
| "transmitting ... a notification message to one or more remote computing devices", with both highlighted images | **Open** how a person is shown the two images; none is highlighted |

- Claim 13 (system) has the same elements.
- **Depends on:** no interface images, no greyscale or HSV step, no descriptors, no highlighted regions.

**Row 33, CN109885480B** (paraphrase in English of Chinese claims; no US sibling known). Claims 1 (method), 6 (device) and 7
(medium, referring to claims 1 to 5). **Does not read, on a paraphrase.** Missing: the Android app and the devices.

| Claim 1, paraphrased | Design |
|---|---|
| Record a click path through an Android app, capture baseline screenshots, build a script and upload both to a test server | **None** |
| Push the app and script to many devices at a set time; install, run, save and package screenshots | **None** |
| Match each screenshot to its baseline and flag those whose similarity is below a preset threshold | In part: M5 flags by a threshold, on rendered photos |

- Claim 6 has modules for the same steps.

### Dates of the prior art

Dates only, with no view on validity. There is no Reads or Unclear verdict, so this is for the closest rows.

| Source in this note | Predates the priority date of |
|---|---|
| Burt and Adelson 1983; Wang and Bovik 2002; ICIP 2002 (not read); Toet and Lucassen 2003 (not read); MS-SSIM 2003; SSIM 2004; Yee 2004 | every row in force (the earliest is row 27, 2007-11-08) |
| FFmpeg `vf_ssim.c`, 2015-06-21 | rows 17, 19, 20, 33, 36, 37, 48, 49, 53, 68, 69 and 71 |
| pytorch-msssim issue 7, 2019-09-09 | rows 17, 36, 37, 48, 49 and 69 |
| Oklab, 2020-12-23 | rows 17, 36 and 69; **not** rows 48 and 49 (2020-08-17) |

## Search log

All on 2026-12-31, in three sessions: the first drafted the note, when Google Patents refused every request;
the second read the statuses; the third compared the claims and ran no searches. "ext" is extended mode; "GP" is restricted to patents.google.com, "GP+" also allows
another patent site. About ten links each, no totals. Result columns name what was new.

| Database | Query | Result |
|---|---|---|
| Web ext | SSIM structural similarity patent "image quality assessment" Wang Bovik ... | rows 1, 4, 22 |
| Web ext | SSIM index license royalty free statement ... ssim_index.m | code terms |
| GP ext | patent multi-scale structural similarity MS-SSIM downsampling scales ... | rows 18, 24; WO2011097697 |
| GP ext | Zhou Wang inventor patent ... assignee New York University OR University of Texas | row 23; no author patent |
| Web ext | SSIM patented? Zhou Wang patent SSIM licensing SSIMWave royalty ... | row 7 |
| Web ext | "Zhou Wang" "Abdul Rehman" SSIMWave patent perceptual video quality | row 9 |
| GP ext | US patent claim "structural similarity" luminance contrast structure ... window variance covariance | no new row |
| Web ext | Bovik inventor patent ... University of Texas Board of Regents ... Sheikh | none |
| Web ext | Zhou Wang Eero Simoncelli patent New York University ... complex wavelet | none |
| GP ext | color image structural similarity patent SSIM on each color channel weighted sum ... Lab | Disney applications |
| GP ext | patent automated visual regression testing screenshot ... threshold per test user approves | row 30; applications |
| Web ext | Applitools patent visual testing baseline ... accept reject | product pages only |
| GP+ ext | Applitools Ltd patent "visual differences" baseline ... | Applitools family; Sarnoff (expired list) |
| GP+ ext | patent rendering regression test reference rendered image perceptual difference ... graphics driver | row 34 |
| GP+ ext | patent golden image test SSIM score below threshold test fails ... | row 29 |
| Web ext | Nvidia patent FLIP difference evaluator ... | none |
| GP+ ext | Adobe OR Microsoft OR Apple patent ... golden reference perceptual threshold ... | row 26 |
| Web ext | "structural similarity" patent 2003 2004 "Zhou Wang" US patent 7 ... | US7170933 |
| Web | Wang Bovik universal image quality index 2002; multiscale SSIM Asilomar 2003 | papers |
| GP+ ext | patent computing MS-SSIM apparatus hardware efficient calculation claim ... | no new row |
| GP ext | patent method for calculating SSIM hardware video encoder ... Intel OR Apple OR Google OR Netflix OR Dolby | no new row |
| Web | US7170933 ... Kouloheris Lu Wang IBM | confirmed |
| Web | Netflix patent VMAF elementary metrics fusion ... | no patent |
| Web ext | IMAX SSIMWAVE patent "structural similarity" color ... tone mapped | PCT/IB2024/057439 (title only) |
| GP ext | 图像质量评价 专利 多尺度结构相似度 颜色空间 Lab三个通道分别计算 加权 MS-SSIM | rows 23, 25 |
| Web ext | "8,532,396" ... École de technologie supérieure filed 2009 ... | dates |
| Web | US9615085 Zhou Wang filed ... claim 1 filing date priority | none |
| Web ext | WO2011097697A1 US20110038548 ... assignee filing date | rows 2, 6 |
| Web ext | Applitools US patent 9,450 screenshots Carmi ... | row 31 |
| Web | US8515182 OR US8660364 structural similarity quality measure ... | rows 3, 5 |
| GP ext | patent image comparison testing uses SSIM screenshot UI test automation claim | row 32 |
| GP ext | CN 界面自动化测试 截图比对 结构相似度 SSIM 阈值 基准图片 回归测试 | row 33 |
| GP ext | patent perceptual difference of video frames for graphics testing Microsoft "golden image" ... | no new row |
| Web ext | Hector Yee perceptual image diff 2004 ... | Yee paper |
| Web ext | Toet Lucassen 2003 ... color SSIM CIELAB ... | Toet paper |
| Web ext | "structural similarity" SSIM "not patented" OR "patent-free" ... | no statement |
| GP+ ext | Hamid R. Sheikh inventor patent ... Alan Bovik inventor patents list | none |
| Web | Toet Lucassen 2003 universal colour image fidelity metric Displays ... | TNO records |
| Web ext | Mozilla reftest fuzzy annotation per-test tolerance ... | date not found |
| Web | Björn Ottosson Oklab December 2020 | post |
| Web ext | MS-SSIM negative contrast-structure clamp ... dssim ... | pytorch issues |
| GP ext | patent "SSIM" calculation reduce computation integral image ... | no new row |
| Web ext | US10165281 objective perceptual video quality ... filing date 2015 | row 12 |
| Web | US10021383 structural similarity based perceptual video coding ... | row 8 |
| Web | US20110038548 OR US8515181 OR US8660364 ... expiration | none |
| GP ext | patent visual regression testing per-test threshold ... human approves new baseline | rows 27, 28 |
| Web | US9448908 Applitools visual matching ... | no new row |
| Web | Dolby HDR image difference metric patent SSIM color channels ... US8760578 | rows 15 to 17 |
| GP ext | patent weighted SSIM Y U V channels weights 4:1:1 ... | no new row |
| GP ext | patent "mean structural similarity" ... Gaussian window ... filed 2004-2007 | no new row |
| Web | Wang Lu Bovik 2002 video quality ... color components weighted ... | ICIP 2002 weights |
| Web | image testing tool structural similarity per-test threshold ... 2010 2011 ... history | nothing dated |

Row 20 and row 21 came from the SSIM video-coding and color searches above.

Second session:

| Database | Query | Result |
|---|---|---|
| GP ext | patent multi-scale structural similarity color image each channel of opponent color space ... | no new row |
| GP ext | Netflix OR Apple OR Adobe OR Google patent screenshot comparison ... threshold per image ... | row 51 |
| GP ext | inventor Zhou Wang OR Alan Bovik OR Hamid Sheikh OR Eero Simoncelli patent "image quality" "structural information" ... | WO2011143223A2 (Bovik, no-reference; not read) |
| Web ext | patent "SSIM" computed separately for L, a, b channels ... negative values set to zero ... | no new row |
| GP ext | Apple OR Adobe OR Microsoft OR Nvidia patent automated render testing golden image ... | row 54 |
| GP ext | patent weighted luminance chrominance multi-scale SSIM weights 4:1:1 ... | no new row |
| GP ext | 彩色图像质量评价 专利 颜色空间 亮度通道和色度通道分别计算多尺度结构相似度 加权融合 | row 62 |
| GP ext | Apple Inc patent screenshot-based testing user interface reference image ... SSIM | row 55 |
| GP ext | patent 画像比較 構造的類似性 SSIM テスト レンダリング 基準画像 閾値 OR 특허 렌더링 테스트 구조적 유사도 ... | no new row |
| Web | Microsoft US patent Ozcan Lal De Barros "visual parity" ... | no US counterpart of row 35 found |

Other new rows came from the cited-by, similar-document and family lists on the pages read.

**Pages loaded:** the Waterloo pages (`publications.htm`, `ssim`, `msssim`, `uqi`, `icip02`, `icip02b`,
`vssim`), the NYU and LIVE SSIM pages, LIVE's research index, `ssim_index.m`, FFmpeg `vf_ssim.c` and its
commit history, TensorFlow `image_ops_impl.py`, the dssim repository page, the pdiff page, the Oklab post,
Crossref records, pytorch-msssim issue 7, and `eureka.patsnap.com` pages for the numbers cited above.

**Status fetches, first session.** `https://patents.google.com/patent/<number>/en` for rows 1 to 35: all
refused (302 to `google.com/sorry`), not followed.

**Status fetches, second session.** The same address, one request at a time, for every number in rows 1 to 72
and for the four pages left out above. None was refused. Long pages were read on from a character offset to
reach their claims.

**Claims, third session.**

- The 23 US grants: OCR text of all claims, made from the patent PDFs before this session and read from disk. 22 PDFs came from
  the USPTO; that of row 36 came from the link on its Google Patents page.
- Row 45: `https://patents.google.com/patent/JP5510688B2/en`, one page read in three parts (from characters 0, 100000 and 200000).
  Not refused. The tool found the claims in the third part but would not quote them, and gave a second paraphrase. The exact
  text was **not obtained**. The last 11,366 characters were not read.
- Rows 9, 10, 11, 13, 14 and 33: nothing fetched; judged from the second session's paraphrases.
- The description of row 1 was not read: the PDF could not be rendered (`pdftoppm` missing).

Refused or failed in the first session:

- Google Patents: every request, as above.
- `patents.justia.com` (two inventor pages, the Applitools assignee page), `freepatentsonline.com`,
  `uspto.report`: HTTP 403.
- USPTO `image-ppubs` PDF of US8532396: scanned images, unreadable. PDFs of the SSIM, MS-SSIM and Toet
  papers: compressed, and no PDF renderer on the machine (`pdftoppm` missing).
- Crossref 10.1109/ACSSC.2003.1292216, 10.1109/97.995823, 10.1080/10867651.2004.10504900: HTTP 429.

## Open uncertainties

- **For a person to decide:**
  - Whether MS-SSIM may be built, under [Patent policy](../architecture/patents.md#patent-policy). No verdict here is Reads or
    Unclear, but the candidate search is unfinished, and a comparison of texts cannot say that nothing covers the design.
  - Whether rows 1, 45 and 49 need a lawyer's view, as the closest. Whether something different counts as equivalent to
    a claimed element (Oklab to ITP in row 17, local variance to an aggregate of detail subbands in row 1) is a legal question
    this note does not answer.
  - Whether to have the exact claims of row 45 read in Japanese, and those of rows 9, 10, 11, 13, 14 and 33 in their own
    language.
  - Whether to accept the list in [What to keep out of the design](#what-to-keep-out-of-the-design) as rules.
- **Left open by the design, none deciding a verdict today:**
  - Whether a difference image, or a map of local SSIM values, is saved or shown (rows 36, 51, 52, 69, 71). Smallest safe
    choice: neither; show the two images and the numbers.
  - Whether any region may be masked or cropped before comparing (rows 28, 54, 71). Safe choice: never.
  - Whether output that is not flagged ever becomes a stored reference by itself (row 27). Safe choice: only when a
    person asks.
  - Which low-pass filter M2 uses (row 1), and in which color space PSNR is computed (row 17).
  - Whether pictures of the window will ever be tested this way (row 69 above all). They are not in the design, and would need
    their own claim check.
- **The design here is shorter than [Baselines](../architecture/baselines.md).** That section also has a fixed allowance on systems
  other than macOS on Apple silicon, and four outcomes for a flagged change, two of which store a new baseline. Both were
  taken into account.
- **For a person, on statuses:**
  - Rows 24, 25, 35, 47 and 64 have no Status: ceased, withdrawn or pending. Row 64 (Kyocera, Japan) is still
    pending.
  - Rows 26, 39, 57, 70 and 72 are marked lapsed from a fee event while the page also shows a later expiration
    date. The row 39 lapse (effective 2026-02-25 on the page) is recent; whether it can still be revived was
    not checked.
  - Rows 32 and 21 are application publications marked In force because their pages show "Active".
- **Claims.** The US claims are OCR text and may hold small errors; no garbled passage touched a deciding element. The seven
  foreign ones are paraphrases. Descriptions were searched, not read in full, for two rows:
  - Row 1 describes the detail subbands as horizontal, vertical and diagonal layers of fine edges, and names Wang's multi-scale
    SSIM of 2003 as earlier work "incorporating image details at different resolutions in pixel domain".
  - Row 49 uses "reconstructed video" throughout for video decoded from an encoded version. No passage found extends it to
    a still image.
  - No other description was read. Claims of lapsed, abandoned and blank rows are mostly not recorded, including row 64, which
    is pending and could still be granted.
- **Legal status.** Google's estimate only. No patent office register was consulted.
- **Authors' patents.** No search of an official inventor index (USPTO, Espacenet) for Wang, Bovik, Sheikh or
  Simoncelli was possible. Biographies seen in a search summary say Bovik holds two US patents; one search
  surfaced WO2011143223A2 (no-reference quality, Moorthy and Bovik), which was not read. No Simoncelli or
  Sheikh patent surfaced.
- **Institutions.** University of Texas, NYU and Waterloo were searched only through web search. Their
  licensing offices' listings were not searched or contacted.
- **Candidate search: unfinished.** It stopped after 30 further patent pages, with new rows still appearing.
- **M1 and M2, leads not read:** US11756197B2, US11908116B2 (cite row 50); US12530753B2 (cites row 20's
  family).
- **M3:** no search found anything on an offset for signed color channels or on setting negative scores to 0.
  This rests on few searches.
- **M4:** one search on the weights; it added nothing.
- **M5, leads not read:** US10387292B2 (continuation of row 68), the parent of row 53 (US16/052,545),
  US7379600 (Microsoft), US8566792B2, US8959483B2, US9372779B2, US10438093B2, US10963731B1, US11698849B2,
  US11792482B2, US12259810B2, US12762655B2, US9437020B2, US20080012856A1, US7076101B2, CN115437946A,
  CN110765026A, CN108876756B, KR102833399B1, CN117632772B and others on the cited-by lists of rows 27 to 29,
  31 and 36. US20050188357A1 was published in 2005, so it was filed more than 20 years ago.
- **Not searched:** Espacenet, USPTO full text, J-PlatPat, CNIPA, KIPRIS, and CPC classes (G06T 7/0002,
  G06T 2207/30168, H04N 17/004, G06F 11/36). No search by assignee field; company names were only query words.
- **Family members** listed under "Seen and left out" were not given rows or status checks. The other family
  members of rows 7 to 14 were not all traced.
- **Prior art:** no paper read in full. The ICIP 2002 and Toet weightings rest on search summaries.
- **Assumed:** the design is a developer-only tool. No verdict relies on that, and no view is taken on whether such
  use matters legally.
