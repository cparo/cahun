# Patent status of finding and fixing hot pixels in the photo

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

**Read this first.** Google Patents refused every page fetch on this date with a redirect to its
anti-bot page. No status was looked up today: six rows (C2, C3, C6 to C9) carry one from an earlier
note, and the rest are blank. No claim was read today. Unless a row says otherwise, its description comes from the
search tool's summary of a page, which can be wrong.

## Planned design

Software on a desktop computer (a raw photo editor) finds and replaces hot pixels in one still
photo's X-Trans sensor values: a mosaic with one color (red, green or blue) per pixel, in a 6x6 color
filter layout. The step runs after the black level is subtracted, and before noise reduction and
demosaicing. Numbers such as 1.5, 4 and 15% are trial values that may be tuned, so the design is to
be read without exact numbers.

- **H1. Find.** A pixel is hot if its value exceeds a factor (trial 1.5) times the brightest pixel of
  its own color within 2 pixels (a 5x5 window), plus a multiple (trial 4) of the noise expected there.
- **H2. Noise.** The expected noise depends on brightness and is measured from the photo itself.
- **H3. Protect detail.** The pixel is not hot if any pixel touching its side, of any color, is also
  raised above the median of that touching pixel's own color nearby, by more than a set fraction
  (trial 15%) of the candidate's own rise.
- **H4. Replace.** A hot pixel takes the median of the pixels of its own color within 2 pixels. No
  other pixel changes.
- **H5. Inputs and scope.** Every pixel is judged and replaced from the values before this step only,
  never from values already changed. No list of defective pixels, stored coordinates, lens-cap (dark)
  frame, second exposure or other photo is used. One frame; one global on/off switch, on by default.
  Only pixels that are too bright are handled, not dark ones.
- **H6. Combination.** The next step, noise reduction, is a weighted average of nearby sensor values of
  the same color (weights from value differences against a noise level set by the pixel's own value),
  and it reads values that H4 may have replaced.

## Summary

No claim was compared with the design, so there is no verdict. The last column lists where the claim
reading should start.

| Element | Verdict | Read first |
|---|---|---|
| H1 with H4 (same-color extreme, median) | Not analyzed | C3, C4, C10, C14, C19, C32 |
| H2 (noise from the photo) | Not analyzed | C10, C33, C45 |
| H3 (touching pixels of other colors) | Not analyzed | C6, C50, C51 |
| H5 (single frame, no defect list) | Not analyzed | C1 claims need stored coordinates |
| H6 (noise reduction reads replaced values) | Not analyzed | C2, C46, C47 |

## Prior art

Earliest public description **found**, not the earliest that exists. Dates only; whether anything
here affects a patent's validity is a legal question.

- **H1, comparison with the brightest neighbor.** Vision Group,
  [EP 1003332 A2](https://data.epo.org/publication-server/rest/v1.2/patents/EP1003332NWA2/document.html),
  priority 1998-11-17, published 2000-05-24: a pixel above the highest (or below the lowest) of its
  eight neighbors is defective and takes that neighbor's value. The part read did not say whether the
  neighbors are of one color in a mosaic.
- **H1, same color only.** [CN 1692630 A](https://patents.google.com/patent/CN1692630A/en) and
  [US 7,202,894](https://patents.google.com/patent/US7202894): comparison with at least eight
  same-color neighbors, replacement by the largest. Date: a search excerpt gives a 2002 US priority
  for the family; publication date not read.
- **H1, factor on the value, in open source.** darktable `hotpixels.c`, 2011: a pixel above a
  threshold is hot when its value times a factor exceeds 3 or 4 of its four same-color neighbors at
  2 pixels, and takes the largest of those
  ([source at da89ff1](https://raw.githubusercontent.com/darktable-org/darktable/da89ff1/src/iop/hotpixels.c),
  [history](https://github.com/darktable-org/darktable/commits/master/src/iop/hotpixels.c?until=2012-12-31):
  that commit is dated 2011-07-02, and removes an older "stuck pixels" plugin). Its X-Trans form
  uses the four nearest same-color sites
  ([current source](https://raw.githubusercontent.com/darktable-org/darktable/master/src/iop/hotpixels.c);
  X-Trans commits in that history date from [2016](https://github.com/darktable-org/darktable/commits/master/src/iop/hotpixels.c?until=2016-12-31&since=2013-01-01)).
- **H1, factor times the neighbor maximum plus a noise multiple:** no source found with this form.
- **H2, threshold that follows brightness noise.** Application, owner not read,
  [US 2008/0266428 A1](https://patents.google.com/patent/US20080266428A1/en): threshold set for
  circuit noise in dim light and raised for shot noise in bright light (date not read). Apple,
  [US 8,259,198](https://patents.google.com/patent/US8259198), priority 2009-10-20: a threshold tied
  to image noise variance. For measuring the noise from one photo, see the
  [noise reduction note](x-trans-noise-reduction-patents.md#prior-art) (Foi and others, 2008). No
  dated source was found that measures noise from the photo to set a defect threshold.
- **H3, other colors used to tell detail from a defect.** Agilent,
  [EP 1401196 A1](https://data.epo.org/publication-server/rest/v1.2/patents/EP1401196NWA1/document.html),
  priority 2002-09-18, published 2004-03-24: gradients in at least one other color plane decide
  whether the current pixel is defective. Dialog Semiconductor,
  [EP 1594308 A1](https://data.epo.org/publication-server/rest/v1.2/patents/EP1594308NWA1/document.html),
  filed 2004-05-07, published 2005-11-09: a plausibility check asks whether neighbors of another
  color on the same row also change strongly; if so the pixel is more likely good. Measuring each
  touching pixel against the median of its own color: no source found.
- **H4, median, and replacing only detected pixels.** Running median: J. Tukey, 1971 to 1977 (dates
  from [secondary sources](https://link.springer.com/referenceworkentry/10.1007%2F978-3-642-04898-2_361);
  not read). Detect, then replace only detected pixels with a median: T. Sun and Y. Neuvo, "Detail-preserving
  median based filters in image processing", Pattern Recognition Letters 15(4), 1994
  ([listing](https://www.bohrium.com/paper-details/detail-preserving-median-based-filters-in-image-processing/812397024891633665-2594);
  not read). Also H. Hwang and R. Haddad, IEEE TIP 4(4), 1995,
  [doi](https://doi.org/10.1109/83.370679) (not read). Same-color median on a mosaic: the Agilent
  family above ([US 7,283,164](https://patents.google.com/patent/US7283164B2/en)).
- **H5, single frame, no list.** EP 1003332 A2 (first stage), darktable 2011. For contrast, dcraw's
  [`bad_pixels()`](https://dechifro.org/dcraw/dcraw.c) replaces only pixels listed in a file, with a
  mean of same-color neighbors, and `subtract()` uses a dark frame; its `remove_zeroes()` fills
  zero values from same-color pixels in 5x5 (introduction dates not established).
- **H5, judging from unchanged values:** darktable reads the input buffer and writes a separate
  output (sources above).
- **H6, defect correction with noise filtering.** STMicroelectronics,
  [EP 1605403 A1](https://data.epo.org/publication-server/rest/v1.2/patents/EP1605403NWA1/document.html),
  filed 2004-06-08, published 2005-12-14: defective pixels and Gaussian noise handled in one pass
  (search summary; claim 1 covers deciding whether a set holds a defective pixel).
- **Raw-stage hot pixel filter in another raw converter.** RawTherapee "Hot/Dead Pixel Filter",
  replacement by a neighborhood average, in the
  [3.0 manual](http://rawtherapee.com/shared/obsolete/RawTherapeeManual_3.0.pdf) dated June 2011
  (search excerpt). The current
  [`badpixels.cc`](https://raw.githubusercontent.com/beep6581/RawTherapee/dev/rtengine/badpixels.cc)
  (GPL, 2004-2019) handles X-Trans.

## Candidates

Patents that might cover an element of the design and might still be in force. "Pri." is priority,
"f." filing. Term end is filing (or parent filing) + 20 years, **ignores term adjustment**, and is
given only where a filing date was seen; earlier notes' Google dates are marked "(G)". "not read"
means no source read gave it. Applications (A) are not enforceable; a grant may exist.

**Checked** codes: **refused** = Google Patents fetch redirected to its anti-bot page, 2026-12-31;
**not fetched** = not tried, because Google Patents was refusing every request, 2026-12-31.
"carried" = Status taken from an earlier note's Google Patents lookup, not repeated today.

### Named leads

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| C1 | US8854511B2; claims (read in an [earlier note](x-trans-demosaicing-patents.md#rows-8-9-10-12-and-14-fujifilm-verdict-does-not-read-status-not-checked)) need stored coordinates of a defective pixel and a correction pattern | Fujifilm | pri. 2011-09-29; f. 2014-03-26 (continuation of a 2012-06-21 PCT) | 2032-06-21 | H4, H5 | [link](https://patents.google.com/patent/US8854511B2/en) | | refused |
| C2 | US7929798B2; same-color average using "previously de-noised" values ([earlier row 13](x-trans-noise-reduction-patents.md#other-options), claims read) | Micron | 2005-12-07 | 2027-09-20 (G) | H6 | [link](https://patents.google.com/patent/US7929798B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried; refetch refused |
| C3 | US7580589B2; corrects defective pixels and filters Gaussian noise in one pass; threshold from estimated noise deviation | STMicroelectronics | f. not read (application 11/148,850) | 2027-10 ([earlier note](x-trans-noise-reduction-patents.md#open-uncertainties)) | H1, H2, H6 | [link](https://patents.google.com/patent/US7580589B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried from that note's "in force to 2027-10"; refetch refused |
| C4 | US10984504B2; demosaicing with angle compensation and hot and warm pixel correction from neighbors | Intel | pri. 2019-06-26 (from the earlier note) | not read | H1, H4 | [link](https://patents.google.com/patent/US10984504B2/en) | | refused |

### Found by element, filing date of 2005 or later seen or implied

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| C5 | US8571346B2; on-the-fly detection, no cross-color data | NVIDIA | 2005-10-26 (from a citation table) | 2025-10-26 before any adjustment; granted 2013, so adjustment may be long | H1, H4, H5 | [link](https://patents.google.com/patent/US8571346) | | not fetched |
| C6 | US9129393B2; Bayer: replaces a pixel only when it exceeds other colors' means and its own color's mean does not ([earlier row 20](x-trans-noise-reduction-patents.md#other-options), claims read) | STMicroelectronics | 2011-03-15 / 2012-03-15 | 2032-12-03 (G) | H3, H4 | [link](https://patents.google.com/patent/US9129393B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried |
| C7 | US9094565B2; impulse noise removal on Bayer data, adaptive median, thresholds by noise level ([earlier row C5](noise-reduction-design-patents.md#other-in-force-rows-does-not-read)) | Analog Devices | 2012-03-28 | 2032-12-30 (G) | H1, H4 | [link](https://patents.google.com/patent/US9094565B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried |
| C8 | CN112884667B; a pixel outside its neighbors' range is a dead pixel, inside same-channel noise reduction (earlier row 5) | Hunan Xingxin | 2021-02-04 | 2041-02-04 (G) | H1, H6 | [link](https://patents.google.com/patent/CN112884667B/en) | **In force** | agent (Google Patents), 2026-12-28, carried |
| C9 | US9088740B2; CFA raw: same-color neighbors split at the largest jump, then median or mean ([earlier row S1](noise-reduction-design-patents.md#candidates)) | Himax Imaging | 2013-06-21 | 2034-01-10 (G) | H4, H6 | [link](https://patents.google.com/patent/US9088740B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried |
| C10 | US8259198B2; defective pixels by counting same-color gradients against a threshold with a noise part | Apple | 2009-10-20 ([EPO](https://data.epo.org/publication-server/rest/v1.2/patents/EP2491710NWA1/document.html)) | 2029-10-20 | H1, H2, H4 | [link](https://patents.google.com/patent/US8259198) | | not fetched |
| C11 | US8330772B2; raw front end with dynamic defect correction and edge-adaptive gradients | Apple | not read | not read | H1 | [link](https://patents.google.com/patent/US8330772B2/en) | | not fetched |
| C12 | US8872946B2; raw processing with defective pixel logic and noise statistics | Apple | not read (application 13/485,056) | not read | H1, H2 | [link](https://patents.google.com/patent/US8872946) | | not fetched |
| C13 | US8953882B2; determining noise statistics of image data | Apple | not read | not read | H2 | [link](https://patents.google.com/patent/US8953882B2/en) | | not fetched |
| C14 | US10868985B2; bright "popping" pixel: value minus neighbors' maximum over a threshold; highlight check; defect history across frames | Apple | not read | not read | H1, H3 | [link](https://patents.google.com/patent/US10868985B2/en) | | not fetched |
| C15 | US10440299B2, defect history, sibling of C14 | Apple | f. 2015-09-04 | 2035-09-04 | H1 | [link](https://patents.google.com/patent/US10440299) | | not fetched |
| C16 | US10554914B2; confidence values for correcting pixel defects | Apple | f. 2018-08-10 | 2038-08-10 | H1, H4 | [link](https://patents.justia.com/patent/10554914) | | not fetched |
| C17 | US9787922B2; preprocessing of patterned defect pixels | Apple | not read | not read | H4 | [link](https://patents.google.com/patent/US9787922) | | not fetched |
| C18 | US11589035B1; dynamic defects on quad-color sensors | Apple | f. 2022-01-18 | 2042-01-18 | H1 | [link](https://patents.google.com/patent/US11589035) | | not fetched |
| C19 | US8098304B2; defective if it differs from all neighbors by more than thresholds; same color | Zoran | parent application 10/615,277, date not read | not read; may have ended | H1, H4, H5 | [link](https://patents.google.com/patent/US8098304) | | refused |
| C20 | US8885077B2; edge-preserving defect correction, mean plus deviation thresholds | AltaSens | f. 2013-01-07 | 2033-01-07 | H1, H3 | [link](https://patents.google.com/patent/US8885077) | | not fetched |
| C21 | US9124832B2, continuation of the C20 line | AltaSens | f. 2014-10-13 | 2033-01-07 if from C20's filing (assumed) | H1, H3 | [link](https://patents.google.com/patent/US9124832B2/en) | | not fetched |
| C22 | US8902336B2, same with several exposures | AltaSens | f. 2013-01-30 | 2033-01-30 | H1 | [link](https://patents.google.com/patent/US8902336) | | not fetched |
| C23 | US8576309B2; same-color maximum and second maximum as thresholds, edge judgment (from its Japanese text) | Sony | pri. 2009-11-02; US f. not read | not read | H1, H3 | [link](https://patents.google.com/patent/US8576309B2/en) | | refused |
| C24 | JP5655355B2, Japanese member of C23 ([CN102055917A](https://patents.google.com/patent/CN102055917A/en) is the Chinese application) | Sony | pri. 2009-11-02; f. 2010-04-01 (priority application JP2010085351A) | not read | H1, H3 | [link](https://patents.google.com/patent/JP5655355B2/ja) | | not fetched |
| C25 | US9030579B2; defect value corrected with other-color ratios (defect positions may be learned or given) | Canon | pri. 2011-08-09; f. 2012-08-07 | 2032-08-07 | H3, H4 | [link](https://patents.google.com/patent/US9030579B2/de15) | | not fetched |
| C26 | US8441546B2; isolated points judged with same- and other-color neighbors | not read | pri. 2008-02-07; US f. 2010-08-06 | 2030-08-06 or earlier | H1, H3 | [link](https://patents.google.com/patent/US8441546B2/enExample) | | not fetched |
| C27 | US9179038B2; same-color thresholds | not read | not read | not read | H1 | [link](https://patents.google.com/patent/US9179038B2/ru) | | not fetched |
| C28 | US8134616B2, US member of [EP 2101487](https://data.epo.org/publication-server/rest/v1.2/patents/EP2101487NWA3/document.html): highest and second-highest same-color values; other-color pixels also read | Victor (JVC) | pri. 2008-03-12; EP f. 2008-10-09 | EP 2028-10-09; US not read | H1, H3 | [link](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8134616) | | not fetched |
| C29 | EP2721810B1; two-stage defect compensation on raw images | not read | 2011-07-11 (PCT entry) | 2031-07-11 | H4, H5 | [link](https://patents.google.com/patent/EP2721810B1/en) | | not fetched |
| C30 | US7920186B2; quick test against a neighbor with thresholds by visibility | Qualcomm | provisional January 2006; f. not read (11/506,350) | not read | H1 | [link](https://patents.google.com/patent/US7920186B2/en) | | not fetched |
| C31 | US8063957B2 and continuation US8860851B2; dynamic bad pixel detection | not read | 2006-03-24; continuation f. 2011-10-06 | 2026-03-24 before adjustment (not read) | H1, H5 | [link](https://patents.google.com/patent/US8860851) | | not fetched |
| C32 | US8035704B2; hot pixel when it exceeds a sum from same-color neighbors, with a proportional and a constant threshold term | Aptina | not read | not read | H1, H4 | [link](https://patents.google.com/patent/US8035704) | | not fetched |
| C33 | US8026964B2; correction by the conditions the image was taken in | Aptina | f. 2008-07-08 | 2028-07-08 | H2 | [link](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8026964) | | not fetched |
| C34 | US8208044B2 and US8971659B2; bad pixel clusters by pattern, corrected from the largest neighbor | Qualcomm | not read (12/233,413) | not read | H4 | [link](https://patents.google.com/patent/US8208044) | | not fetched |
| C35 | US8503819B2; candidate defects compared with window averages, edge-aware | Quanta | f. 2008-01-08 | 2028-01-08 | H1, H3 | [link](https://patents.google.com/patent/US8503819B2/en) | | not fetched |
| C36 | US8351696B2; correcting defective pixels in color images | Foveon | f. 2010-12-06 | 2030-12-06 | H4 | [link](https://9235.net/patent/US8351696B2.html) | | not fetched |
| C37 | US9077873B2; detector of single-color pixels in flat areas | STMicroelectronics | pri. December 2011; f. 2012-12-20 | 2032-12-20 | H1, H3 | [link](https://uspto.report/patent/grant/9,077,873) | | not fetched |
| C38 | US8036483B2; couplet defects preprocessed before a main filter | STMicroelectronics | pri. 2006-05-29; f. 2007-05-25 | 2027-05-25 | H4 | [link](https://patents.google.com/patent/US8036483) | | not fetched |
| C39 | US7796806B2 (and application US20080075354A1); second-highest neighbor plus threshold | not read | not read | not read | H1 | [link](https://patents.google.com/patent/US7796806) | | not fetched |
| C40 | US8154632B2; hot and cold pixels against nearest neighbors with a bias function | Lifesize, now Enghouse | not read (12/546,473) | not read | H1 | [link](https://patents.google.com/patent/US8154632) | | not fetched |
| C41 | US10404931B2; method for detecting defective pixels | not read | not read | not read | H1 | [link](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10404931) | | not fetched |
| C42 | US12244979B2; thresholds by pixel color and location against nearest neighbors | Texas Instruments | provisional 2022-07-28; f. 2022-11-09 ([gazette](https://patentsgazette.uspto.gov/week09/OG/html/1532-1/US12244979-20250304.html)) | 2042-11-09 | H1 | [link](https://patents.google.com/patent/US12244979) | | not fetched |
| C43 | US12272041B1; on-the-fly statistical distance test in a cell | TriEye ([gazette](https://patentsgazette.uspto.gov/week14/OG/html/1533-2/US12272041-20250408.html)) | not read (18/427,851) | not read | H1, H2 | [link](https://patents.google.com/patent/US12272041) | | not fetched |
| C44 | US12432338B1; dynamic defect detection with gain and temperature | not read | not read (18/669,045) | not read | H1 | [link](https://patents.google.com/patent/US12432338) | | not fetched |
| C45 | US12634601; on-the-fly correction, threshold from noise (the noise detail may be from another document) | not read | provisional 2021-03-25; PCT 2022-03-23 | 2042-03-23 | H2 | [link](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12634601) | | not fetched |
| C46 | US10003758B2; digital raw frames: a de-noiser, a defective value corrector, then a second de-noiser | not read | not read | not read | H4, H6 | [link](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10003758) | | not fetched |
| C47 | WO2024136089A1 (A); hot pixel replaced by the Nth maximum, thresholds by local brightness | not read | not read | not read | H1, H4 | [link](https://patents.google.com/patent/WO2024136089A1/en) | | not fetched |
| C48 | CN110891172B; 5x5 sorted window, correction from median and extremes | not read | not read | not read | H1, H4 | [link](https://patents.google.com/patent/CN110891172B/zh) | | not fetched |
| C49 | CN107248147B; raw defects against same-color maximum or minimum on the row plus threshold | not read | not read | not read | H1 | [link](https://patents.google.com/patent/CN107248147B/zh) | | not fetched |
| C50 | CN101060643B; reference from other-color neighbors, adaptive same-color threshold | not read | not read | not read | H1, H3 | [link](https://patents.google.com/patent/CN101060643B/zh) | | not fetched |
| C51 | KR100780224B1; defects told from edges by same-color neighbor differences | not read | not read | not read | H1, H3 | [link](https://patents.google.com/patent/KR100780224B1/en) | | not fetched |
| C52 | KR20110079317A (A); edge-directed signals in a Bayer kernel | not read | not read | not read | H3 | [link](https://patents.google.com/patent/KR20110079317A/en) | | not fetched |
| C53 | US20100104209A1 (A); defects in a color and panchromatic mosaic | not read | not read | not read | H1 | [link](https://patents.google.com/patent/US20100104209A1/en) | | not fetched |
| C54 | US8054348, rank clipping (left out of an [earlier note](x-trans-noise-reduction-patents.md#open-uncertainties) by judgment) | not read | not read | not read | H1, H4 | [link](https://patents.google.com/patent/US8054348) | | not fetched |

### Older grants whose filing date was not read

Numbers, families or publications suggest filings before 2007, so the term of many has probably
ended. No date read here shows it, so they stay candidates.

| # | Patent | What it may touch | Link | Status | Checked |
|---|---|---|---|---|---|
| C55 | US7893972B2 (and US7202894): same-color maximum of eight; family priority 2002 (search excerpt) | H1, H4 | [link](https://patents.google.com/patent/US7893972) | | not fetched |
| C56 | US7015961B2: defect correction with demosaicing | H1, H4 | [link](https://patents.google.com/patent/US7015961B2/en) | | not fetched |
| C57 | US7313288B2: correction using other-color neighbors | H3, H4 | [link](https://patents.google.com/patent/US7313288B2/en) | | not fetched |
| C58 | US7034874B1: outliers among same-color pixels, thin lines | H1, H3 | [link](https://patents.google.com/patent/US7034874) | | not fetched |
| C59 | US6724945B1: median of same-color neighbors above a threshold | H4 | [link](https://patents.google.com/patent/US6724945B1/en) | | not fetched |
| C60 | US7471820B2 (Aptina; provisional 2004-08-31): defect correction | H1 | [link](https://patents.google.com/patent/US7471820) | | not fetched |
| C61 | US8817135B2 and US7969488B2 (Micron): cluster defects | H4 | [link](https://patents.google.com/patent/US8817135) | | not fetched |
| C62 | US8310570B1: repairing defective pixels | H4 | [link](https://patents.google.com/patent/US8310570B1/en) | | not fetched |
| C63 | US8897592, US7590301, US7542082, US7929032, US8085322, US8913163, US9807324, US9578320, US8976161: seen as titles or one line in searches, **not screened** | H1, H4 | [search log](#search-log) | | not fetched |

Expired by term (filing date + 20 years is in the past; adjustments not read), needing no check:

- [EP 1401196](https://data.epo.org/publication-server/rest/v1.2/patents/EP1401196NWA1/document.html),
  Agilent, filed 2003-05-15: other-color gradients (H3).
- [US 7,283,164](https://patents.google.com/patent/US7283164B2/en), the US member of that family; the
  EP prints the US priority as application 246124 of 2002-09-18. That this is the US patent's own
  application is assumed (H1, H3, H4).
- [EP 1594308](https://data.epo.org/publication-server/rest/v1.2/patents/EP1594308NWA1/document.html),
  Dialog, filed 2004-05-07: other-color plausibility check (H3). Its US application
  [US20050248671A1](https://patents.google.com/patent/US20050248671A1/en) has no date read.
- [EP 1003332](https://data.epo.org/publication-server/rest/v1.2/patents/EP1003332NWA2/document.html),
  Vision Group, priority 1998-11-17: neighbor extremes (H1).
- [EP 1605403](https://data.epo.org/publication-server/rest/v1.2/patents/EP1605403NWA1/document.html),
  STMicroelectronics, filed 2004-06-08 (H6). Its US relative C3 was filed later and is listed as running.
- [US 7,944,488](https://uspto.report/patent/grant/7944488) and US 7,209,168, Aptina: from an
  application of 2001-04-11 (H4).

Seen and left out, on the search summary alone: stored defect lists or calibration data
(US8922681, US9900533, US11089247, US8237824, US6947083); learned methods (WO2020010638,
US12482065); not about this task (US10395359 wafer inspection, US9208542 thermal, US9420164).

Seen and not screened beyond a title or line: US8164665, US8929651, US7263215, US7564491, US8325253,
US7800662, US7567278, US20030001078, US20020196354/US20060012695, US20070091187/EP1781017,
US20110013053, US20110043668, US20120019693, US20100034481, US20080259190, US12348885, EP1863272,
EP1487193, JP4388909, JP5074564, JP6095350, JP2005223796, KR20070075730, KR20110082428, CN116896688,
CN107016669, CN107613229, CN1303071.

## Claim analysis

Not done: this is the first stage, which gathers the evidence.

## Search log

All on 2026-12-31. "GP" is a web search restricted to patents.google.com, "Web" unrestricted, "ext"
extended mode. About ten links each, no total.

| Database | Query | Result |
|---|---|---|
| GP ext | defective pixel "maximum of same color neighbors" threshold single frame median | C32, C55, C56, CN1692630A |
| GP ext | hot pixel, adjacent pixels of other color also elevated, edge or star | EP1594308, C25, C26, C5 |
| GP ext | threshold from noise model, signal-dependent deviation, same-color maximum, raw Bayer | US20080266428, C3, C20, C21 |
| GP ext; GP ext; GP ext | Micron/Aptina on-the-fly; Apple ISP (standard mode); Fujifilm 6x6 hot pixel without stored position | C56, C32, C10, C11; no Fujifilm 6x6 defect patent |
| GP ext | bright defect when other colors do not increase, point light, Sony Canon Nikon | EP1401196, C19 |
| GP ext | 欠陥画素 検出 補正 異色画素 点光源 同色画素の最大値 閾値 ノイズ量 | C24 |
| GP ext | 坏点检测 拜耳 同色像素最大值 异色像素 噪声模型阈值 中值替换 | C48, C49, C50 |
| GP ext | cross-color: not defective if adjacent other-color pixel also deviates | C58, C57 |
| GP ext | median replacement above neighbor maximum times ratio, filed 2008-2018 | older families |
| GP ext | Samsung/OmniVision/ST, noise-dependent threshold, second maximum, edge | C10, C21 |
| GP ext | Qualcomm/TI/Nvidia noise profile, hot pixel runtime | C19, C30, C31 |
| GP ext (2) | non-Bayer, quad Bayer, 6x6 dynamic correction; quad or nona thresholds | nothing for 6x6 |
| GP ext (6) | by assignee: Sony; OmniVision; Intel; Canon Nikon stars; MediaTek ARM AMD; Kodak Nikon ST cross-channel | C23, C35, C11 |
| Web ext | 欠陥画素補正 他の色の画素も高い場合 点像 星 キヤノン ニコン オリンパス | C24 again |
| Web ext (3) | darktable hotpixels history; RawTherapee changelog; RawTherapee commit 2010 2011 | 3.0 manual |
| Web (3) | dcraw bad pixels; published on-the-fly correction paper (ext); "defect pixel correction" IEEE paper | no paper usable |
| Web (5) | Tukey running median (2); Hwang Haddad; SD-ROM and extremum detectors; Tajbakhsh | prior art |
| GP ext (2) | defect correction with noise reduction; noise level estimated from the image for the threshold | C3, C10, C13 |
| GP (2) | Korean: 결함 화소 보정 동일 색상 최댓값 다른 색상; Chinese noise-adaptive with cross-channel | C51, C52 |
| GP ext (3) | astrophotography without dark frame; target vs same-color maximum with flat other colors; raw frame hot pixel software | C53, C28, C47, C14 |
| GP ext (2) | other-color neighbors also bright, filed 2008-2020; second-largest neighbor times coefficient plus noise, 2012-2018 | C14, C23, C39 |
| Web ext (3) | US10003758; US12634601; 6x6 median raw development software | C45, C46 |
| Web (about 35) | one number or a few at a time, for filing dates and owners: C3, C4, C5, C10 to C24, C25, C26, C28 to C46, C54 to C62 | dates above; several returned nothing |
| GP page | US8854511B2, US7580589B2 (twice), US10984504B2, US7929798B2, US8098304B2, US8576309B2 | **all 7 refused** (anti-bot redirect, not followed) |
| USPTO | patent PDF 8854511 | scanned images; no PDF renderer on the machine |
| EPO publication server | EP2491710, EP1594308, EP1401196, EP1003332, EP1605403, EP2101487 | loaded |
| GitHub | darktable history (2), commit da89ff1, `hotpixels.c` (current, da89ff1); RawTherapee `badpixels.cc`, `rawimagesource.cc` history | loaded; last one empty |
| dcraw | dcraw.c (offsets 0 and 100000), RCS file (first 100,000 characters) | code read; no log text |

Refused or failed: Google Patents (every page fetch); HTTP 403 from patents.justia.com,
insight.rpxcorp.com, freepatentsonline.com, worldwide.espacenet.com and uspto.report on direct
fetch; 9235.net asked for a login; `data.epo.org/gpi/EP1518397A1` HTTP 404. Where a link above points
to one of these sites, the facts came from the search tool's summary, not a fetch.

## Open uncertainties

**For a person to do first**

- **Statuses.** Every row with a blank Status needs its link opened, or this step repeated when Google
  Patents answers again. Highest priority: C4, C10, C14, C19, C23, C32, C3 (refresh).
- **Claims.** None read today. Descriptions may come from the description rather than the claims.
- **Dates.** Most rows lack a filing date, and no term adjustment was read for any row. C5, C30 and
  C31 turn on adjustment: without it their terms are near or past their end.

**By element.** No element's candidate search is finished.

- **H1 with H4:** new numbers were still appearing in the last queries. The search stopped on effort,
  not saturation.
- **H2:** no patent found that measures the noise from the same photo to set a defect threshold, in
  the searches above; thinly searched.
- **H3:** the older other-color checks (EP1401196, EP1594308) recur; no later patent found with a
  touching-pixel test against that pixel's own-color median. That is all the searches show.
- **H5:** covered only through the H1 searches.
- **H6:** two searches; C2, C3, C8, C9, C46 are what turned up. Other noise reduction patents are in
  the two noise reduction notes and were not re-read for the combination.
- **X-Trans:** no patent found that detects hot pixels from the photo on a 6x6 layout; not proof that
  none exists. Fujifilm's defect correction filings were searched only by keyword.

**Not searched:** Espacenet (refused), USPTO full-text search, J-PlatPat, CNIPA, KIPRIS, any CPC class
(H04N 25/68 and neighbors), and **every citation list**, since they are on the refused pages. Good
seeds: C3, C10, C19, C23, EP1401196. Little or nothing was aimed by name at Samsung, Nikon, Kodak or
STMicroelectronics alone. Japanese, Korean and Chinese family members were not listed.

**Prior art not established:** dates of dcraw's `bad_pixels()` and `remove_zeroes()`; the first
release of RawTherapee's filter; darktable's first X-Trans hot pixel commit; publication dates of
US20080266428 and CN1692630A. No published paper on on-the-fly correction was read.

**Assumed**

- The six carried statuses (C2, C3, C6 to C9) still hold three days later.
- "Term has clearly ended" was applied only where a date read puts filing + 20 before 2026-12-31 by
  more than two years, without reading adjustments.
- Patents on dead and cold pixels stay candidates where their wording also covers bright ones.

**Cited but not read in full:** every patent page on Google Patents (none loaded); the EPO documents
(through a page-summarizing tool); dcraw, darktable and RawTherapee code (summaries and short
excerpts); the RawTherapee manual (search excerpt); Tukey, Sun and Neuvo, Hwang and Haddad (not
read); the earlier notes' findings (taken as written).
