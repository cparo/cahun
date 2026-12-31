# Patent status of SSIM and MS-SSIM for comparing rendered output

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

> **No status was read.** Google Patents redirected every page request in this session to its anti-bot
> page. All 35 candidates below need a person to read their status. No claims were read from a patent's
> own text, so there is no claim analysis.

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

| Element | What the search shows | Confidence |
|---|---|---|
| M1, SSIM | No patent by the method's authors on the index itself found. Later ÉTS, SSIMWAVE and Dolby patents build on SSIM | Low: no status or claim text read |
| M2, MS-SSIM | No patent on the method itself found. ÉTS wavelet-domain patents and Alibaba's application are the nearest titles | Low: same |
| M3, per-channel color | Dolby patents touch SSIM on color content. Per-channel quality indexes with weights were published in 2002 and 2003 | Low: thin search |
| M4, weighted mean 4:1:1 | No patent found that claims these weights | Low: thin search |
| M5, test use and thresholds | Several patents on rendering or screenshot tests. None seen that combines MS-SSIM with a raisable threshold | Low: unfinished |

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

Every Status is blank because the lookup failed. **R** in Checked means: "fetch refused: Google Patents
redirected `/patent/<number>/en` to its anti-bot page, agent, 2026-12-31; not followed".

Dates come from search results and third-party pages (mostly `eureka.patsnap.com`), not from the patent
office. "Est. term end" is 20 years from the date shown, without term adjustment. Nothing is shown as ended
or in force on the strength of it.

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 1 | US8326046B2, structural similarity in the wavelet domain | ÉTS | 2009-02-11 / 2009-07-09 | 2029-07-09 | M1, M2 | [link](https://patents.google.com/patent/US8326046B2/en) | | R |
| 2 | US8515182B2, quality measure by multi-level decomposition (continuation-in-part of row 1) | ÉTS | 2009-02-11 / 2010-10-17 | 2029-07-09 (from row 1) | M1, M2 | [link](https://patents.google.com/patent/US8515182B2/en) | | R |
| 3 | US8515181B2, variable number of decompositions | ÉTS | 2009-02-11 / not read | 2029-07-09 (from row 1) | M1, M2 | [link](https://patents.google.com/patent/US8515181B2/en) | | R |
| 4 | US8532396B2, structural similarity between images | ÉTS | 2009-02-11 / 2012-12-03 | 2029-07 to 2032-12 (chain not read) | M1, M2 | [link](https://patents.google.com/patent/US8532396B2/en) | | R |
| 5 | US8660363B2, variable number of decompositions | ÉTS | 2010-02-12 / 2013-07-09 | 2029-07 to 2033-07 (chain not read) | M1, M2 | [link](https://patents.google.com/patent/US8660363B2/en) | | R |
| 6 | US8660364B2, quality measure by multi-level decomposition | ÉTS | 2010-02-12 / 2013-07-09 | 2029-07 to 2033-07 (chain not read) | M1, M2 | [link](https://patents.google.com/patent/US8660364B2/en) | | R |
| 7 | US9615085B2, SSIM rate-distortion optimization for video coding | SSIMWAVE, now IMAX | 2011-06-14 / not read | about 2032 | M1, M3 (weighted color SSIM in the text) | [link](https://patents.google.com/patent/US9615085B2/en) | | R |
| 8 | US10021383B2, SSIM-based perceptual video coding | SSIMWAVE, now IMAX | 2011-06-01 / not read | about 2032 | M1 | [link](https://patents.google.com/patent/US10021383B2/en) | | R |
| 9 | CA2837755C, SSIM-based video coding | SSIMWAVE, now IMAX | 2011-08-15 / 2012-05-29 | 2032-05-29 | M1 | [link](https://patents.google.com/patent/CA2837755C/en) | | R |
| 10 | CN103918262B, SSIM rate-distortion optimization | not read | not read | not read | M1 | [link](https://patents.google.com/patent/CN103918262B/en) | | R |
| 11 | CN103918271B, SSIM-based video coding | not read | not read | not read | M1 | [link](https://patents.google.com/patent/CN103918271B/en) | | R |
| 12 | US10165281B2, objective perceptual video quality assessment | SSIMWAVE | 2013-09-06 / not read | about 2034 | M1, M2 | [link](https://patents.google.com/patent/US10165281B2/en) | | R |
| 13 | CN105981384B, same title as row 12 | not read | not read | about 2034 (if family of row 12) | M1, M2 | [link](https://patents.google.com/patent/CN105981384B/en) | | R |
| 14 | CA2958720C, same title as row 12 | not read | not read | about 2034 (if family of row 12) | M1, M2 | [link](https://patents.google.com/patent/CA2958720C/en) | | R |
| 15 | US8760578B2, quality assessment of HDR and wide gamut images (description uses SSIM per channel) | Dolby | 2010-04-19 / 2011-04-19 | 2031-04-19 | M1, M3 | [link](https://patents.google.com/patent/US8760578B2/en) | | R |
| 16 | US8743291B2, same area, scaled brightness and color differences | Dolby | 2011-04-12 / not read | about 2032 | M3 | [link](https://patents.google.com/patent/US8743291B2/en) | | R |
| 17 | US11776099B2, image quality metric for HDR | Dolby | not read / 2021-06-10 | 2041-06-10 or earlier | M3 | [link](https://patents.google.com/patent/US11776099B2/en) | | R |
| 18 | US8340415B2, multi-resolution pyramids built with a structural similarity step | Microsoft | not read / 2010-04-05 | 2030-04-05 | M1, M2 | [link](https://patents.google.com/patent/US8340415B2/en) | | R |
| 19 | US10325346B2, downscaling by optimizing a perceptual similarity | ETH Zurich | 2015-07-24 / 2016-07-25 | 2036-07-25 | M1 | [link](https://patents.google.com/patent/US10325346B2/en) | | R |
| 20 | US10699396B2, saliency-weighted video quality (SSIM as the base metric) | Disney | not read / 2018-02-01 | 2038-02-01 or earlier | M1 | [link](https://patents.google.com/patent/US10699396B2/en) | | R |
| 21 | US20210329256A1, optimizing SSIM and MS-SSIM in video coding (application) | Alibaba | 2020-04-18 / 2021-04-16 | 2041-04-16 if granted | M1, M2 | [link](https://patents.google.com/patent/US20210329256A1/en) | | R |
| 22 | CN101853504B, quality evaluation by visual characteristics and SSIM | Xiamen University | not read | not read | M1 | [link](https://patents.google.com/patent/CN101853504B/en) | | R |
| 23 | CN102421007A, weighted multi-scale structural similarity | Zhejiang University | not read | not read | M2 | [link](https://patents.google.com/patent/CN102421007A/en) | | R |
| 24 | CN104346810A, assessment by quality class, using MS-SSIM | Shanghai Jiao Tong University | not read | not read | M2 | [link](https://patents.google.com/patent/CN104346810A/en) | | R |
| 25 | CN102982535A, stereo quality from PSNR and per-channel weighted SSIM | Tianjin University | not read | not read | M1, M3, M4 | [link](https://patents.google.com/patent/CN102982535A/en) | | R |
| 26 | US8379027B2, rendering engine test system (reference image, differences recorded) | Red Hat | not read / 2007-06-20 | 2027-06-20 | M5 | [link](https://patents.google.com/patent/US8379027B2/en) | | R |
| 27 | US8063908B1, validating a graphics processor against reference images | Nvidia | not read / 2007-11-08 | 2027-11-08 | M5 | [link](https://patents.google.com/patent/US8063908B1/en) | | R |
| 28 | US9009669B2, visual user interface validator (expected against test image) | Salesforce | 2010-05-07 / 2010-12-15 | 2030-12-15 | M5 | [link](https://patents.google.com/patent/US9009669B2/en) | | R |
| 29 | US8971642B2, testing the rendering of visual content | Google | not read / 2012-04-26 | 2032-04-26 | M5 | [link](https://patents.google.com/patent/US8971642B2/en) | | R |
| 30 | US8682083B2, webpage regression testing by screenshot comparison | Liberty Peak Ventures (as listed) | not read | not read | M5 | [link](https://patents.google.com/patent/US8682083B2/en) | | R |
| 31 | US9448908B2, "model based session management": received screenshots compared with a model's | Applitools | not read / 2012-09-10 (by match, see below) | about 2032 | M5 | [link](https://patents.google.com/patent/US9448908B2/en) | | R |
| 32 | US20230377309A1, cross-browser UI testing with SSIM and a range (application) | FMR | not read / 2022-05-17 | 2042-05-17 if granted | M1, M5 | [link](https://patents.google.com/patent/US20230377309A1/en) | | R |
| 33 | CN109885480B, interface tests against baseline screenshots | Kingsoft (Zhuhai) | not read | not read | M5 | [link](https://patents.google.com/patent/CN109885480B/en) | | R |
| 34 | US20080091365A1, image verification with tiered tolerance (application) | Microsoft | not read / 2006-10-11 | 2026-10-11 (passed), unless a grant has adjustment | M5 | [link](https://patents.google.com/patent/US20080091365A1/en) | | R |
| 35 | WO2017165071A1, visual regression analysis (PCT application, not a patent) | Microsoft | 2016-03-22 / 2017-02-24 | national grants only, about 2037 | M5 | [link](https://patents.google.com/patent/WO2017165071A1/en) | | R |

Row 31: a [search result](https://patents.justia.com/assignee/applitools-ltd) described an Applitools grant
filed 2012-09-10 and issued 2016-09-20 that matches screenshots by a difference image. The issue date is
that of [US9448908](https://eureka.patsnap.com/patent-US9448908B2). The match is this note's inference.

Sources for dates: rows 1 to 6 from `https://eureka.patsnap.com/patent-<number>` (row 2's page names row 1
as its parent, filed 2009-07-09; row 2's own filing date is from a search summary of a Google Patents
family table); rows 7 to 9, 15 to 21, 26 to 29, 31, 32, 34 and 35 from the same site's page for the number;
row 12's priority date from a search summary. Rows 10, 11, 13 and 14 are from
[Wang's publication list](https://ece.uwaterloo.ca/~z70wang/publications.htm); rows 22 to 25, 30 and 33 take
assignees from `eureka.patsnap.com`, which showed no filing date for them.

Expired by term (20 years from filing is past), listed for completeness and needing no check:

- [US 5,974,159](https://eureka.patsnap.com/patent-US5974159A), filed 1997-03-28: visibility of differences
  between two image sequences (a perceptual metric, not SSIM).
- [US 6,137,904](https://eureka.patsnap.com/patent-US6137904A), filed 1998-04-03: the same subject.

Any US patent filed before 2006-12-31 has passed 20 years from filing, before any term adjustment.

Seen and left out, judged from titles, abstracts or search summaries only:

- Use SSIM only as one number inside another process: US10313679B2 and US10091507B2 (encoder settings),
  US8908984B2 (recompression), US11599983B2 (catalogue images), US12101458B2 (codec performance).
- Not SSIM: [US 7,170,933](https://eureka.patsnap.com/patent-US7170933B2) (Wang a co-inventor,
  no-reference quality from the bitstream), CN104318577A (phase spectrum and gradient similarity).
- Testing, with no image metric in the abstract: CN104536888A (game test scheduling; its description
  mentions SSIM).
- Titles only, from Wang's list: US11736699B2 and other SSIMWAVE streaming, banding, blocking and latency
  patents.
- Testing applications not followed: US20110231823A1, US20150082280A1, US20140189491A1, US20140189576A1
  (Applitools, shown as abandoned in a search summary), US20180267885A1, US20180349252A1.
- Other forms of rows above: WO2010091494A1, WO2011097697A1, US20110038548A1, CA2783879C, CN102754126B,
  EP2534639A4, JP5510688B2, KR101664913B1 (ÉTS); WO2012171113A1, WO2012162806A1, EP2716048A1,
  WO2015031982A1 (SSIMWAVE); US20170154415A1, US20180158184A1 (Disney); CN102845071B (Dolby);
  WO2021211978A1 (Alibaba).

## Claim analysis

No candidate is marked **In force**, because no status could be read. No claim was read from a patent's own
text, so nothing is matched or ruled out. Two hints from search summaries, unverified:

- Row 6: claim 1 is said to apply an N-level decomposition to both images and combine an approximation-based
  score with an edge-based one, with SSIM as one possible metric.
- Row 7: the claims are said to concern a reduced-reference SSIM model and quantization adjustment in video
  coding.

Whoever reads statuses should then read the independent claims of rows 1 to 6 (closest to M1 and M2), 15 to
17 (color) and 26 to 33 (testing).

## Search log

All on 2026-12-31. "ext" is extended mode; "GP" is restricted to patents.google.com, "GP+" also allows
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

**Pages loaded:** the Waterloo pages (`publications.htm`, `ssim`, `msssim`, `uqi`, `icip02`, `icip02b`,
`vssim`), the NYU and LIVE SSIM pages, LIVE's research index, `ssim_index.m`, FFmpeg `vf_ssim.c` and its
commit history, TensorFlow `image_ops_impl.py`, the dssim repository page, the pdiff page, the Oklab post,
Crossref records, pytorch-msssim issue 7, and `eureka.patsnap.com` pages for the numbers cited above.

**Status fetches.** `https://patents.google.com/patent/<number>/en`, one for each of rows 1 to 35: all
refused (302 to `google.com/sorry`), not followed. Rows 1, 4, 7 and 2 were tried at intervals through the
session, then the rest near its end.

Refused or failed:

- Google Patents: every request, as above.
- `patents.justia.com` (two inventor pages, the Applitools assignee page), `freepatentsonline.com`,
  `uspto.report`: HTTP 403.
- USPTO `image-ppubs` PDF of US8532396: scanned images, unreadable. PDFs of the SSIM, MS-SSIM and Toet
  papers: compressed, and no PDF renderer on the machine (`pdftoppm` missing).
- Crossref 10.1109/ACSSC.2003.1292216, 10.1109/97.995823, 10.1080/10867651.2004.10504900: HTTP 429.

## Open uncertainties

- **Every status.** A person must read rows 1 to 35.
- **Claims.** None read from a source that owns them.
- **Authors' patents.** No search of an official inventor index (USPTO, Espacenet) for Wang, Bovik, Sheikh or
  Simoncelli was possible. Biographies seen in a search summary say Bovik holds two US patents, which were
  not identified. Simoncelli's patents were not listed.
- **Institutions.** University of Texas, NYU and Waterloo were searched only through web search. Their
  licensing offices' listings were not searched or contacted.
- **M1 and M2:** not covered. New numbers were still appearing (ÉTS, Dolby), and no citation list could be
  followed. Start from rows 1, 7 and 12.
- **M3:** not covered. No patent search for an offset on signed color channels or for clamping negative
  scores. Color searches were few.
- **M4:** not covered. No patent found on 4:1:1 weights in searches with that wording.
- **M5:** unfinished. Screenshot and rendering test patents are many. Only two queries named Apple, Adobe or
  Microsoft together. No search by assignee for Apple, Adobe, Netflix or Google, and applications were not
  followed to grants.
- **Not searched:** Espacenet, USPTO full text, J-PlatPat, CNIPA, KIPRIS, CPC classes (G06T 7/0002,
  G06T 2207/30168, H04N 17/004, G06F 11/36). One Japanese, Korean or German search would be new ground.
- **Family members** listed under "Seen and left out" were not given rows or status checks.
- **Prior art:** no paper read in full. The ICIP 2002 and Toet weightings rest on search summaries.
- **Assumed:** the design is a developer-only tool; this changes nothing in what the patents claim, and no
  view is taken on whether such use matters legally.
