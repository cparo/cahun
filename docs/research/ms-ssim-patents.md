# Patent status of SSIM and MS-SSIM for comparing rendered output

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

> **State of this note.** Statuses were read from Google Patents for 67 of 72 candidate rows; the other 5
> have a reason in place of a status. 32 rows are in force (30 granted patents). Their independent claims
> are recorded mostly as paraphrases and have not been judged against the design. The candidate search
> stopped on its page budget, not because it ran out of new results.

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

"In force" lists rows whose page shows "Active"; listing a row says nothing about what its claims cover.

| Element | What the search shows | In force, rows | Search stopped on |
|---|---|---|---|
| M1, SSIM | No patent by the method's authors on the index itself found. Patents of ÉTS, SSIMWAVE (now IMAX) and others build on SSIM | 1, 7 to 14, 19, 20, 21/37, 32/36, 45, 50 | Page budget |
| M2, MS-SSIM | No patent on the published method itself found. ÉTS, SSIMWAVE and Alibaba patents concern wavelet-level, scale-aware or MS-SSIM quality | 1, 12 to 14, 21/37, 45, 50 | Page budget |
| M3, per-channel color | Color quality patents by Dolby (a color difference metric) and Netflix (learned models on color and brightness features) | 7, 17, 48, 49 | Page budget |
| M4, weighted mean 4:1:1 | No patent found whose title or claims as read name these weights. Row 62 (lapsed) weights per-channel similarities | none | The weights search added nothing new; one lead (row 62) came from the M3 pass |
| M5, test use and thresholds | Many patents on rendering and screenshot tests | 27 to 29, 31, 32/36, 33, 51 to 54, 68, 69, 71 | Page budget, with leads left |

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

Independent claims of patents in force, as the fetch tool returned them from each Google Patents page.
Each entry says whether the wording is **verbatim** or a **paraphrase**. Nothing here is judged against the
design; exact text must be read from the page before it is. The fetch tool is a small model that condenses
the page, so a paraphrase may drop or alter a limitation, and its list of independent claims may be
incomplete. Rows 21 and 32 have no entry of their own: see the grants, rows 37 and 36. Entries are not in row
order.

**Row 1, US8326046B2** (paraphrase; only the quoted openings are verbatim). Independent claims 1, 17 and 25;
claim 24 (medium) refers back to claim 1.

- 1 (method): "A method for determining a measure of similarity between an image X and an image Y": decomposes
  both images one level, computes an approximation similarity measure from the approximation subbands and an
  edge similarity measure from aggregated detail subbands, and combines them into an SSIM score.
- 17 (method): same opening; a two-dimensional discrete wavelet decomposition into approximation, horizontal,
  vertical and diagonal subbands, the same two measures, combined into a WSSIM score.
- 25 (system): processor and storage forming modules that mirror claim 1.

**Row 7, US9615085B2** (paraphrase, except the quoted phrase). Independent claims 1 and 10; claim 9 (medium)
refers to the method claims.

- 1 (method of video coding): estimate the derivative of SSIM with respect to the quantization step with a
  reduced-reference SSIM model using only the source video; estimate the derivative of data rate; "minimizing,
  by the processor, a joint cost function defined as a sum of the data rate and one minus SSIM"; use a
  Lagrange parameter for the trade-off, determined from the ratio of the two derivatives; encode with it.
- 10 (system): the same operations.

**Row 8, US10021383B2** (paraphrase). Independent claims 1 and 11; claim 9 (medium) refers to claim 1.

- 1 (method of video coding): form a prediction residual; transform it into coefficients; use a
  transform-domain structural similarity index to set a divisive normalization factor per coefficient; adjust
  the quantization parameter by a term proportional to the logarithm of that factor; quantize; do
  rate-distortion optimization and entropy coding.
- 11 (system): the same.

**Row 9, CA2837755C** (paraphrase). Claims 1 (method) and 9 (system), with claim 17 (medium) referring to
claim 1: the same steps as row 8's claims 1 and 11.

**Row 10, CN103918262B** (paraphrase in English). Independent claims 1, 8 (system) and 15 (apparatus); 8 and
15 recite the same functions as claim 1.

- 1 (method of video encoding): use an SSIM-based distortion function that decreases as SSIM rises; minimize
  rate plus that distortion with a Lagrangian parameter; in multi-pass coding, adjust each group of pictures'
  quantization parameter by ranking groups by average SSIM and weighting low-SSIM groups more.

**Row 11, CN103918271B** (paraphrase in English). Independent claims 1, 10 and 19.

- 1 (method of video encoding): subtract a prediction from the current frame; transform the residual; divide
  each coefficient by an estimated SSIM value used as a divisive normalization factor; do rate-distortion
  optimization, quantization and entropy coding; estimate the factor from the current frame, decoded frames
  and/or earlier residuals.
- 10 (system) and 19 (means): the same.

**Row 12, US10165281B2** (paraphrase). Independent claims 1, 16, 31 and 32.

- 1 (method): produce a multi-dimensional quality map of a video (over spatial, scale, time and distortion
  type dimensions); determine a viewing resolution factor in pixels per degree from viewing and screen
  parameters; use it to combine the map into a scalar or vector quality measure.
- 16 (system): the same. 31 (method) and 32 (system): the same plus computing a contrast sensitivity function
  from those parameters.

**Row 13, CN105981384B** (paraphrase in English). Independent claims 1 (method) and 16 (system): the steps of
row 12's claim 1, on a processor and memory.

**Row 14, CA2958720C** (paraphrase; the page's claim text has OCR errors). Independent claims 1, 16, 31 and
32, tracking row 12's claims of the same numbers.

**Row 19, US10325346B2** (paraphrase). Claim 1 is the only independent claim.

- 1 (method): receive a high-resolution image; downscale it to a second image; upscale that to a third image of
  the first's size; sample a patch of the first and of the third at the same place; measure their similarity to
  give a perceptual value; recursively adjust third-image values until the value matches a standard within a
  threshold; set each second-image pixel to a representative of its group; store the second image.

**Row 20, US10699396B2** (paraphrase). Independent claims 1 and 11.

- 1 (method): receive an encoded video; determine a saliency-weighted image quality metric for each frame;
  identify frames below a threshold; assemble a playlist of them.
- 11 (system): the same operations.

**Row 37, US11546607B2** (paraphrase, except the quoted phrase; the grant of row 21). Independent claims 1,
11 and 19.

- 1 (method): build training data from video sequences, "the training data including a rate-distortion cost
  function dependent on a similarity index" (SSIM or MS-SSIM); train a rate-distortion optimization model on
  it; process the sequences with the model.
- 11 (apparatus) and 19 (medium): the same steps.

**Row 45, JP5510688B2** (paraphrase in English of Japanese claims; the fetch tool inferred the claim
numbers). Independent claims 1 (method), 10 (system) and 16 (medium).

- 1: apply an N-level multiresolution decomposition to a reference and a distorted image; apply a quality
  metric to the level-N approximation subbands; build an edge map of each image by aggregating the
  intermediate and detail subbands; apply the metric to the edge maps; combine the two scores.
- 10 and 16: the same steps.

**Row 48, US11557025B2** (paraphrase). Independent claims 1, 11 and 20.

- 1 (method): compute a feature from a reconstructed training video's color component, one from its brightness
  component and one from the distortion in either across frames; machine-learn, with a subjective score, a
  model mapping feature vectors to perceptual quality scores.
- 11 (media) and 20 (system): the same.

**Row 49, US11532077B2** (paraphrase). Independent claims 1, 11 and 20.

- 1 (method): compute a feature from a color component of a reconstructed video, compared against the source,
  and one from its brightness component; derive a perceptual quality score.
- 11 (media) and 20 (system): the same, with 20 feeding the features to a trained model.

**Row 50, US8983206B2** (paraphrase). Independent claims 1 and 18.

- 1 (method): transform a reference and a distorted image; shift both by the same number of pixels and
  transform again; derive a quality score from all four transforms.
- 18 (system): the same.

**Row 51, US9251435B2** (paraphrase). Independent claims 1, 9 and 15.

- 1 (method): compare a screenshot of a test result with stored reference images; pick the most similar; store
  a delta image linked to it; balance the numbers or average sizes of reference and delta images to a ratio.
- 9 (medium) and 15 (system): the same.

**Row 52, US9424481B2** (paraphrase). Independent claims 1 (medium), 19 (method) and 20 (system): the same
steps as row 51.

**Row 53, US10902644B2** (paraphrase). Independent claims 1 and 11.

- 1 (method): apply display properties to a test and a reference image; convert both to a three-color space;
  apply cone absorption mosaics at several eye positions; build eye-modified images and compare them for
  human-perceivable differences.
- 11 (system): the same.

**Row 54, US9298598B2** (paraphrase). Independent claims 1, 8 and 15.

- 1 (method): take screenshots from the application under test; mask time-variant changes; compare with stored
  patterns; report differences below a threshold (the tool's wording); detect version-specific changes and
  mask them or hide the background.
- 8 (apparatus) and 15 (medium): the same.

**Row 68, US9934129B1** (paraphrase). Independent claims 1, 9 and 13.

- 1 (method): run an application under test on two devices; capture screenshots with pixel data and metadata;
  decide from the metadata alone whether they are similar; if so, cluster them and display the cluster.
- 9 (system) and 13 (medium): the same.

**Row 69, US11734165B1** (paraphrase). Independent claims 1 (system) and 11 (method): receive a baseline and a
recent test report with screenshots per step; match the steps; compare the screenshots; generate and store a
differential image.

**Row 71, US10909024B2** (paraphrase). Independent claims 1, 5 and 9.

- 1 (method): a change in an application builder triggers a test that compares screenshots with baseline
  artifacts; content areas are cropped and compared unit by unit into a differential image; a user validates or
  rejects the change; if validated, the updated artifacts become the baseline and the test runs again across
  browsers in a deployment environment, with a second validation.
- 5 (system) and 9 (medium): the same.

**Row 17, US11776099B2** (paraphrase). Independent claims 1 and 10; claims 15 (medium) and 16 (apparatus)
are tied to the method of claim 1.

- 1 (method, quality metric using color differences): receive a reference and a test image; convert both to the
  ITP color space; take per-pixel difference images for I, T and P; low-pass filter the I difference with an
  intensity filter and the T and P differences with a chroma filter; form sums of squares; generate the metric
  from those sums.
- 10 (method): as claim 1, but the I, T and P components are filtered first and the differences taken after.

**Row 27, US8063908B1** (paraphrase). Independent claims 1, 15, 16, 18, 19, 20, 21, 22 and 23.

- 1 (method): identify a test image; select a mode (channel match, downsample match or upsample match);
  automatically select a reference image from a reference set; validate a graphics processor design with the
  two; automatically and conditionally add the test image to the set on the result. In channel match mode the
  reference matches the test image's channels, data types and data sizes. 15 (medium) and 16 (apparatus)
  track it.
- 18 (method): mode chosen by how many reference images the set holds, then select, validate and conditionally
  add. 20 (medium) and 22 (apparatus) track it.
- 19 (method): reference selected by a parameter that includes a color buffer or Z-buffer enable indicator,
  then validate and conditionally add. 21 (medium) and 23 (apparatus) track it.

**Row 28, US9009669B2** (paraphrase). Independent claims 1, 10 and 17.

- 1 (method): servers retrieve client-executable code that renders part of a user interface component; during
  testing they run it to simulate the client's rendering; save the result as a test image; retrieve an
  expected image; crop or mask regions to exclude them from comparison; determine whether the images match;
  report an error if not.
- 10 (system) and 17 (media): the same steps.

**Row 29, US8971642B2** (paraphrase). Independent claims 1, 10 and 19.

- 1 (method): receive input changing a parameter that affects how visual content appears on a webpage;
  generate a test image of the page as a client user would see it; compare it with a stored target image by
  selecting multiple portions of the test image of the target's size, computing a pixel difference score for
  each, taking the smallest and checking it against a threshold; selectively give a failure notification.
- 10 (storage medium) and 19 (system): the same operations.

**Row 31, US9448908B2** (paraphrase). Independent claims 1 and 14.

- 1 (method of recording a session): obtain screenshots of an application's screens and transition
  information (both screenshots and the interaction) for two transitions; include them in a model; receive
  screenshots and events for a session; for at least two received screenshots, match each to a model
  screenshot, determine the difference, and produce a recorded session storing the difference and a reference
  to the model screenshot.
- 14 (storage medium): the same steps.

**Row 36, US12165384B2** (paraphrase; the grant of row 32). Independent claims 1 and 13.

- 1 (method): capture images of a web application's view on a first and on a second testing platform; prepare
  both by converting to greyscale or to an HSV representation; compare them with a structural similarity index
  measure that involves finding local features, generating a descriptor for each and comparing corresponding
  descriptors; decide they show a common view when the measure falls within a predetermined range; highlight
  visually differing regions; send a notification with both highlighted images.
- 13 (system): the same steps.

**Row 33, CN109885480B** (paraphrase in English of Chinese claims). Claims 1 (method), 6 (device) and 7
(storage medium, referring to claims 1 to 5).

- 1: save: record a click path through an Android app on test equipment, capture baseline screenshots, build a
  test script and upload both to a per-device location on a test server; download: generate an ADB batch script
  and push app and script to many devices at a set time; run: install, run the script, save and package
  screenshots; judge: upload them, match each to its baseline and flag those whose similarity is below a preset
  threshold.
- 6: storage, download, installation and judging modules doing the same.
- 7: a medium whose instructions carry out claims 1 to 5.

## Search log

All on 2026-12-31, in two sessions: the first drafted the note, when Google Patents refused every request;
the second read the statuses. "ext" is extended mode; "GP" is restricted to patents.google.com, "GP+" also allows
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

Refused or failed in the first session:

- Google Patents: every request, as above.
- `patents.justia.com` (two inventor pages, the Applitools assignee page), `freepatentsonline.com`,
  `uspto.report`: HTTP 403.
- USPTO `image-ppubs` PDF of US8532396: scanned images, unreadable. PDFs of the SSIM, MS-SSIM and Toet
  papers: compressed, and no PDF renderer on the machine (`pdftoppm` missing).
- Crossref 10.1109/ACSSC.2003.1292216, 10.1109/97.995823, 10.1080/10867651.2004.10504900: HTTP 429.

## Open uncertainties

- **For a person:**
  - Rows 24, 25, 35, 47 and 64 have no Status: ceased, withdrawn or pending. Row 64 (Kyocera, Japan) is still
    pending.
  - Rows 26, 39, 57, 70 and 72 are marked lapsed from a fee event while the page also shows a later expiration
    date. The row 39 lapse (effective 2026-02-25 on the page) is recent; whether it can still be revived was
    not checked.
  - Rows 32 and 21 are application publications marked In force because their pages show "Active".
- **Claims.** Read through a fetch tool that mostly paraphrases. Exact text must be read before any claim is
  compared with the design. Claims of lapsed, abandoned and blank rows are mostly not recorded.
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
- **Assumed:** the design is a developer-only tool; this changes nothing in what the patents claim, and no
  view is taken on whether such use matters legally.
