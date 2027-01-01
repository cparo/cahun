# Patent status of the chosen noise reduction design

Research note, 2026-12-28. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

It narrows the [earlier comparison](x-trans-noise-reduction-patents.md) ("the earlier note"; its rows
are "earlier row N") to the one design chosen in ADR-0041.

> **Outcome.** The design was then changed so that D4 uses the pixel's own value, v(p) = a max(0, x(p)) + b, the first
> row of [Changes that would remove the question](#changes-that-would-remove-the-question). That leaves E18 as the
> only unclear patent. The sections below describe the design as it was before the change. The decision is in
> [ADR-0042](../adrs/0042-cahun-may-include-same-color-noise-reduction-with.md). Three more patents were found later, in
> the [hot pixel note](hot-pixel-patents.md) (C2, C13 and C72), and [ADR-0101](../adrs/0101-noise-reduction-stays-approved-with-noise-measured.md)
> changed D3 and D5 for them.

## Planned design

Software on a desktop computer reduces the noise of one still photo's X-Trans sensor values: a mosaic
with one color (red, green or blue) per pixel, in a 6x6 pattern. Mosaic in, mosaic out.

- **D1. Position.** After the black level is subtracted, before white balance and demosaicing. Negative
  values are kept.
- **D2. Noise model.** Variance = a x + b for signal x, with one a and one b for the whole photo and all
  colors.
- **D3. Measuring a and b from the photo itself.** In each solid 2x2 block of green pixels, d = (p00 -
  p01 - p10 + p11)/2. Over each 48x48 pixel area without near-clipped values: the mean of d^2 (the
  variance) and the mean green signal. Areas are binned by brightness, in half stops. Each bin gives one
  point: the variance at the lowest tenth, times a fixed correction. A weighted least squares line through
  the points gives a and b, neither below 0.
- **D4. Noise level at a pixel.** m(p) = the Gaussian-weighted mean of the values of **p's own color only**
  within 3 pixels of p, p included. Then v(p) = a max(0, m(p)) + b. No mean of another color is computed
  at p.
- **D5. The average.** output(p) = the weighted mean of x(p), with weight 1, and every x(q) of the same
  color within 5 pixels. The weight of q is g(distance) exp(-(x(q) - x(p))^2 / (s^2 v(p))), with g a
  Gaussian. Weights fall smoothly; the prototype cuts them to 0 where the exponent passes 8, by which
  point they are below 0.0004.
- **D6. Neighbors.** A fixed table of offsets for each of the 36 positions in the pattern.
- **D7. Amount.** One user number q from 0 to 1 gives s = 2.5 q, the same for the whole photo. At 0 the
  step is skipped. The result is not blended with the original, and no noise is added back.

Not in the design: comparing patches, wavelets, block matching, a second pass, a pass for color blotches,
edge detection, a guide from other colors, dead pixel repair, sharpening, a table of noise by ISO,
several frames, learned models, camera hardware.

## Summary

**No in-force patent read here plainly reads on the design. Three are unclear: E16 (Micron), E18 (Samsung) and
N1 (Olympus).** All three turn on D4, the smoothed signal that sets the noise level, and on the text each leans
toward not reading. Using the pixel's own value in D4 would take E16 and N1 out, at a cost in quality. E18's
broad reading would remain, since it would catch any same-color average.

The other 17 in-force rows here, and the earlier note's 34 others, do not read. The search was not finished, so
this clears nothing.

| Element | Verdict on the rows read | Confidence |
|---|---|---|
| D1, position | Does not read. Closest: S2, S3 | Low: thin search |
| D2, noise model | Does not read by itself | Medium |
| D3, measured from the photo | Does not read. Closest: earlier rows 23, 26, 27 | Medium |
| D4, noise level at a pixel | **Unclear:** E16, E18, N1 | Medium |
| D5, the average | Does not read by itself; **Unclear** with D4 (E16, N1) and under E18's broad reading. Closest others: S1, C3, C9, earlier row 13 | Medium |
| D6, offset table | Does not read; no row found touches it | Low: three searches |
| D7, amount | Does not read. Closest: earlier row 36 | Low: thin search |

S5 was judged without its text, and C8 from its application.

## The status of EP 2174289 (DxO)

**Lapsed in every designated country, for unpaid fees or a missing translation.** "Not-in-force" on
[Google Patents](https://patents.google.com/patent/EP2174289B1/en) has no Status value in the skill, but the
legal events on the same page give one lapse (code PG25) for each of the 34 designated states. The last three:

- France: unpaid fees, from 2019-08-31. United Kingdom: unpaid fees, from 2019-08-07.
- Germany: fees paid to 2024-08, then lapsed from 2026-03-03 (code R119, and PG25 published 2026-07-11).

The family is also "Expired - Fee Related" there: [US 8,559,744](https://patents.google.com/patent/US8559744B2/en),
[FR 2919943](https://patents.google.com/patent/FR2919943B1/en), JP 5065490 and CN 101821772. The Korean application is
"Withdrawn".

Not confirmed: the European Patent Register refused the automated request (HTTP 403). Whether the German
lapse, under a year old, can still be reversed was not looked up. In any case its claims add processed noise
back after a step such as demosaicing (earlier row 37), and the design adds no noise back (D7).

## Prior art

Beyond the [earlier note](x-trans-noise-reduction-patents.md#prior-art). Dates only: whether any of this affects
a patent's validity is a legal question.

**The closest single source, nearly the whole design.** Kodak,
[US 6,625,325](https://patents.google.com/patent/US6625325B2/en), priority 1998-12-16, published 2002-09-12
as US 2002/0126892, now "Expired - Lifetime". Read in full text:

| Design | Kodak 1998 |
|---|---|
| D1, before demosaicing | Cleans the "sparsely populated color digital image provided by a color filter array", then interpolates |
| D5, own color only, weighted by the difference | "a variably weighted noise cleaning kernel for each color"; the contribution "depends on an absolute value of a difference between kernel pixels values and a pixel value of the pixel to be cleaned" (claim 2) |
| D2 and D4, noise follows the signal | "each pixel has a corresponding noise threshold that is a function of the pixel value" (claim 4) |
| D3, measured from the photo | "the noise threshold is calculated by analyzing the pixel values of the sparsely populated color digital image" (claim 5) |
| D7, strength as a multiple of the noise | Twice the noise standard deviation, and "factors ranging from 0.7 to 3.0 have also been shown to yield good results" |

Not in it: the smoothed m(p) as the signal (it uses the pixel's own value), smooth Gaussian weights (it uses
in or out), the X-Trans layout, a user control, and D3's own steps.

**Element by element**

- **D2 (variance against signal).** G. E. Healey and R. Kondepudy, "Radiometric CCD camera
  calibration and noise estimation", IEEE TPAMI, [1994](https://doi.org/10.1109/34.276126)
  (title, authors, year from [Crossref](https://api.crossref.org/works/10.1109/34.276126); the text
  was not read, so whether it states the a x + b form is not verified).
- **D2 and D4 (noise level from a local average, per color).** Olympus,
  [US 7,570,287](https://patents.google.com/patent/US7570287B2/en), priority 2002-08-06, published as
  US20040027469A1 on 2004-02-12. The description of its divisional
  [US 8,169,509](https://patents.google.com/patent/US8169509B2/en) (the one read) separates R, G1,
  G2 and B, takes the average over a local region as "the signal value level of the pixel of
  interest", and computes the noise amount from a model N = A L^B + C (the case B = 1 is a line in
  L; N is an amount, not stated here to be a variance). The average is a plain one, not a Gaussian
  one.
- **D3 (noise from one image).** C. Liu, W. T. Freeman, R. Szeliski, S. B. Kang, "Noise Estimation
  from a Single Image", CVPR [2006](https://doi.org/10.1109/CVPR.2006.207): noise level against
  brightness from one image (not read; method known here from a search summary of the authors' later
  journal version).
- **D3 (lowest block spread).** Samsung, [US 7,317,842](https://patents.google.com/patent/US7317842B2/en),
  filed 2003-10-30, published 2005-05-05: global noise from the block with the smallest standard
  deviation, with a saturation check. Agfa,
  [US 5,461,655](https://patents.google.com/patent/US5461655A/en), filed 1993-06-11: noise level
  from a histogram of local variances (from a search summary).
- **D3 (d = diagonal difference).** D. Donoho and I. Johnstone, "Ideal spatial adaptation by wavelet
  shrinkage", Biometrika, [1994](https://doi.org/10.1093/biomet/81.3.425): noise estimated from the
  finest-scale wavelet details by their median absolute value (attribution from a search summary; not
  read). Not on a color mosaic.
- **D4 (local statistics with signal-dependent noise).** J.-S. Lee, "Digital image enhancement and
  noise filtering by use of local statistics", IEEE TPAMI,
  [1980](https://doi.org/10.1109/TPAMI.1980.4766994); D. Kuan, A. Sawchuk, T. Strand, P. Chavel,
  "Adaptive noise smoothing filter for images with signal-dependent noise", IEEE TPAMI,
  [1985](https://doi.org/10.1109/TPAMI.1985.4767641). Titles, authors and years from Crossref only.
- **Not found:** d from solid 2x2 same-color blocks of an X-Trans mosaic; a low quantile of area
  variances per half-stop bin with a fixed correction, followed by a weighted line fit.

Range-weighted average with a threshold that follows the signal, before 2006-08-30:

- **US 6,681,054 B1** (Kodak), published [2004-01-20](https://patents.google.com/patent/US6681054B1/en),
  filed 2000-05-01. Its sigma-filter alternative takes the threshold from a table of noise standard
  deviations indexed by the pixel of interest's value, per color channel. Weights are 1 or 0. No color
  filter array or raw data was seen in the part read (it says "mosaic (non rectilinear) arrays"; the last
  14,874 characters were not read).
- **US 2005/0152612 A1** (later [US 7,428,332](https://patents.google.com/patent/US7428332B2/en), Kodak),
  published 2005-07-14, filed 2004-01-14. Sigma filter with a threshold of twice the expected noise, from a
  signal-dependent table: "Since many imaging devices exhibit a signal dependent noise magnitude, a table
  of noise threshold values can be used". Applied to RGB images; no mosaic data mentioned. Its claims are
  about color-space handling.
- **C. Liu, W. Freeman, R. Szeliski, S. B. Kang**, "Noise estimation from a single image", CVPR 2006
  ([doi](https://doi.org/10.1109/CVPR.2006.207); [project page](http://people.csail.mit.edu/celiu/denoise/estnoise/)).
  A bilateral filter adapted by a noise level function of intensity. The
  [Crossref record](https://api.crossref.org/works/10.1109/CVPR.2006.207) gives no issue date; it was
  created 2006-07-10. The paper was NOT read, so the rule that sets the range width is unconfirmed.
- **US 2003/0048368 A1** (STMicroelectronics; the application of US 7,369,165, listed as expired in the
  earlier note), published [2003-03-13](https://patents.google.com/patent/US20030048368A1/en), priority
  2001-08-31. Same-color Bayer filtering with weights that fall from 1 to 0 between two thresholds on the
  difference; the thresholds follow an estimated noise level and a brightness-dependent visual term, not a
  sensor noise model. This combines a same-color mosaic average with a threshold that varies with signal.
  Japanese family member [JP2003153290A](https://patents.google.com/patent/JP2003153290A/en).


- **D5, bilateral weights on mosaic data:** HP, [US 6,816,197](https://patents.google.com/patent/US6816197B2/en),
  filed 2001-03-21, granted 2004-11-09: bilateral filtering inside demosaicing (not denoising before it).
- **D7:** [US 5,708,693](https://patents.google.com/patent/US5708693) multiplies the expected noise standard
  deviation by an external factor (medical X-ray; seen only as a search summary, date not read).
  [US 7,551,799](https://patents.google.com/patent/US7551799B2/en), filed 2005-05-13, published 2009-06-23:
  a user-set threshold as the degree of smoothing, with Bayer examples (later than 2006-08-30 by publication).
- **D1, negative values:** no early public source found.
- **D6, 6x6 offset table:** nothing earlier than the darktable X-Trans code (2014) already in the note.

## Candidates

Only patents that are new since the earlier note, or whose verdict there was open. "agent" means
"agent (Google Patents), 2026-12-28".

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| E16 | US8160381B2, noise threshold from a noise model (earlier row 16) | Micron | 2006-08-30 | 2029-12-15 | D4, D5 | [link](https://patents.google.com/patent/US8160381B2/en) | **In force** | agent |
| E18 | US12225330B2, local averages color by color (earlier row 18) | Samsung | 2021-04-29 / 2023-12-21 | 2041-11-19 | D4 | [link](https://patents.google.com/patent/US12225330B2/en) | **In force** | agent |
| E37 | EP2174289B1, see above (earlier row 37) | DxO, then Lens Correction Technologies | 2007-08-07 / 2008-08-07 | 2028-08-07 | none | [link](https://patents.google.com/patent/EP2174289B1/en) | **Lapsed (fees)** | agent, from the legal events |
| N1 | US8184181B2, first noise reduction of a target pixel, noise amount estimated from that result, second noise reduction using both | Olympus | 2006-11-10 / 2009-05-11 | 2028-12-22 | D4 (with D5) | [link](https://patents.google.com/patent/US8184181B2/en) | **In force** | agent |
| N2 | US8090216B2, noise level per brightness level from flat blocks, order-statistic choice; claims need DCT coefficients | Aptina | 2008-04-16 | 2030-11-03 | D3 | [link](https://patents.google.com/patent/US8090216B2/en) | **Lapsed (fees)** | agent |
| N3 | US8238687B1, local noise variation values used with local contrast enhancement | HP | 2008-01-09 / 2008-09-23 | 2031-06-08 | D3 (weakly) | [link](https://patents.google.com/patent/US8238687B1/en) | **Lapsed (fees)** | agent |
| N4 | CN102609914B, signal-dependent noise curve from smooth blocks of a CFA image, mean and variance per gray level, sparse reconstruction | Tianjin University | 2012-01-17 | 2032-01-17 | D2, D3 | [link](https://patents.google.com/patent/CN102609914B/en) | **Lapsed (fees)** | agent |
| N5 | CN103971343A, per-pixel noise threshold from a slope and intercept on the pixel value, per color plane, similarity-weighted average | Zhejiang Uniview | not seen (published 2014-08-06) | not seen | D2, D4 | [link](https://patents.google.com/patent/CN103971343A/en) | | status ambiguous: page summary says deemed withdrawn after publication, which maps to no listed Status value; filing date not read (retry refused) |
| S1 | US9088740B2, CFA raw: same-color neighbors within a noise threshold, split at the largest value jump, median or mean, before color interpolation | Himax Imaging | 2013-06-21 | 2034-01-10 | D1, D5 | [link](https://patents.google.com/patent/US9088740B2/en) | **In force** | agent |
| S2 | US9686448B2, black level with negative values: remove pedestal, clip, offset, display | Apple | 2015-06-22 / 2015-08-26 | 2035-08-26 | D1 | [link](https://patents.google.com/patent/US9686448B2/en) | **In force** | agent |
| S3 | US8102444B2, noise reduction on data that keeps the black level, black correction afterwards | Zoran, now listed as Qualcomm and CSR | 2008-09-11 / 2009-09-04 | 2030-08-06 | D1 | [link](https://patents.google.com/patent/US8102444B2/en) | **In force** | agent |
| S4 | US11403736B2, average of pixels inside a value section chosen from two areas (no CFA seen) | Canon | 2017-08-30 / 2018-08-01 | 2038-12-30 | D5 | [link](https://patents.google.com/patent/US11403736B2/en) | **In force** | agent |
| S5 | JP5761979B2, mean of target and a set-position neighbor, blended back by an edge amount | Hoya | 2010-12-10 | 2030-12-10 | D5 | [link](https://patents.google.com/patent/JP5761979B2/en) | **In force** | agent |
| S6 | US8165420B2, weights from absolute differences to per-region representative values (runs on luminance and color difference) | Sanyo, now Xacti | 2006-12-26 / 2007-12-19 | 2031-02-21 | D5 | [link](https://patents.google.com/patent/US8165420B2/en) | **Lapsed (fees)** | agent |
| C1 | US11889242B2, parent of earlier row 18: local averages color by color, then offset values | Samsung | 2021-04-29 / 2021-11-19 | 2042-07-14 | D4 | [link](https://patents.google.com/patent/US11889242B2/en) | **In force** | agent |
| C2 | KR102974348B1, Korean member of the same family | Samsung | 2021-04-29 | 2041-04-29 | D4 | [link](https://patents.google.com/patent/KR102974348B1/en) | **In force** | agent |
| C3 | US8879841B2, weighted average of same-color-component pixels, strength set by type of surroundings | Fotonation, now Adeia | 2011-03-01 | 2033-07-14 | D5 | [link](https://patents.google.com/patent/US8879841B2/en) | **In force** | agent |
| C4 | US9892517B2, sensor noise profile used on raw data for feature extraction | Apical, now ARM | 2014-12-19 | 2035-12-18 | D2, D4 | [link](https://patents.google.com/patent/US9892517B2/en) | **In force** | agent |
| C5 | US9094565B2, impulse noise removal on Bayer data with an adaptive median | Analog Devices | 2012-03-28 | 2032-12-30 | D1 | [link](https://patents.google.com/patent/US9094565B2/en) | **In force** | agent |
| C6 | US9251569B2, patch-distance averaging through integral images | Adobe | 2013-09-10 | 2033-09-10 | D5 | [link](https://patents.google.com/patent/US9251569B2/en) | **In force** | agent |
| C7 | CN105144232B, block shrinkage learned from noisy and clean images | Spreadtrum | 2014-03-25 | 2034-03-25 | D5 | [link](https://patents.google.com/patent/CN105144232B/en) | **In force** | agent |
| C8 | CN111784603B (read as CN111784603A), raw denoising with a brightness guide image | Allwinner | 2020-06-29 | 2040-06-29 | D5 | [link](https://patents.google.com/patent/CN111784603A/en) | **In force** | agent |
| C9 | US7756355B2, average of neighbors, gated by the spread of values | Aptina | 2006-05-05 | 2029-05-13 | D5 | [link](https://patents.google.com/patent/US7756355B2/en) | **In force** | agent |
| C10 | US9031353B2, filter chosen by the variance of a block | Novatek | 2009-03-18 / 2009-08-19 | 2032-05-26 | D5 | [link](https://patents.google.com/patent/US9031353B2/en) | **In force** | agent |
| C11 | US8111299B2, demosaicing by luminance-chrominance differences | Seiko Epson, now 138 East LCD | 2008-08-15 | 2030-10-20 | D1 | [link](https://patents.google.com/patent/US8111299B2/en) | **In force** | agent |
| C12 | US8098964B2, demosaicing raw data on a GPU of a host computer | Microsoft | 2006-02-06 | 2029-03-29 | D1 | [link](https://patents.google.com/patent/US8098964B2/en) | **In force** | agent |
| C13 | US7652788B2, noise estimation, modeling and filtering with sensor parameters | Nokia (Foi and others) | 2006-06-23 / 2006-09-11 | 2028-07-19 | D2, D3, D4 | [link](https://patents.google.com/patent/US7652788B2/en) | **Lapsed (fees)** | agent |
| C14 | US9769399B2, fitting a model with sensor and photon shot noise | Yale | 2013-03-15 | 2034-04-15 | D2, D3 | [link](https://patents.google.com/patent/US9769399B2/en) | **Lapsed (fees)** | agent |
| C15 | US8655058B2, filter size by the number of non-edge pixels | Marvell | 2009-02-26 | 2032-10-26 | D5 | [link](https://patents.google.com/patent/US8655058B2/en) | **Lapsed (fees)** | agent |

Expired by term, needing no check:

- US 8,442,345 and US 8,391,629, Micron, divisionals of E16, "Expired - Lifetime" (end 2026-08-30).
- US 8,218,898, Micron, same-color average within a threshold, "Expired - Lifetime".
- US 6,625,325 and US 5,923,775, Kodak (above).
- [US 7,570,287](https://patents.google.com/patent/US7570287B2/en), Olympus, filed 2003-07-30,
  "Expired - Lifetime", end 2025-08-31: noise amount from signal level.
- [US 8,169,509](https://patents.google.com/patent/US8169509B2/en), Olympus divisional of the above,
  end 2024-12-14 (the page's status is "Expired - Fee Related").
- [US 7,317,842](https://patents.google.com/patent/US7317842B2/en), Samsung, filed 2003-10-30, end
  2025-09-16 (also lapsed for fees): smallest-block noise estimate.
- [US 5,461,655](https://patents.google.com/patent/US5461655A/en), Agfa, filed 1993-06-11, end
  2013-06-11.
- [US 6,681,054](https://patents.google.com/patent/US6681054B1/en), Kodak, filed 2000-05-01, end 2020-05-01
  (Google also shows Expired - Fee Related): sigma and probabilistic filters with a signal-dependent table.
- [US 6,816,197](https://patents.google.com/patent/US6816197B2/en), HP, filed 2001-03-21, end 2023-04-04:
  bilateral filtering on mosaic data in demosaicing.
- [US 7,428,332](https://patents.google.com/patent/US7428332B2/en), Kodak, filed 2004-01-14, adjusted end
  2025-12-06 (also Expired - Fee Related).
- [US 7,551,799](https://patents.google.com/patent/US7551799B2/en), Seiko Epson, filed 2005-05-13, adjusted
  end 2026-12-07 (also Expired - Fee Related): threshold-based pixel replacement, Bayer examples.
- [JP2003153290A](https://patents.google.com/patent/JP2003153290A/en), STMicroelectronics, filed 2002-09-02
  (Google shows "Pending"; 20 years from filing has passed).

Seen and left out:

- Not about this step, from their claims or titles: US8553110B2 (mean signal to noise ratio of a camera image),
  US9287316B2 (black pedestals per color), US9087382B2 (tone mapping), US8237823B2, US8180173B2, US7982503B2,
  CN116912132A (several frames, after conversion to RGB). Lapsed or abandoned: US8675982B2, US8254718B2,
  CN102663703B, CN103491280A, US20090066820A1, US20120200754A1, US20070133893A1, US20110085729A1,
  US20110085086A1, KR101665137B1, KR20080055091A.
- Video or several frames: US8488026B2 (Olympus, sibling of N1, claims a signal storing unit and prior
  frames; Active, end 2027-11-04, so worth a look if N1 is examined), US20140247365A1, US20170318233A1,
  CN116017172A, EP2808841A1, US8149336B2.
- Neural, learned or training-based: CN113850741A, WO2016035305A1, WO2014070489A1.
- Medical or X-ray: CN104240184A/B (GE), WO2012173205A1 (Toshiba), EP2631870A1, US8582916B2.
- Claims do not plausibly touch D2 to D4: US8019174B2 (Olympus, in force to 2028-12-29; claims weight
  vectors of several colors and recite no noise level, although the description estimates one),
  US8098308B2, US8768054B2, US8355064B2 (fixed-pattern noise), US9111339B1 (luma and chroma
  sub-bands), US9667842B2 (multi-band YCbCr; claims seen only as a summary), US9148593B2 /
  US20150054991A1, US9514514B2 (scaling), US11403736B2, US7324701B2, US8189952B2, US8885078B2,
  JP5887303B2, US8358869B2, US20090257672A1 (granted as US8031963, already set aside earlier),
  US20080002902A1 (abandoned), EP3563339B1 (grey-scale receptor method).
- Medical or video: US11704774B2 (Intuitive Surgical; its spatial filter runs on demosaiced luminance).
- Claims do not plausibly touch these elements (by summary): US8866944B2 and its continuation US9219893B2
  (white-pixel color correction), US7903900B2 (chrominance after conversion), US8824831B2 and US9148593B2
  (blend of two filtered outputs; lapsed), US20080043124A1 (abandoned, continuation of US7929798B2),
  EP2448242A1/B1 (tone curves; description clips negatives at zero).
- Applications of rows already in the earlier note: US20120237124A1 (row 20), US20080239094A1 (row 53).
- Already left out in the earlier note and seen again: US8054348, US8031963 (as US20090257672A1).
- WO2011010431A1 (raw compression), WO2015143624A1 (application of row 6), JP2012124857A (application of S5).

## Claim analysis

"Met" means that the words fit, nothing more. A program on a desktop computer is taken to meet "system",
"device", "processor" and "medium" claims. Prior art is listed by date only; whether it affects a patent's
validity is not judged. Quotes come from the saved texts named in the Search log.

### Patents that are unclear

**E16, US8160381B2 (Micron, priority 2006-08-30): Unclear on "threshold" and "luminance component", leaning
Does not read.** Claim 3:

| Element | Design |
|---|---|
| "receiving a target pixel signal and at least one neighboring pixel signal representing respective pixel signals in the captured image" | Met: x(p) and x(q). |
| "formulating a dynamic noise signal based at least in part on a value of the target pixel signal and pixel processing system noise" | Met: v(p), since m(p) includes p, and b does not depend on the signal. |
| "controlling a noise reduction operation using a noise adjustment signal", formed from the noise signal and both pixel signals | Met if D5's weight is that signal. |
| "subtractively combining the target pixel signal and the at least one neighboring pixel signal and forming the noise adjustment signal based on a relationship of the subtractive combination to the dynamic noise signal" | Met: x(q) - x(p), squared, over s^2 v(p). |
| "the dynamic noise signal is a threshold (T AP ) determined according to: T AP =Y pixel *k Npixel +Y surround *k Nsurround +T N0" | The formula fits: m(p) is w0 x(p) plus weighted neighbors, so v(p) has a target term, a surround term and b. **"Threshold": Unclear.** |
| "Y Pixel is a luminance component of the target pixel signal" (and the same for the neighbor) | **Unclear.** x(p) is one raw color value. |

- *Both* words must be read broadly for the claim to read.
- **Threshold, against:** v(p) is a variance that divides a squared difference, and the weights are smooth. The
  description's linear thresholds are compared with the plain difference (equations 3 to 9).
- **Threshold, for:** the prototype's cut compares the squared difference with 8 s^2 v(p). Equation 12 is a
  squared threshold compared with a squared difference, and is linear in the signal if its square term is 0. The
  claim's own words need only "a relationship", not a comparison.
- **Luminance, against:** Y comes from "demosaiced luminance information". "In an alternative embodiment Y pixel
  can be replaced by the pixel value itself" treats the pixel value as something other than Y. The embodiment
  on Bayer values uses other symbols (P PixelA , T edge ).
- **Luminance, for:** the raw signals are called "pixel brightness values", and the techniques "may also be
  applied to noise reduction filters that operate on raw data before demosaicing and rely on edge detection".
- The text supports the narrower reading of "luminance" better; "threshold" is closer.
- Claims 1, 4 and 6: Does not read. They need "aperture correction" (sharpening).
- Earlier prior art: Kodak US 2002/0126892 (2002-09-12), STMicroelectronics US 2003/0048368 (2003-03-13), Kodak
  US 6,681,054 (2004-01-20) and US 2005/0152612 (2005-07-14), Olympus US20040027469A1 (2004-02-12).

**E18, US12225330B2 (Samsung, priority 2021-04-29): Unclear on "color by color", leaning Does not read.**
Claim 18:

| Element | Design |
|---|---|
| "A device for reducing noise in an input image corresponding to a color filter array of an image sensor" | Met. |
| "a local window generator configured to set, as a local window [...], a target pixel and neighboring pixels adjacent to the target pixel, and provide color pixel values for the target pixel and each of the neighboring pixels included in the local window" | Met: the windows of D4 and D5. |
| "an average value generator configured to generate local color average values by averaging, color by color, the color pixel values" | **Unclear.** D4 makes one mean, of p's own color. |

- **For:** over the whole photo the same code makes red, green and blue means, and the claim does not say that one
  window gives every color. Claim 20 adds separate red, green and blue averages, so claim 18 is wider. Claim 19
  adds the use of the averages, so claim 18 needs none.
- **Against, and better supported:** one window is set around "a target pixel", and "the color pixel values" are
  that window's. Averaging those color by color gives several averages; D4 gives one. If one color were enough,
  "color by color" would add nothing. The description sets itself apart from "general denoising schemes" that
  "use the neighboring pixels corresponding to the same color as the target pixel".
- The broad reading would also catch D5 itself, a same-color weighted mean, whatever D4 does.
- Claims 1 and 13: Does not read. They need "offset color pixel values" (claim 13 also an edge detector).
- Earlier prior art: Kodak (2002-09-12), STMicroelectronics (2003-03-13), Olympus US20040027469A1 (2004-02-12) and
  the darktable X-Trans code (2014).

**N1, US8184181B2 (Olympus, priority 2006-11-10; all quotes OCR): Unclear on "adaptive" and on the second
"based upon", leaning Does not read.** Claim 1; claim 14 has the same steps on a recording medium:

| Element (OCR) | Design |
|---|---|
| "noise reduction processing on an image signal acquired from an image capturing unit" | Met. |
| "a local region extracting unit which extracts, from the image signal, a local region including a target pixel [...] and at least one neighboring pixel" | Met: D4's window. |
| "a first noise reducing unit which performs adaptive noise reduction processing on the target pixel within the" local region (the scan loses the last words) | **Unclear.** m(p) is a fixed Gaussian mean. |
| "a noise estimating unit which estimates the noise amount with respect to the target pixel based upon the target pixel value subjected to the noise reduction processing by the first noise reducing unit" | Met if m(p) meets the line above: v(p) comes from m(p). |
| "a second noise reducing unit which performs noise reduction processing on the target pixel based upon the target pixel value subjected to the noise reduction processing by the first noise reducing unit and the noise amount estimated by the noise estimating unit" | **Unclear.** D5 uses x(p), x(q) and v(p); m(p) enters only through v(p). |

- *Both* must be read broadly for the claim to read.
- **Adaptive, for:** m(p) is a smoothed value of p, and claim 2 allows weights from "at least one of a spatial
  correlation, a temporal correlation, and a pixel-value correlation"; distance weights are spatial.
- **Adaptive, against:** D4's weights never change with content, which leaves "adaptive" without meaning. The
  abstract says "edge-preserving adaptive noise reduction processing", and every embodiment follows the content.
- **Based upon, for:** v(p) depends on m(p), so D5 depends on it indirectly.
- **Based upon, against, and better supported:** the claim names two inputs, the processed value *and* the noise
  amount. In the embodiments of FIGS. 19 and 47 the processed value reaches the second unit separately.
- Earlier prior art: Kodak (2002-09-12), Olympus US20040027469A1 (2004-02-12); Liu and others (2006, not read).

### Changes that would remove the question

| Change | E16 | E18 | N1 | Cost, or what it brings back |
|---|---|---|---|---|
| **D4 uses x(p) itself:** v(p) = a max(0, x(p)) + b, as Kodak 1998 does | Out: no surround term | D4 out; D5 stays under the broad reading | Out: no first noise reduction | Noisier strength, worst in shadows: a pixel that noise made dark gets a narrow range and stays. No other row found to come closer |
| D4 leaves p out of the mean | Out: v(p) no longer uses the target's value | No change | Weaker, not settled | Small quality cost |
| One noise level for the whole photo | Out | As the first row | Out | Loses D2's dependence on the signal |
| Square-root form (noise made even first) | Out | As the first row | Out | Brings back earlier row 22 (Nikon, to 2028-08-25); rows 3 and 28 need a new look |
| D5 without the cut to 0 | "Threshold" weaker | No change | No change | A little speed; also moves away from earlier row 13, S1 and C9 |

No change to D4 settles E18's broad reading, since it would catch any same-color averaging filter.

Avoid, as each moves toward a claim: v(p) + v(q) (E16); centering D5 on m(p) (N1); means of other colors at p
(E18, C1, C2); sharpening in this step (E16 claims 1, 4, 6).

### Other in-force rows: Does not read

| # | Independent claims | Missing from the design |
|---|---|---|
| S1 | 1, 9 | Pixels "categorized into group 0 and group 1 along a maximum leap", the larger group then used. D5's cut resembles its noise threshold, so the grouping is what differs |
| S2 (OCR) | 1, 10, 16 | "clipping pixel values of the second color image to a specified value" and an offset computed from the result |
| S3 | 1, 7, 13 | "executing a black level correction processing operation on the noise reduced image data signal"; D1 subtracts black first |
| S4 | 1, 12, 15 | A "first area" and "second area", and limits calculated from their values |
| S5 | text not read | An edge amount that sets a blend, judged only from the search's description. Low confidence |
| C1 | 1, 15, 20 | "generating offset color pixel values", from the local averages |
| C2 (translation) | 1, 6, 9, 10 | The same offset values |
| C3 | 1, 15 | "determining a type of image environment" (edge/line, detail) and "an adjusted denoising power value". Its same-color weighted average is met |
| C4 | 1, 16, 17 | "performing feature extraction", with an edge response |
| C5 | 1, 11 | "Bayer pattern image", "adaptive median filter", finding "impulse noise" |
| C6 | 1, 10, 19 | "integral images from the lookup tables", "distances to patches of pixels" |
| C7 (translation) | 1, 11 | Transformed blocks, "a set of clean blocks", a "shrinkage function model" |
| C8 (application text, translation) | 1, 9, 10 | An "initial brightness image" used as a guide, and a second "joint filtering". The granted claims were not read |
| C9 | 1, 12, 23, 34 | "identifying a spread for the second values" and comparing it with a first threshold. D5's cut resembles only its second threshold |
| C10 (OCR) | 1, 9 | "a variance corresponding to the operating block" that decides the filter. D3's variances only measure noise |
| C11 | 1, 10, 19 | "luminance-chrominance difference components" and an "edge directional map" (demosaicing) |
| C12 | 1, 8 | "reprogramming a programmable pixel shader", "for demosaicing said raw image data" |

Prior art earlier than all of these: Kodak (2002-09-12) and STMicroelectronics (2003-03-13), for same-color
averaging within a noise threshold. It was not compared with the missing elements.

### The earlier note's other in-force rows

Rows 1 to 15, 17 and 19 to 36 were rechecked against D1 to D7, from that note's claim quotes. **All stay Does not
read.** The missing element of each:

- **Patches or blocks:** 1, 2, 3, 6, 7, 8 (D5 compares single pixels). **Several frames:** 9.
- **Second pass:** 10. **Texture, edges or detail:** 4, 11, 12, 17, 19, 25, 28, 34. **Dead pixels:** 5.
- **Another color or converted data:** 14, 20, 24, 30, 31, 32. **Sub-images, or several scales:** 21, 33.
- **Nonlinear conversion:** 22. **Other formulas:** 29 (gradation ratio), 35 ("FeatureEnergy"). **Blend of
  layers:** 36.
- **13:** "values of previously de-noised, same-color neighboring pixels". The cut in D5 now looks like its noise
  amplitude threshold, so smooth weights no longer set the design apart. This holds only while D5 reads the
  original mosaic, never its own output.
- **15:** "Bayer patterned pixel array", and a "weight matrix" row chosen by a "count". The cut counts nothing, and
  D6 holds offsets, not weights.
- **23:** "frequency signatures" and "image features". D3 skips clipped areas and takes the lowest tenth, but finds
  no features and splits no frequency bands.
- **26:** separate "dark-current", "shot" and "fixed-pattern" noise models, on a "Bayer domain signal". D3 fits one
  line.
- **27:** flat blocks in wavelet subbands "at a plurality of levels". D3's d resembles one subband at one level,
  and no blocks common to several are sought.

## Search log

Noise model half:

All on 2026-12-28. "GP" is a web search restricted to patents.google.com, "Web" unrestricted, "ext"
extended mode. About ten links each, no total.

| Database | Query | Result |
|---|---|---|
| GP ext | patent estimating noise model parameters from single raw image, linear variance versus mean, local blocks, histogram of intensity bins, line fitting | US8355064, US8238687, US5461655, US20080002902 |
| GP ext | patent noise estimation Bayer image 2x2 same color pixel differences, flat region selection, noise variance per brightness level | known rows; US9892517 (coordinator's) |
| GP ext | patent noise level function estimation percentile of block variances per intensity interval, correction coefficient, shot noise and read noise fit | US8090216, CN102609914 |
| GP ext | patent noise level of target pixel determined from average of same color neighboring pixels in raw mosaic, controls noise reduction filter strength | known rows; US20090257672, US8582916 |
| GP ext | patent image sensor noise reduction threshold calculated from local mean brightness of same color pixels, square root of signal, CFA domain filter | known rows; US20150054991 |
| GP | 噪声估计 RAW图像 泊松高斯 噪声模型 方差与亮度 直线拟合 同色像素 分块 专利 | CN113850741, CN103971343 |
| GP ext | patent blind noise estimation smooth areas mean variance pairs linear regression signal-dependent noise raw sensor data denoising granted 2015-2022 | known rows; CN102609914 |
| GP ext | patent diagonal Haar coefficient noise standard deviation estimation median absolute deviation per intensity level image sensor noise curve | US9111339, US20170318233 |
| GP | RAW图 降噪 根据同色像素邻域均值确定噪声标准差 噪声模型 双边滤波 权重 专利 | CN104240184; known CN114519676, CN111784603 |
| GP | ノイズ量推定 RAWデータ 同色画素の平均値からノイズ量を算出 輝度レベル 平坦領域 分散 直線近似 撮像装置 ノイズ低減 特許 | JP2005303802 (not opened), WO2012173205 |
| GP ext | Olympus image processing patent noise estimation from image signal level per color noise reduction unit average of same color pixels noise amount table model function | US8169509, US8098308, US8768054 |
| GP ext | Olympus image pickup system noise estimation unit averages similar color pixels of local region, noise amount from signal level and gain, coring noise reduction US patent Tsuruoka | US8169509, US8885078 |
| GP ext | patent noise reduction of raw data using noise variance linear function of local average pixel value, sigma computed per pixel from surrounding same color mean, Canon image processing apparatus | US11403736, WO2016035305, WO2014070489 |
| GP ext | patent self-calibration of noise profile from captured raw frame, sorting block variances lowest fraction, weighted least squares fit gain and offset, image signal processor | nothing new of relevance |
| GP ext | noise estimation unit estimates noise amount from average value of same color pixels in local region, Bayer RAW ... filed 2007-2012 Olympus Nikon Sony Canon | known rows; JP5887303 |
| GP ext | patent raw domain spatial noise reduction per-pixel noise standard deviation from local mean of same color channel, lookup noise model, weights adaptive, 2016-2023 smartphone ISP | US9667842 |
| GP ext | Olympus Tsuruoka noise estimation patent 2006 2008 RAW signal color noise amount from local average ... US 8035705 OR 7916187 OR 8081233 | lead to US20090219417 (N1); the three numbers did not appear |
| GP | Tsuruoka Olympus "noise estimating" target pixel similar pixels average noise amount color filter image capturing system patent active 2007 2008 | lead to US20080193019 (US8019174); otherwise repeats |
| GP | patent estimate gain and read noise from one raw image by regression of local variance on local mean over flat tiles, camera noise profile automatic per photo, desktop raw converter | mostly repeats; US20140247365, EP3563339 |
| Web | Foi; Liu-Freeman noise level function; Förstner; Lee-Hoppel 1989 | Liu; no Förstner |
| Web | Healey Kondepudy 1994; Kuan Sawchuk Strand Chavel 1985 | Healey |
| Web | Donoho Johnstone 1994; Immerkaer 1996; Olsen 1993 | Donoho; other two not found |
| Web | Lee Hoppel 1989 noise modeling ... scatter plot of local mean and variance line fit | content not verifiable; not used |
| Crossref | 10.1109/TPAMI.1985.4767641, 10.1109/TPAMI.1980.4766994, 10.1109/34.276126, 10.1109/CVPR.2006.207, 10.1093/biomet/81.3.425 | loaded |
| GP page | US8169509, US7570287, US8098308, US8090216, US8238687, US8355064, CN102609914B, CN113850741A, US9111339 (two offsets), US8768054 (two offsets), US8582916, US20150054991, US9148593, CN104240184A, US9667842, US9514514, CN103971343A, WO2012173205, CN116017172A, US20100027904, US20090219417, US8184181 (three calls), US8488026 (two), JP5887303 (two), US11403736, US20080193019, US8019174 (two), US7324701, US8885078, US8189952, WO2014070489, US20170318233, WO2016035305, US20080002902, US20090257672, US20140247365, EP3563339B1, US7317842, US5461655 | loaded |

Refused or failed:

- Google Patents `CN103971343B`: HTTP 404.
- Google Patents `CN103971343A/zh`: redirected to an anti-bot page; not followed.
- Crossref 10.1109/TPAMI.2007.1176: HTTP 429.
- The PDFs of Liu and others (people.csail.mit.edu) and Healey-Kondepudy (cs.nyu.edu) came back as
  binary and could not be rendered (no PDF renderer on the machine).

Averaging half:

All 2026-12-28. "GP" = web search restricted to patents.google.com; "ext" = extended mode. About ten links
each. 17 searches in all.

| Database | Query | Result |
|---|---|---|
| Web ext | patent sigma filter color filter array raw same color threshold depends on noise level before color interpolation 2004 2005 | US7428332; US6934056 |
| Web | Lee sigma filter multiplicative noise range proportional to intensity 1983 signal-dependent ... | secondary references only |
| Web | dcraw.c 2006 bilateral filter threshold raw Coffin source revision noise CFA | nothing usable |
| Web | bilateral filter range sigma varies with intensity noise level function Liu Szeliski ... CVPR 2006 | Liu paper |
| GP | bilateral filtering raw Bayer mosaic same-color range weight noise variance signal-dependent | US6816197; known numbers |
| GP ext | lookup table of same color neighbor offsets for each pixel position in 6x6 CFA noise filtering | US8866944 |
| GP | arbitrary CFA universal noise reduction kernel same color pixels position in repeating unit | no candidate |
| GP ext | user adjustable noise reduction strength scales noise sigma of raw filter, zero disables | US6681054 |
| GP | black level subtraction retain negative pixel values noise reduction raw | US9686448, US8102444 |
| GP ext | raw noise reduction weight from difference, threshold by pixel value and ISO, user strength, Canon Nikon Olympus 2005 2006 | US8165420, US11403736 |
| GP | ノイズ低減 RAWデータ 同色画素 信号レベルに応じた閾値 重み係数 ベイヤー配列 ノイズ低減強度 ユーザー設定 特許 | JP2012124857, JP2003153290 |
| GP ext | X-Trans or 6x6 CFA noise reduction, extraction pattern by target position, Fujifilm US | no new candidate |
| GP | raw developer noise reduction slider multiplies noise sigma before demosaicing Adobe DxO Phase One Apple | US5708693, US20080239094 |
| GP ext | noise filtering of raw data after black offset removal, preserve negative values, clip after | known numbers; EP2448242A1 |
| Web | Liu Freeman Szeliski adaptive bilateral filter range standard deviation from NLF | rule not found |
| GP ext | CFA raw bilateral range parameter from noise model gain and read noise, 2015-2023 | known or post-demosaic numbers |
| GP | sigma filter Bayer raw noise standard deviation LUT same color 2002-2004 Kodak Sony Canon | US6681054, known numbers, US20120237124 |

Pages fetched on Google Patents (loaded): US7428332B2, US6681054B1, US6816197B2, US9686448B2, US8102444B2,
US8824831B2, US20080043124A1, JP2012124857A, JP5761979B2, US8165420B2, US11403736B2, JP2003153290A,
EP2448242A1, WO2011010431A1, US20150054991A1, US8866944B2, US20080239155A1, WO2015143624A1, US7551799B2,
US9088740B2, US20120237124A1, US11704774B2, US20080239094A1, US20090257672A1, US20030048368A1.
Also: CSAIL abstract and project pages, Crossref 10.1109/CVPR.2006.207, dcraw RCS file (first 100,000 of
1,040,879 characters).

Failed: the two Liu PDFs (noise.pdf, denoise_TPAMI.pdf) came back binary, and rendering failed
(pdftoppm not installed). The project page first answered with a redirect, then loaded.

Claims and citations, by the coordinating session:

- Citation lists (cited and citing) on the Google Patents pages of US8160381B2, US12225330B2, US11889242B2,
  US7929798B2, US9892517B2, US8442345B2 and US8391629B2. Followed where the title fitted; the source of C9,
  C10, C13 to C15 and US 6,625,325. The lists of N1 and S1 to S5 were not followed.
- The 16 numbers the earlier note left unscreened were opened (US8675982 and US7982503 as B2).
- Full text from Google Patents: E16, E18, C1 to C9, C11, C12, S1, S3, S4, US6625325B2. From the USPTO's scans, through
  text recognition: N1, S2, C10. Google Patents began to answer HTTP 429 and was then left alone.
- Claim analysis, 2026-12-28: made from those saved texts, nothing fetched again. Every independent claim of the
  in-force rows was read, except S5 (no text) and C8 (application only).

## Open uncertainties

**What a person must decide:**

1. **E16:** is one raw color value "a luminance component", and is a variance that divides a squared difference
   "a threshold"?
2. **E18, claim 18:** does averaging only the target's own color meet "color by color"?
3. **N1:** is a fixed Gaussian mean "adaptive", and is D5 "based upon" m(p) when it enters only through v(p)?
4. **D4:** keep it and accept the exposure (`flag-risk`), change it to the pixel's own value after comparing the
   two on the prototype, or get legal advice first. The change does not settle question 2.
5. **D5:** keep or drop the cut to 0, which brings the design nearer to E16 and earlier row 13.
6. **The search:** finish it before deciding, or accept that it is partial. The Olympus filings come first,
   including US8488026B2, the sibling of N1.

**Outside this design:** C12 claims demosaicing on a GPU, in force to 2029-03-29. If demosaicing ever runs there,
it needs its own check.

**Not read, or read imperfectly:** S5's text; C8's granted claims; words lost in the OCR of N1, S2 and C10; the
originals behind the machine translations of C2, C7 and C8. The earlier rows were rechecked from that note's
quotes, not from the patents again.

**Changes to the design that need a new look:** filtering in place, centering D5 on m(p), means of other colors,
v(p) + v(q), sharpening, a square-root form, strength that follows edges or detail, blending, black tint
correction.

### From the noise model search

- **Stopped at the budget, and over it:** 23 web searches against about 15 asked (19 patent searches,
  4 for publications). The last patent queries mostly repeated known numbers, but each batch before
  them found new ones (N1 came late), so D2, D3 and D4 are **not covered**.
- Not searched: Espacenet, USPTO full text, J-PlatPat, CNIPA, KIPRIS, CPC classes (G06T2207/10024,
  H04N 25/60 and the like).
- No citation list was followed. N1, CN102609914 and US8169509 are the obvious seeds.
- Other Olympus (Tsuruoka) filings of 2004-2008 that estimate noise from a local average may be in
  force; only the family of N1 and US8019174 was found and opened. This is the most promising lead.
- JP2005303802A (Olympus) was not opened; its family, including any US grant, is not listed.
- N1: claims read in part through a summarizing tool; description read only up to 100,000 characters.
  It should be read in full by a person or the coordinator.
- US9667842B2 (lapsed) claims were seen only as a summary.
- D3's specific steps (2x2 same-color blocks, low quantile per half-stop bin with a fixed correction,
  weighted line fit): no candidate found in the searches above that claims them; that is the strongest
  statement possible.
- Prior art: none of the papers listed was read; Lee 1980, Kuan 1985 and Healey 1994 rest on titles
  and metadata.
- Assumed: lapsed patents whose term has not ended are listed as candidates, as the earlier note does.

### From the averaging search

- **Stopped at the search budget, not at saturation.** New numbers (S1, S3, S4, S5) were still appearing;
  D1, D5, D6 and D7 candidate searches are unfinished.
- **D6:** no patent found on a per-position offset table for 6x6 layouts; three searches only. No claim of
  absence.
- **D7:** no in-force patent found that claims a user amount scaling a raw-domain noise level; thinly searched.
- **D1:** negative values searched in one and a half queries; no early prior art found.
- **Not searched:** Espacenet, USPTO full text, J-PlatPat, CNIPA, KIPRIS, CPC classes. No Chinese-language
  query in this half. No citation lists followed.
- **dcraw's bilateral filter** (replaced 2007-02-22) was not read: when it was added, where it ran and whether
  its width depended on signal are unknown. A person or a full RCS read could settle it.
- **Lee 1983** and Lee's multiplicative-noise form (window proportional to the pixel value) were not read from
  a source owning them.
- **Liu 2006:** read the paper for the range-width rule and exact publication date.
