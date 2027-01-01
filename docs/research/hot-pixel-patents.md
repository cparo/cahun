# Patent status of finding and fixing hot pixels in the photo

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

**Read this first.** 110 candidate rows, of which 105 have a status from Google Patents: 61 in
force, 34 lapsed for fees, 7 expired by term and 3 abandoned. Five applications (C47, C52, C82, C90,
C98) show a status that maps to none of these. Google Patents refused fetches earlier on this date,
when the note was drafted, and answered later.

**Verdicts on the 61 in force**, comparing claim text with the [planned design](#planned-design) as written:

- **Reads: 1.** C37 (STMicroelectronics, to 2033), on the check of touching pixels (H3) after H1.
- **Unclear: 5.** C89 (Goodix), C42 (Texas Instruments), C72 (Varex), C91 (Teledyne FLIR) and C13 (Apple). Each
  has a design change that moves away from it; see [Summary](#summary). C13 and C72 also touch noise reduction.
- **Does not read: 55**, of which 24 rest **only on a paraphrase** of the claims, and say so.

A verdict compares text. It is not an opinion on infringement or validity. Descriptions in the candidate
tables are short and often date from the first draft's search summaries, which can be wrong. The candidate
search is **not complete**.

> **Outcome.** Both designs were changed, and a person approved them with the remaining uncertainty: noise reduction in
> [ADR-0101](../adrs/0101-noise-reduction-stays-approved-with-noise-measured.md) (C2, C13 and C72), and the hot pixel fix in
> [ADR-0102](../adrs/0102-cahun-may-include-the-hot-pixel-fix-with-the.md) (C37, C42, C72, C89 and C91). The
> sections below describe both designs as they were before the changes.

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

Verdicts for the design as written, over the 61 patents in force. They cover only the candidates found, and
the search is not complete.

| Element | Verdict | Deciding patents |
|---|---|---|
| H1 with H4 (same-color extreme, median) | **Unclear** | C42, C72, C91. Closest that do not read: C40, C21, C45 |
| H2 (noise from the photo) | **Unclear** | C72 (whose brightness sets the noise), C42 (one curve, or one per color), C13 (how the noise is measured) |
| H3 (touching pixels) | **Reads** | C37 claims 18 and 20, together with H1. C89 unclear, for green pixels |
| H5 (single frame, no defect list) | Does not read | Its limits are what keep out C21, C31a, C41, C65, C73, C74, C96 |
| H6 (noise reduction reads replaced values) | **Unclear** | C72, on noise reduction alone. C2 does not read, by its gain-based threshold only |
| All together | **Reads** | C37, through H1, H3 and H4. No other patent reads on the combination |

**Changes that move away from these claims.** Each is a proposal for a person to weigh, and a changed design
needs its own check.

| Change | Patents | Cost |
|---|---|---|
| H1: take the expected noise from the same-color neighbors, never from the candidate | C72 | None expected |
| H1, H2: one rule, one noise curve and one window for all three colors; find same-color pixels by testing each place, not from a pattern per color | C42 | Small, if the colors' noise is alike |
| H4: say that the median leaves out the hot pixel; never replace from a gradient | C91, C75 | None |
| H3: look only at touching pixels of **another** color | C89 | Needs a trial |
| H3: leave it out, or run it before H1 so that no pixel is first "defective" and then "correct" | C37 | Leaving it out costs detail. Whether the order is enough is a legal question |
| H2: measure noise from the spread of the pixel values themselves, not from differences between pixels | C13 | Needs a trial: smooth shading then counts as noise. Applies to noise reduction too |
| H6: weights that fade smoothly, with no cutoff | C72 | Noise reduction's own design |

**Limits to keep:** no dark-pixel test (C21, C96); no second test on the next-brightest neighbor or for hot
pairs (C40, C38); no noise level from ISO or gain (C2, C70); no stored positions (several).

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
"f." filing. Term end is Google Patents' "adjusted expiration" where marked "(adjusted)", and
otherwise its "anticipated expiration" or filing + 20 years; earlier notes' Google dates are marked
"(G)". For a lapsed row it is the date the term would have ended. Applications (A) are not
enforceable; a grant may exist.

**Checked** names who settled the Status. "carried" = Status taken from an earlier note's Google
Patents lookup; those pages were fetched again for their claims and showed the same.

### Named leads

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| C1 | US8854511B2; claims (read in an [earlier note](x-trans-demosaicing-patents.md#rows-8-9-10-12-and-14-fujifilm-verdict-does-not-read-status-not-checked)) need stored coordinates of a defective pixel and a correction pattern | Fujifilm | pri. 2011-09-29; f. 2014-03-26 (continuation of a 2012-06-21 PCT) | 2032-06-21 | H4, H5 | [link](https://patents.google.com/patent/US8854511B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C2 | US7929798B2; same-color average using "previously de-noised" values ([earlier row 13](x-trans-noise-reduction-patents.md#other-options), claims read) | Micron | 2005-12-07 | 2027-09-20 (G) | H6 | [link](https://patents.google.com/patent/US7929798B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried; same on refetch for claims, 2026-12-31 |
| C3 | US7580589B2; corrects defective pixels and filters Gaussian noise in one pass; threshold from estimated noise deviation | STMicroelectronics | pri. 2004-06-08; f. 2005-06-08 | 2027-10-14 (adjusted) | H1, H2, H6 | [link](https://patents.google.com/patent/US7580589B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C4 | US10984504B2; demosaicing with angle compensation and hot and warm pixel correction from neighbors | Intel | pri. and f. 2019-06-26 | 2039-11-07 (adjusted) | H1, H4 | [link](https://patents.google.com/patent/US10984504B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 (page read before this session) |

### Found by element, filing date of 2005 or later seen or implied

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| C5 | US8571346B2; on-the-fly detection, no cross-color data | NVIDIA | 2005-10-26 (from a citation table) | 2028-04-27 (adjusted) | H1, H4, H5 | [link](https://patents.google.com/patent/US8571346B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C6 | US9129393B2; Bayer: replaces a pixel only when it exceeds other colors' means and its own color's mean does not ([earlier row 20](x-trans-noise-reduction-patents.md#other-options), claims read) | STMicroelectronics | 2011-03-15 / 2012-03-15 | 2032-12-03 (G) | H3, H4 | [link](https://patents.google.com/patent/US9129393B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried; same on refetch, 2026-12-31 |
| C7 | US9094565B2; impulse noise removal on Bayer data, adaptive median, thresholds by noise level ([earlier row C5](noise-reduction-design-patents.md#other-in-force-rows-does-not-read)) | Analog Devices | 2012-03-28 | 2032-12-30 (G) | H1, H4 | [link](https://patents.google.com/patent/US9094565B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried; same on refetch, 2026-12-31 |
| C8 | CN112884667B; a pixel outside its neighbors' range is a dead pixel, inside same-channel noise reduction (earlier row 5) | Hunan Xingxin | 2021-02-04 | 2041-02-04 (G) | H1, H6 | [link](https://patents.google.com/patent/CN112884667B/en) | **In force** | agent (Google Patents), 2026-12-28, carried; same on refetch, 2026-12-31 |
| C9 | US9088740B2; CFA raw: same-color neighbors split at the largest jump, then median or mean ([earlier row S1](noise-reduction-design-patents.md#candidates)) | Himax Imaging | 2013-06-21 | 2034-01-10 (G) | H4, H6 | [link](https://patents.google.com/patent/US9088740B2/en) | **In force** | agent (Google Patents), 2026-12-28, carried; same on refetch, 2026-12-31 |
| C10 | US8259198B2; defective pixels by counting same-color gradients against a threshold with a noise part | Apple | 2009-10-20 ([EPO](https://data.epo.org/publication-server/rest/v1.2/patents/EP2491710NWA1/document.html)) | 2030-08-21 (adjusted) | H1, H2, H4 | [link](https://patents.google.com/patent/US8259198B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C11 | US8330772B2; raw front end with dynamic defect correction and edge-adaptive gradients | Apple | pri. 2009-10-20; f. 2010-05-28 | 2030-05-28 (adjusted) | H1 | [link](https://patents.google.com/patent/US8330772B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C12 | US8872946B2; raw processing with defective pixel logic and noise statistics | Apple | pri. and f. 2012-05-31 | 2032-08-17 (adjusted) | H1, H2 | [link](https://patents.google.com/patent/US8872946B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C13 | US8953882B2; determining noise statistics of image data | Apple | pri. and f. 2012-05-31 | 2033-04-02 (adjusted) | H2 | [link](https://patents.google.com/patent/US8953882B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C14 | US10868985B2; bright "popping" pixel: value minus neighbors' maximum over a threshold; highlight check; defect history across frames | Apple | pri. 2015-09-04; f. 2019-10-04 | 2035-09-04 | H1, H3 | [link](https://patents.google.com/patent/US10868985B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C15 | US10440299B2, defect history, sibling of C14 | Apple | pri. and f. 2015-09-04 | 2036-01-09 (adjusted) | H1 | [link](https://patents.google.com/patent/US10440299B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C16 | US10554914B1; confidence values for correcting pixel defects | Apple | pri. and f. 2018-08-10 | 2038-08-10 | H1, H4 | [link](https://patents.google.com/patent/US10554914B1/en) | **In force** | agent (Google Patents), 2026-12-31 (the earlier "B2" number gave HTTP 404) |
| C64 | US10951843B2, continuation of C16's application 16/101,154 | Apple | pri. 2018-08-10; f. 2020-01-03 | 2038-08-10 | H1, H4 | [link](https://patents.google.com/patent/US10951843B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C17 | US9787922B2; preprocessing of patterned defect pixels | Apple | pri. and f. 2015-08-31 | 2035-11-27 (adjusted) | H4 | [link](https://patents.google.com/patent/US9787922B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C18 | US11589035B1; dynamic defects on quad-color sensors | Apple | pri. and f. 2022-01-18 | 2042-01-18 | H1 | [link](https://patents.google.com/patent/US11589035B1/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C19 | US8098304B2; defective if it differs from all neighbors by more than thresholds; same color | Zoran; now Qualcomm and CSR Technology | pri. 2003-07-07; f. 2008-02-26 | 2024-04-29 (adjusted) | H1, H4, H5 | [link](https://patents.google.com/patent/US8098304B2/en) | **Expired (term)** | agent (Google Patents), 2026-12-31 |
| C20 | US8885077B2; edge-preserving defect correction, mean plus deviation thresholds | AltaSens; now Samsung | pri. and f. 2013-01-07 | 2033-06-13 (adjusted) | H1, H3 | [link](https://patents.google.com/patent/US8885077B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C21 | US9124832B2, continuation of the C20 line | AltaSens; now Samsung | pri. 2013-01-07; f. 2014-10-13 | 2033-01-07 | H1, H3 | [link](https://patents.google.com/patent/US9124832B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C22 | US8902336B2, same with several exposures | AltaSens; now Samsung | pri. and f. 2013-01-30 | 2033-09-02 (adjusted) | H1 | [link](https://patents.google.com/patent/US8902336B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C23 | US8576309B2; same-color maximum and second maximum as thresholds, edge judgment (from its Japanese text) | Sony Semiconductor Solutions | pri. 2009-11-02; f. 2010-10-13 | 2031-08-03 (adjusted) | H1, H3 | [link](https://patents.google.com/patent/US8576309B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C24 | JP5655355B2, Japanese member of C23 ([CN102055917A](https://patents.google.com/patent/CN102055917A/en) is the Chinese application) | Sony | pri. 2009-11-02; f. 2010-04-01 (JP2010085351A) | 2030-04-01 | H1, H3 | [link](https://patents.google.com/patent/JP5655355B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C25 | US9030579B2; defect value corrected with other-color ratios (defect positions may be learned or given) | Canon | pri. 2011-08-09; f. 2012-08-07 | 2032-08-07 | H3, H4 | [link](https://patents.google.com/patent/US9030579B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C26 | US8441546B2; isolated points judged with same- and other-color neighbors | Olympus | pri. 2008-02-07; US f. 2010-08-06 | 2029-07-15 (adjusted) | H1, H3 | [link](https://patents.google.com/patent/US8441546B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C27 | US9179038B2; same-color thresholds | Sony Semiconductor Solutions | pri. 2011-03-30; f. 2012-03-21 | 2033-06-29 (adjusted) | H1 | [link](https://patents.google.com/patent/US9179038B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C28 | US8134616B2, US member of [EP 2101487](https://data.epo.org/publication-server/rest/v1.2/patents/EP2101487NWA3/document.html): highest and second-highest same-color values; other-color pixels also read | Victor (JVC); now JVCKenwood | pri. 2008-03-12; US f. 2008-09-29; EP f. 2008-10-09 | US 2029-12-01 (adjusted); EP 2028-10-09 | H1, H3 | [link](https://patents.google.com/patent/US8134616B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C29 | EP2721810B1; two-stage defect compensation on raw images | Fraunhofer-Gesellschaft | pri. and f. 2011-07-11 | 2031-07-11 | H4, H5 | [link](https://patents.google.com/patent/EP2721810B1/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C30 | US7920186B2; quick test against a neighbor with thresholds by visibility | Qualcomm | pri. 2006-01-19; f. 2006-08-18 | 2029-11-10 (adjusted) | H1 | [link](https://patents.google.com/patent/US7920186B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C31a | US8063957B2; dynamic detection that feeds static correction by stored coordinates | Qualcomm | pri. and f. 2006-03-24 | 2030-01-08 (adjusted) | H1, H5 | [link](https://patents.google.com/patent/US8063957B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C31b | US8860851B2, continuation of C31a | Qualcomm | pri. 2006-03-24; f. 2011-10-06 | 2026-09-19 (adjusted) | H1, H5 | [link](https://patents.google.com/patent/US8860851B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C32 | US8035704B2; hot pixel when it exceeds a sum from same-color neighbors, with a proportional and a constant threshold term | Aptina | pri. and f. 2008-01-03 | 2030-08-12 (adjusted) | H1, H4 | [link](https://patents.google.com/patent/US8035704B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C33 | US8026964B2; correction by the conditions the image was taken in | Aptina | pri. and f. 2008-07-08 | 2030-02-16 (adjusted) | H2 | [link](https://patents.google.com/patent/US8026964B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C34a | US8208044B2; bad pixel clusters by correlation with pattern masks | Qualcomm | pri. and f. 2008-09-18 | 2030-07-08 (adjusted) | H4 | [link](https://patents.google.com/patent/US8208044B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C34b | US8971659B2; bad pixel cluster detection | Qualcomm | pri. and f. 2008-08-05 | 2033-01-26 (adjusted) | H4 | [link](https://patents.google.com/patent/US8971659B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C35 | US8503819B2; candidate defects compared with window averages, edge-aware | Quanta | pri. 2007-11-20; f. 2008-01-08 | 2032-06-07 (adjusted) | H1, H3 | [link](https://patents.google.com/patent/US8503819B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C36 | US8351696B2; correcting defective pixels from other color channels | Foveon; now Sigma | pri. 2010-09-17; f. 2010-12-06 | 2031-09-01 (adjusted) | H4 | [link](https://patents.google.com/patent/US8351696B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C37 | US9077873B2; detector of single-color pixels in flat areas | STMicroelectronics | pri. 2011-12-23; f. 2012-12-20 | 2033-04-22 (adjusted) | H1, H3 | [link](https://patents.google.com/patent/US9077873B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C38 | US8036483B2; couplet defects preprocessed before a main filter | STMicroelectronics | pri. 2006-05-29; f. 2007-05-25 | 2030-02-16 (adjusted) | H4 | [link](https://patents.google.com/patent/US8036483B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C39 | US7796806B2 (and application US20080075354A1); second-highest neighbor plus threshold | Nokia; now WSOU Investments | pri. and f. 2006-09-25 | 2029-07-11 (adjusted) | H1 | [link](https://patents.google.com/patent/US7796806B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C40 | US8154632B2; hot and cold pixels against nearest neighbors with a bias function | Lifesize, now Enghouse | pri. and f. 2009-08-24 | 2030-10-13 (adjusted) | H1 | [link](https://patents.google.com/patent/US8154632B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C41 | US10404931B2; method for detecting defective pixels | Safran Electronics and Defense | pri. 2014-11-07; f. 2015-11-05 | 2035-11-05 | H1 | [link](https://patents.google.com/patent/US10404931B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C42 | US12244979B2; thresholds by pixel color and location against nearest neighbors | Texas Instruments | provisional 2022-07-28; f. 2022-11-09 ([gazette](https://patentsgazette.uspto.gov/week09/OG/html/1532-1/US12244979-20250304.html)) | 2043-03-25 (adjusted) | H1 | [link](https://patents.google.com/patent/US12244979B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C43 | US12272041B1; on-the-fly statistical distance test in a cell | TriEye ([gazette](https://patentsgazette.uspto.gov/week14/OG/html/1533-2/US12272041-20250408.html)) | pri. and f. 2024-01-31 | 2044-01-31 | H1, H2 | [link](https://patents.google.com/patent/US12272041B1/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C44 | US12432338B1; dynamic defect detection with gain and temperature | Fairchild Imaging; now BAE Systems Imaging Solutions | pri. and f. 2024-05-20 | 2044-05-20 | H1 | [link](https://patents.google.com/patent/US12432338B1/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C45 | US12634601; on-the-fly correction, threshold from noise (the noise detail may be from another document) | SRI International | pri. 2021-03-25; f. 2022-03-23 | 2042-09-19 (adjusted) | H2 | [link](https://patents.google.com/patent/US12634601B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C46 | US10003758B2; digital raw frames: a de-noiser, a defective value corrector, then a second de-noiser | Microsoft Technology Licensing | pri. and f. 2016-05-02 | 2036-05-06 (adjusted) | H4, H6 | [link](https://patents.google.com/patent/US10003758B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C47 | WO2024136089A1 (A); hot pixel replaced by the Nth maximum, thresholds by local brightness | Samsung | pri. 2022-12-20; f. 2023-10-26 | not applicable (application) | H1, H4 | [link](https://patents.google.com/patent/WO2024136089A1/en) | | status ambiguous: Google shows "Ceased" for the international application, 2026-12-31; no family member listed in the part read |
| C48 | CN110891172B; 5x5 sorted window, correction from median and extremes | Shanghai Fullhan Microelectronics | pri. and f. 2019-12-31 | 2039-12-31 | H1, H4 | [link](https://patents.google.com/patent/CN110891172B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C49 | CN107248147B; raw defects against same-color maximum or minimum on the row plus threshold | SmartSens Technology (Shanghai) | pri. and f. 2017-06-07 | 2037-06-07 | H1 | [link](https://patents.google.com/patent/CN107248147B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C50 | CN101060643B; reference from other-color neighbors, adaptive same-color threshold | Peking University Shenzhen Graduate School | pri. and f. 2006-04-17 | 2026-04-17 | H1, H3 | [link](https://patents.google.com/patent/CN101060643B/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C51 | KR100780224B1; defects told from edges by same-color neighbor differences | Samsung Electro-Mechanics (original) | pri. and f. 2006-05-11 | 2026-05-11 | H1, H3 | [link](https://patents.google.com/patent/KR100780224B1/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C52 | KR20110079317A (A); edge-directed signals in a Bayer kernel | Dongbu HiTek | pri. and f. 2009-12-31 | not applicable (application) | H3 | [link](https://patents.google.com/patent/KR20110079317A/en) | | status does not map: Google shows "Withdrawn" (deemed withdrawn 2015-02-01, no examination request), 2026-12-31 |
| C53 | US8111307B2, grant of [US20100104209A1](https://patents.google.com/patent/US20100104209A1/en); defects in a color and panchromatic mosaic | OmniVision (from Kodak) | pri. and f. 2008-10-25 | 2030-05-13 (adjusted) | H1 | [link](https://patents.google.com/patent/US8111307B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C54 | US8054348, rank clipping (left out of an [earlier note](x-trans-noise-reduction-patents.md#open-uncertainties) by judgment) | MegaChips | pri. 2008-03-24; f. 2009-02-27 | 2030-06-24 | H1, H3, H4 | [link](https://patents.google.com/patent/US8054348B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C65 | JP6095350B2: defective pixel addresses from two images, stored | Canon | pri. and f. 2012-12-11 | 2032-12-11 | H5 | [link](https://patents.google.com/patent/JP6095350B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C66 | US12348885B2: a faulty pixel replaced by a weighted average from two overlapping regions | Gentex | pri. 2022-07-20; f. 2023-07-14 | 2043-10-22 (adjusted) | H4 | [link](https://patents.google.com/patent/US12348885B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C67 | CN107016669B: suspected dead pixel from sorted-block median and reference differences | Rockchip | pri. and f. 2017-03-27 | 2037-03-27 | H1 | [link](https://patents.google.com/patent/CN107016669B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C68 | KR101444850B1: direction-of-least-difference estimate, flag, pattern-weighted correction | Samsung Techwin, Yonsei University | pri. and f. 2010-01-11 | 2030-01-11 | H1, H4 | [link](https://patents.google.com/patent/KR101444850B1/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C69 | KR100762586B1: ratio to a trimmed same-color average, replaced by it | LG Electronics (original) | pri. and f. 2006-01-16 | 2026-01-16 | H1, H4 | [link](https://patents.google.com/patent/KR100762586B1/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C70 | US10404930B2: bad pixel replaced, others blended with the compensated value; local and global noise | Samsung | pri. 2014-11-13; f. 2015-11-12 | 2036-10-02 (adjusted) | H1, H2, H6 | [link](https://patents.google.com/patent/US10404930B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C71 | US12713149B2: isotropic and directional dispersion tests | Arm | pri. 2023-11-30; f. 2024-11-22 | 2044-11-22 | H1, H3 | [link](https://patents.google.com/patent/US12713149B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C72 | US10417747B2: range from a noise value derived from the pixel value | Varex | pri. and f. 2017-11-22 | 2038-02-27 (adjusted) | H1, H2 | [link](https://patents.google.com/patent/US10417747B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C73 | US9420206B2: several detection methods combined, with a stored defect list | Canon | pri. 2010-08-19; f. 2015-04-28 | 2031-08-11 | H1 | [link](https://patents.google.com/patent/US9420206B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C74 | US9762827B2: kernel test around a stored representative coordinate | Samsung | pri. 2014-11-17; f. 2015-10-20 | 2035-10-20 | H4, H5 | [link](https://patents.google.com/patent/US9762827B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C75 | US12684261B2: defect-level grade map, correction of selected grades | Samsung | pri. 2023-03-28; f. 2024-01-18 | 2044-04-13 (adjusted) | H1 | [link](https://patents.google.com/patent/US12684261B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C76 | US12519926B2: static defect detection from selected images | SK Hynix | pri. 2023-08-07; f. 2024-01-10 | 2044-04-22 (adjusted) | H1 | [link](https://patents.google.com/patent/US12519926B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C77 | US9779490B2: median of gradient-extrapolated candidates using another color's gradient | Imagination Technologies | pri. 2013-12-18; f. 2014-12-16 | 2034-12-16 | H3, H4 | [link](https://patents.google.com/patent/US9779490B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C78 | [US20050248671A1](https://patents.google.com/patent/US20050248671A1/en) (A): other-color plausibility check | Dialog Semiconductor | pri. 2004-05-07; f. 2004-06-03 | not applicable | H3 | [link](https://patents.google.com/patent/US20050248671A1/en) | **Abandoned** | agent (Google Patents), 2026-12-31 |
| C79 | CN104463891B: directional median-gradient detection | Xidian University | pri. and f. 2014-12-22 | 2034-12-22 | H1, H4 | [link](https://patents.google.com/patent/CN104463891B/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C80 | CN1893618B, Chinese relative of C81 | Samsung | pri. 2005-04-27; f. 2006-04-27 | 2026-04-27 | H1 | [link](https://patents.google.com/patent/CN1893618B/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C81 | US7671909B2: thresholds on neighbor differences and average variance | Samsung | pri. 2005-04-27; f. 2006-04-26 | 2028-10-21 (adjusted) | H1, H4 | [link](https://patents.google.com/patent/US7671909B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C82 | CN101198965A (A), relative of C57 | Cypress | pri. 2005-04-20; f. 2006-03-17 | not applicable | H3 | [link](https://patents.google.com/patent/CN101198965A/en) | | status does not map: Google shows "Withdrawn", 2026-12-31 |
| C83 | US20100141810A1 (A): voting over several images | ProImage | pri. and f. 2008-12-04 | not applicable | H1 | [link](https://patents.google.com/patent/US20100141810A1/en) | **Abandoned** | agent (Google Patents), 2026-12-31 |
| C84 | CN112365435B: same-channel 5x5 normal range, edge-directed repair | Tianjin University Marine Technology Research Institute | pri. and f. 2019-07-25 | 2039-07-25 | H1, H4 | [link](https://patents.google.com/patent/CN112365435B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C85 | CN108965749B: color-difference compensation, texture-dependent threshold | SmartSens Technology (Shanghai) | pri. and f. 2018-08-16 | 2038-08-16 | H1, H3 | [link](https://patents.google.com/patent/CN108965749B/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C86 | US8164660B2: second-color pixels estimated as first color, in one row | OmniVision | pri. and f. 2008-10-28 | 2031-01-17 (adjusted) | H1, H3 | [link](https://patents.google.com/patent/US8164660B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C87 | US7649555B2: dead pixel flags by row, then block | Mila (from MtekVision) | pri. and f. 2006-10-02 | 2027-11-29 (adjusted) | H1, H4 | [link](https://patents.google.com/patent/US7649555B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C88 | US8754964B2: stored defect types and correction tables | Canon | pri. 2009-08-07; f. 2010-07-16 | 2031-07-10 (adjusted) | H5 | [link](https://patents.google.com/patent/US8754964B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C89 | EP4241438B1: same-color difference, absolute and weighted-neighbor thresholds | Goodix | pri. and f. 2022-01-12 | 2042-01-12 | H1 | [link](https://patents.google.com/patent/EP4241438B1/en) | **In force** | agent (Google Patents), 2026-12-31; the page's events also show national lapses, so a person should check the EPO register |
| C90 | US20240323558A1 (A), US member of C89 | Goodix | pri. and f. 2022-01-12 | not applicable | H1 | [link](https://patents.google.com/patent/US20240323558A1/en) | | status pending on Google Patents, 2026-12-31 |
| C91 | US12776013B2: anomalous pixels replaced from a gradient or the median | Teledyne FLIR | pri. 2023-01-12; f. 2024-01-05 | 2044-08-14 (adjusted) | H1, H4 | [link](https://patents.google.com/patent/US12776013B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C92 | US20080266429A1 (A): defect probability over several images | Texas Instruments | pri. 2007-04-30; f. 2007-06-28 | not applicable | H1 | [link](https://patents.google.com/patent/US20080266429A1/en) | **Abandoned** | agent (Google Patents), 2026-12-31 |
| C93 | US7929030B2: defective pixel correction | Fujifilm | pri. 2007-03-30; f. 2008-03-07 | 2029-07-30 (adjusted) | H4 | [link](https://patents.google.com/patent/US7929030B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C94 | US8335391B2: target pixel noise reduction | Socionext | pri. 2006-11-15; f. 2007-11-08 | 2031-09-16 (adjusted) | H4, H6 | [link](https://patents.google.com/patent/US8335391B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C95 | EP2373048B1, European relative of C63f | LG Innotek | pri. 2008-12-26; f. 2009-08-28 | 2029-08-28 | H4 | [link](https://patents.google.com/patent/EP2373048B1/en) | **In force** | agent (Google Patents), 2026-12-31; the page's events also show national lapses |
| C96 | US7683948B2: replacement by pixel color, brightness and flatness | NXP (from Freescale) | pri. and f. 2005-03-31 | 2027-12-09 (adjusted) | H1, H4 | [link](https://patents.google.com/patent/US7683948B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C97 | US9131196B2 (application US20130329098A1): correction with neighboring pixels | Apple | pri. 2012-05-31; f. 2012-12-21 | 2033-01-27 (adjusted) | H1, H4 | [link](https://patents.google.com/patent/US9131196B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C98 | WO2012116862A1 (A): hot pixels recognized from the statistics of normal pixels | Paul Scherrer Institute | pri. 2011-03-03; f. 2012-01-27 | not applicable (application) | H1, H2 | [link](https://patents.google.com/patent/WO2012116862A1/en) | | status does not map: Google shows "Ceased" (no national phase entry), 2026-12-31 |

Not in force on Google Patents, 2026-12-31, from the same citation leads:
[US8164661](https://patents.google.com/patent/US8164661B2/en) (Samsung, defects and noise with
thresholds from a noise variance, H2, H6; fee lapse), [US8023010](https://patents.google.com/patent/US8023010B2/en)
(MegaChips, brightness-scaled threshold, H1, H2; fee lapse),
[US8212899](https://patents.google.com/patent/US8212899B2/en) (Toshiba, ranked same-color
thresholds; fee lapse), [US9967481](https://patents.google.com/patent/US9967481B2/en) (Intel; fee
lapse), [US10021324](https://patents.google.com/patent/US10021324B2/en) (DJI, correction weights;
fee lapse), [US8537253](https://patents.google.com/patent/US8537253B2/en) (Canon; fee lapse),
[US9131174](https://patents.google.com/patent/US9131174B2/en) (Sony; fee lapse),
[US7667748](https://patents.google.com/patent/US7667748B2/en) (Hitachi Kokusai, highest two
same-color values with contrast and noise parameters, H1, H2; fee lapse).

Screened from the earlier "seen and not screened" list and from citation leads, and not given a row:

- Not in force on Google Patents, 2026-12-31: [US8164665](https://patents.google.com/patent/US8164665B2/en)
  (fee lapse; sensor control), [US8929651](https://patents.google.com/patent/US8929651B2/en) (fee
  lapse; flags anomalous pixels against neighbors, H1, H3),
  [US7263215](https://patents.google.com/patent/US7263215B2/en) (expired),
  [US7564491](https://patents.google.com/patent/US7564491B2/en) (fee lapse),
  [US8325253](https://patents.google.com/patent/US8325253B2/en) and
  [US7800662](https://patents.google.com/patent/US7800662B2/en) (fee lapse),
  [US7567278](https://patents.google.com/patent/US7567278B2/en) (fee lapse),
  [US20110013053](https://patents.google.com/patent/US20110013053A1/en) (abandoned),
  [JP5074564](https://patents.google.com/patent/JP5074564B2/en) (fee lapse),
  [EP1863272](https://patents.google.com/patent/EP1863272B1/en) (expired, 2026-05-29).
- Applications of patents that have rows: US20110043668 (C40), US20120019693 (C31b),
  US20100034481 (C34b), KR20110082428 (C68), KR20070075730 (C69), US20070091187 (C5).
- [US20080259190](https://patents.google.com/patent/US20080259190A1/en): STMicroelectronics noise
  filter, granted as US8013917, continuing a 2002 filing; term over by date (not fetched as grant).
- [CN116896688](https://patents.google.com/patent/CN116896688A/en): Bayer downscaling, not defect
  handling. [CN107613229](https://patents.google.com/patent/CN107613229A/en): application rejected
  (Google "Ceased"); stored defect positions from gray-card shots.
- Not fetched, term over by date alone (filed or published before 2006): US20030001078,
  US20020196354 and US20060012695 (2001 priority), EP1487193, JP4388909 (2005-04 priority),
  JP2005223796, CN1303071. EP1781017, the European relative of C5, was not fetched.

### Older grants, and numbers first seen as titles

The first draft listed these without filing dates. Each now has its status.

| # | Patent | What it may touch | Link | Status | Checked |
|---|---|---|---|---|---|
| C55a | US7893972B2, continuation of C55b: same-color maximum of eight (Aptina; f. 2006-11-14, adjusted expiration 2023-11-29) | H1, H4 | [link](https://patents.google.com/patent/US7893972B2/en) | **Expired (term)** | agent (Google Patents), 2026-12-31 |
| C55b | US7202894B2, parent (Aptina; f. 2002-06-04, adjusted expiration 2024-06-29) | H1, H4 | [link](https://patents.google.com/patent/US7202894B2/en) | **Expired (term)** | agent (Google Patents), 2026-12-31 |
| C56 | US7015961B2: defect correction with demosaicing (Aptina; f. 2002-08-16, adjusted 2024-08-24) | H1, H4 | [link](https://patents.google.com/patent/US7015961B2/en) | **Expired (term)** | agent (Google Patents), 2026-12-31 |
| C57 | US7313288B2: correction using other-color neighbors (Semiconductor Components Industries; f. 2005-04-20, adjusted 2026-04-25) | H3, H4 | [link](https://patents.google.com/patent/US7313288B2/en) | **Expired (term)** | agent (Google Patents), 2026-12-31 |
| C58 | US7034874B1: outliers among same-color pixels, thin lines (Biomorphic VLSI; f. 2003-06-11, expiration 2023-06-11) | H1, H3 | [link](https://patents.google.com/patent/US7034874B1/en) | **Expired (term)** | agent (Google Patents), 2026-12-31 |
| C59 | US6724945B1: median of same-color neighbors above a threshold (HP; f. 2000-05-24, expiration 2020-05-24) | H4 | [link](https://patents.google.com/patent/US6724945B1/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C60 | US7471820B2: defect correction (Aptina; pri. 2004-08-31, f. 2005-08-24, adjusted 2026-11-17) | H1 | [link](https://patents.google.com/patent/US7471820B2/en) | **Expired (term)** | agent (Google Patents), 2026-12-31 |
| C61a | US8817135B2, divisional or continuation of C61b: cluster defects (Micron; pri. 2005-08-03, f. 2011-05-20, adjusted expiration 2027-03-05) | H4 | [link](https://patents.google.com/patent/US8817135B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C61b | US7969488B2: cluster defects (Micron; f. 2005-08-03, adjusted expiration 2028-05-27) | H4 | [link](https://patents.google.com/patent/US7969488B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C62 | US8310570B1: repairing defective pixels (Marvell, now Cavium; f. 2009-10-07, adjusted 2030-11-01, lapsed 2020-12-21) | H4 | [link](https://patents.google.com/patent/US8310570B1/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C63a | US8897592B2: correcting a defect pixel (Samsung Display; f. 2011-08-04, lapsed 2022-11-25) | H4 | [link](https://patents.google.com/patent/US8897592B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C63b | US7590301B2: chroma-signal detection of defective pixels, edge-aware (iCatch; pri. 2005-07-07, f. 2006-02-02, adjusted 2027-12-30) | H1, H3 | [link](https://patents.google.com/patent/US7590301B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C63c | US7542082B2: correcting a defective pixel (Canon; pri. 2004-03-30, f. 2005-03-22, adjusted 2026-12-08) | H4 | [link](https://patents.google.com/patent/US7542082B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31; Google's label is "Expired - Fee Related" |
| C63d | US7929032B2: correcting a defective pixel (Canon; pri. 2004-03-30, f. 2009-04-30, adjusted 2025-05-25) | H4 | [link](https://patents.google.com/patent/US7929032B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C63e | US8085322B2: defect pixel correction circuit (Socionext; pri. 2006-10-30, f. 2007-10-18, adjusted 2030-02-17) | H4 | [link](https://patents.google.com/patent/US8085322B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C63f | US8913163B2: bad block locations stored from several frames (LG Innotek; pri. 2008-12-26, f. 2009-08-28, adjusted 2031-11-24) | H4 | [link](https://patents.google.com/patent/US8913163B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C63g | US9807324B2: good, weak, bad labels from full-channel and same-channel counts (Zhaoxin and Glenfly, from VIA; pri. 2015-08-31, f. 2015-12-17, adjusted 2036-01-06) | H1, H3 | [link](https://patents.google.com/patent/US9807324B2/en) | **In force** | agent (Google Patents), 2026-12-31 |
| C63h | US9578320B1: defect correction in sensor outputs (Marvell, now Cavium; pri. 2014-01-03, f. 2014-12-15, adjusted 2035-01-21) | H4 | [link](https://patents.google.com/patent/US9578320B1/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-31 |
| C63i | US8976161B2: Apple image processing (pri. and f. 2012-03-01, adjusted 2033-01-06) | H1 | [link](https://patents.google.com/patent/US8976161B2/en) | **In force** | agent (Google Patents), 2026-12-31 |

Expired by term (filing date + 20 years is in the past; adjustments not read), needing no check:

- [EP 1401196](https://data.epo.org/publication-server/rest/v1.2/patents/EP1401196NWA1/document.html),
  Agilent, filed 2003-05-15: other-color gradients (H3).
- [US 7,283,164](https://patents.google.com/patent/US7283164B2/en), the US member of that family; the
  EP prints the US priority as application 246124 of 2002-09-18. That this is the US patent's own
  application is assumed (H1, H3, H4).
- [EP 1594308](https://data.epo.org/publication-server/rest/v1.2/patents/EP1594308NWA1/document.html),
  Dialog, filed 2004-05-07: other-color plausibility check (H3). Its US application
  [US20050248671A1](https://patents.google.com/patent/US20050248671A1/en) is abandoned (C78).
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

Each patent in force has a verdict (**Reads**, **Does not read** or **Unclear**) or is marked deferred. "Met"
and "not met" compare the claim's words with [Planned design](#planned-design), and nothing more. Each entry
says what its text is:

- **Exact text, OCR:** read from page images of the USPTO's PDF.
- **Exact text, in short quotes given by the fetch tool:** the tool quotes the page in pieces of up to 125
  characters. The pieces were not compared with the page images.
- **Paraphrase:** the tool's summary. It can drop or blur a limitation. It is used only where every
  independent claim needs something the design plainly lacks. Check the exact text before relying on one.

Most claims here name no camera, or are methods, so desktop software is not outside them for that reason.
Where a claim needs a sensor, a circuit or a Bayer pattern, the entry says so.

### C29, EP2721810B1 (Fraunhofer), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1 and 9 both need a second compensation
outside the camera housing, after decompression, at a transmitted defect position. The design has one
replacement, no compression and no stored position (H4, H5).

Source: [Google Patents](https://patents.google.com/patent/EP2721810B1/en), 2026-12-31. Independent
claims 1 and 9. **Paraphrase.** Google's status is one value for the European publication; national
validations were not checked.

- Claim 1 (camera apparatus): a sensor in a housing captures a raw image with a defect pixel position;
  a compensator in the housing interpolates it; the compressed result and the defect position go to a
  processor outside the housing, which after decompression discards the interpolated value and
  replaces it by a second compensation of higher complexity.
- Claim 9: the method form.

### C31a, US8063957B2 (Qualcomm), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1, 11 and 17 need static correction from
stored coordinates, switched off and on again; claims 23 to 25 need an image made that way; claim 26
needs the stored coordinate structure. The design stores no coordinates (H5).

Source: [Google Patents](https://patents.google.com/patent/US8063957B2/en), 2026-12-31. Independent
claims 1, 11, 17, 23, 24, 25 and 26. **Paraphrase.**

- Claim 1 (method): disable static bad pixel correction; run dynamic detection on pixels of a
  controlled image; store value and coordinates of detected bad pixels only; re-enable static
  correction and apply it to those stored pixels.
- Claims 11 and 17: circuit and device for the same. Claims 23 to 25: an image with corrected pixels
  produced that way, receiving it, transmitting it. Claim 26: a medium storing the coordinate and
  value data structure.

### C34b, US8971659B2 (Qualcomm), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/US8971659B2/en),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Independent claims 1 and 10 (methods),
13, 18 and 24 (systems), 27 and 28 (program media).

- All seven: "providing a color associated with the first test pixel to a lookup table", to retrieve a
  threshold or limits: **not met**. H1 computes its limit from the brightest neighbor and the noise, and no
  color selects it.
- All but claim 10: a decision on "a first test pixel and a second test pixel", or "two test pixels", as a
  cluster: **not met**. H1 judges one pixel at a time.
- Claim 10 can end at one pixel, but first tests it against a cluster with its nearest neighbors, and only
  then against "an extended group of pixels": **not met**. H1 has one window.

**Keep it so:** if the noise curve is kept as a table, do not look it up by the candidate's color and value.

### C36, US8351696B2 (Foveon, now Sigma), in force

**Verdict: Does not read** (from the paraphrase only). All eight independent claims need a replacement
value computed from other color channels. H4 uses only the pixel's own color.

Source: [Google Patents](https://patents.google.com/patent/US8351696B2/en), 2026-12-31. Independent
claims 1, 3, 5, 7, 10, 12, 14 and 16. **Paraphrase.** Each replaces a defective value in one color
channel from one or two other channels that are good there, using the average (or weighted average)
of color differences (claims 1 to 7) or color ratios (claims 10 to 16) over neighbors.

### C37, US9077873B2 (STMicroelectronics), in force

**Verdict: Reads** on claims 18 and 20, through H1 followed by H3. Source: USPTO PDF, 2026-12-31, **exact
text, OCR** from page images. Independent claims 1 (apparatus), 11 (system), 16 (program medium), 18
(method), 20 (apparatus) and 21 (method). The term runs to 2033-04-22 (adjusted).

| Claim 18 | Design |
|---|---|
| "determining initially that a single-color pixel is defective in response to an image region in which the pixel is located" | Met by H1: one color per pixel, judged against the pixels within 2 pixels |
| "determining that the pixel forms a feature of the region" | Met by H3: a touching pixel is also raised above its own color nearby, so the brightness belongs to the scene |
| "determining that the pixel is correct in response to the pixel forming the feature of the region, wherein the feature includes a peak of the region or a valley of the region" | Met by H3, which then keeps the pixel. "Peak" is not defined in the claim. The description uses it as H3 does: "If it is detected that a signal peak is also present in the other channels, then no correction of the central pixel 470 is applied" |

- Claim 19, which depends on claim 18, adds that "pixels adjacent to the single-color pixel but belonging to
  other color channels of pixels are utilized in determining whether the single-color pixel is defective".
  H3 looks at touching pixels of any color, so this is close to it too.
- Claim 20 has "a detector", "a corrector" and "a determiner", where the corrector will "leave the pixel
  uncorrected in response to the determiner indicating that the pixel is correct": met by H1, H4 and H3, if
  software on a computer is "An apparatus". The description allows "hardware, software, firmware".
- Claims 1, 11, 16 and 21 need detecting "whether the pixel is located in a flat area or a non-flat area"
  and a "flat-type" or "non-flat-type correction": not met. Claims 1 and 16 also need a "noise curve", which
  H2 would meet.
- The description's own test is close to H1: "highVal=ringMax+(spikeCoeff*highStdDev)", the brightest
  same-color neighbor plus a multiple of the noise at that brightness. No independent claim recites it.

**Changes to consider, for a person to weigh:**

- Leave H3 out. This removes the match, but the trial in
  [ADR-0091](../adrs/0091-hot-pixels-are-found-in-each-photo-and-fixed.md) then flagged 4,690 pixels in one
  photo against 19 with it, so H1 would need another way to protect detail.
- Run H3 first, so that a pixel with a raised touching pixel is never a candidate. Nothing is then
  "initially" defective and later "correct". The result is the same, so whether this is enough is a legal
  question, not one of wording alone.

Earlier dates (priority here 2011-12-23): Agilent EP 1401196, published 2004-03-24, and Dialog EP 1594308,
published 2005-11-09, both on using other colors to tell detail from a defect.

### C38, US8036483B2 (STMicroelectronics), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/US8036483B2/en),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Independent claims 1 (method), 12
(system) and 23 (image sensor apparatus), with the same two filters.

- "a preliminary filtering operation which operates on couplet defects wherein two adjacent pixels in a given
  image plane are defective": **not met**. H1 judges single pixels, and two equally hot neighbors of one
  color hide each other.
- "ignoring the other defective pixel in the couplet, with the ignoring comprising not using a signal value
  of the other defective pixel": **not met**. H4's median takes in every same-color pixel within 2 pixels.
- "operating a main filter to perform a main filtering operation on a signal resulting from the preliminary
  filtering operation": plausibly met by H6, since the claim does not say what the main filter does.

**Keep it so:** a later step for hot pairs, placed before noise reduction, would come close to this claim.

### C39, US7796806B2 (Nokia, now WSOU), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (method), 12 (device) and 21 (means-plus-function), with the same mechanism.

- "removing ... at least singlet and couplet defects": not met. H1 compares with the brightest
  neighbor, so each of two equally hot same-color neighbors hides the other.
- "determining second order ranking values of all neighboring pixels ... a second maximum ranking
  value": not met. H1 uses the first maximum.
- "equating a value of said each pixel to said second maximum ranking value if a difference between
  said value and a predefined first threshold is larger than said second maximum ranking value": not
  met. H4 writes the median. With only three same-color neighbors (possible at the photo's edge) the
  median is the second maximum, but the condition still differs, and the claim covers "each pixel".
- Claims 12 and 21 also need "an image sensor module" or "means for capturing", which desktop software
  lacks.

### C40, US8154632B2 (Lifesize, now Enghouse), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1, 11, 21 and 25 to 30 (stage 1 had missed 29 and 30). The closest match to H1 in
this note: its description gives the first function as "ax+b", and says the method may run "on a home
computer with image processing software".

- Claim 1: "reading a highest value among nearest neighboring pixels", "performing a first function on
  the value of the second pixel", "if the value of the first pixel is higher than the first output
  value, determining that the first pixel is hot": met by H1 (factor times the brightest neighbor,
  plus a noise term), if the same-color pixels within 2 pixels are the "nearest neighboring pixels".
- "reading a next highest value", "performing a second function on the value of the third pixel", "if
  the value of the first pixel is higher than the second output value and the value of the second
  pixel is also higher than the second output value, determining that the first pixel is hot": **not
  met**. H1 has one test, on the brightest neighbor only.
- Claims 25 (system), 27 (medium) and 29 (camera) need the same second test. Claim 21 needs it and a
  cold test. Claims 11, 26, 28 and 30 detect cold pixels only, which H5 excludes.

**Keep it so:** do not add a second test against the next-brightest neighbor to catch hot pairs.

### C41, US10404931B2 (Safran), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 and 12 (methods) and 7 (device); claims 5 and 8 to 11 build on claims 1 or 7.

- "analysing results of the filterings intended to attenuate the acquisition noise" (claim 1; claims 7 and
  12 likewise look at a result of that processing): **not met**. H1 judges the values before noise
  reduction (H5).
- "incrementing a variable representing a number of detections of an unusual result for said pixel" and
  "when said variable reaches a first threshold representing a maximum number of unusual results": **not
  met**. The design counts nothing. The description lets the count be 1, but the counter is still claimed.

### C42, US12244979B2 (Texas Instruments), in force

**Verdict: Unclear** on "identifying a threshold function based on the color channel" and "identifying an
offset pattern of the one or more nearest-neighboring image pixels specific to a subset of color channels".
Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images. Independent claims 1 (method), 6
(subsystem with "a processing device" and "device memory") and 13 (system, with "a pixel corrector
component"), with the same steps. None names a color layout or a camera.

| Claim 1 | Design |
|---|---|
| "identifying a color channel of an image pixel in a frame" | Met: each pixel's own color is used |
| "identifying a threshold function based on the color channel" | **Unclear.** H1 has one rule for every color. But the design does not say whether the noise curve is measured for each color; if it is, the function depends on the color |
| "identifying one or more nearest-neighboring image pixels ... of the color channel of the image pixel" | Met by H1, if those within 2 pixels are "nearest-neighboring" |
| "applying the threshold function to the one or more nearest-neighbor image pixel values to obtain a threshold value" | Met by H1: factor times the brightest, plus noise |
| "determining whether a corresponding sensor pixel is defective based on a comparison of the image pixel to the threshold value" | Met by H1 |
| "wherein the identifying of the threshold function further includes identifying an offset pattern ... specific to a subset of color channels" | **Unclear.** H1's window is the same for all colors, but in X-Trans the same-color places inside it differ between green and red or blue, and code may keep a table of them |

- **Avoiding change:** state that one threshold rule, with one factor, one multiple and one noise curve,
  serves all three colors, and that the window is the same for all, with same-color pixels found by testing
  each place's color and not from a pattern kept for each color.
- Earlier dates (priority here 2022-07-28): darktable, 2011, a threshold on same-color neighbors; its X-Trans
  form, using the four nearest same-color places, in commits from 2016.

### C43, US12272041B1 (TriEye), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1 and 10 both need a cell shape chosen per
pixel by gradient analysis of sharp edges. H1's window is fixed and the design looks for no edges.

Source: [Google Patents](https://patents.google.com/patent/US12272041B1/en), 2026-12-31. Independent
claims 1 and 10. **Paraphrase.** Claim 1: on the fly, per pixel, select a cell shape of pixel-adjacent
pixels; find sharp edges by gradient analysis along linear sets in several directions and conform a
linear cell to them; statistical distribution analysis of the cell; allowed statistical distance as
the larger of an allowed deviation and a minimum distance; mark the pixel defective beyond it. Claim
10: system form.

### C44, US12432338B1 (Fairchild, now BAE Systems), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1, 8 and 18 all need an average that
excludes the maximum and minimum, and thresholds from the gap between the second-highest and
second-lowest neighbors. H1 uses the maximum itself and no average.

Source: [Google Patents](https://patents.google.com/patent/US12432338B1/en), 2026-12-31. Independent
claims 1, 8 and 18. **Paraphrase.** Circuitry (claim 1), image sensor (claim 8) and medium (claim 18):
average the neighbor values excluding maximum and minimum; set thresholds from that average and the
gap between the second-highest and second-lowest values; flag the pixel under correction when it
crosses one; correct it on that signal or a mapped-defect signal.

### C45, US12634601B2 (SRI International), in force

**Verdict: Does not read**, but claim 8 rests on one gap only. Source: USPTO PDF, 2026-12-31, **exact text,
OCR** from page images. Independent claims 1 (apparatus), 8 (method) and 16 (camera system).

- Claim 8, "configuring an image sensor with a pixel array": **not met**. The design is software that reads
  a finished file; it sets up no sensor.
- The rest of claim 8 is close to H1, H2 and H4: "a dynamic threshold range is based on amplitude levels of
  neighboring pixels", "create candidate pixel patterns for the neighboring pixels", and "when the pixel
  value of the pixel under analysis is outside the dynamic threshold range plus the fractional factor, ...
  substitute". H1 has an upper limit only, so "range" would be read one-sided. The description's example is
  "Smax+2.5*sqrt(Smax)", the brightest neighbor plus a noise multiple, with a median replacement.
- Claim 1 needs the sensor too, and "a dark current noise determined by" measurement or mathematics for "the
  pixel under analysis": not met. Claim 16 needs "a camera" and "a random telegraph noise detector, a dark
  current noise detector, and a pixel read noise detector": not met.

**Keep it so:** using H1 in software that runs a camera would need a new check.

### C48, CN110891172B (Fullhan), in force

**Verdict: Does not read** (from the paraphrase only). Claim 1, the only independent claim, needs six
detection units and a neural network judgment module. The design has one test and no network.

Source: [Google Patents](https://patents.google.com/patent/CN110891172B/en), 2026-12-31. One
independent claim. **Paraphrase of a machine translation.** Claim 1 (device): data input; multi-channel
gain compensation; a detection intensity unit sending 0 or 1; six dead pixel detection units; a fusion
unit including a neural network judgment module; a correction unit.

### C49, CN107248147B (SmartSens), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/CN107248147B/en),
2026-12-31, **machine translation, in short quotes given by the fetch tool**. Claim 1 (method) is the only
independent claim; claim 18 is a storage medium for claims 1 to 17. It needs "converting R pixels and B pixels
in a RAW-RGB image into G pixels, thereby converting the RAW-RGB image into a G domain image" and "judging a
dead pixel in the G domain image": **not met**. H1 and H3 compare each color with itself and convert nothing.

### C16, US10554914B1 (Apple), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1, 11 and 19 all need a stored table of
confidence values per location and a flat-region test. The design has neither (H5).

Source: [Google Patents](https://patents.google.com/patent/US10554914B1/en), 2026-12-31. Independent
claims 1, 11 and 19. **Paraphrase.** A table of per-location defect confidence values; dynamic
detection of a pixel; a flat-region test; the confidence value is updated only when the pixel is in a
flat region (otherwise retained) and the pixel is corrected when the value is at or above a threshold.
Circuit (1), method (11), image signal processor (19).

### C53, US8111307B2 (OmniVision), in force

**Verdict: Does not read** (from the paraphrase only). Claim 1, the only independent claim, needs a
panchromatic channel captured with a different exposure time. X-Trans has red, green and blue only.

Source: [Google Patents](https://patents.google.com/patent/US8111307B2/en), 2026-12-31. One
independent claim. **Paraphrase.** Claim 1: a color filter array with color and panchromatic channels;
capture the panchromatic channel with a different exposure time from a color channel; derive a
luminance channel from the color channels; find defective color pixels whose luminance does not match
the panchromatic value; improve each by adding a color-minus-luminance difference to a panchromatic
value.

### C66, US12348885B2 (Gentex), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/US12348885B2/en),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Independent claims 1 (method), 12 and
18 (systems with "a display").

- "a first readout value ... failing to conform to a plurality of second readout values associated with
  other operating pixels spatially proximate" (claims 1 and 12): broad enough for H1.
- "a first region" and "a second region of the photosensor array that overlaps the location of the target
  pixel and a portion of the first region", and a value from "a weighted average of the first operating
  pixels and the second operating pixels" (claim 18: from two sums and counts): **not met**. H4 takes a
  median from one window. H6 does use a weighted average, but from one neighborhood.

### C65, JP6095350B2 (Canon), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/JP6095350B2/en),
2026-12-31, **Japanese original, in quotes given by the fetch tool**; the English here is this note's own.
Independent claims 1 and 4 (imaging devices), 9 and 10 (methods run by "撮像装置のコンピュータ", the imaging device's
computer). The page does not number them, so the numbers are inferred. All four need "第２の画像" (a second
image): claims 1 and 9 remove the addresses found in it, and claims 4 and 10 subtract it. **Not met**: the
design uses one photo and keeps no addresses (H5).

### C67, CN107016669B (Rockchip), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1 and 16 both need a small and a big
reference value picked from a sorted block, and a quotient of two differences. H1 has neither.

Source: [Google Patents](https://patents.google.com/patent/CN107016669B/en), 2026-12-31. Independent
claims 1 and 16. **Paraphrase of a machine translation.** Sort an NxM block around the pixel; median;
pick a small and a big reference value by a boundary threshold and take their difference; take a
second difference according to the side of the median the pixel is on; flag a suspected dead pixel
when the quotient exceeds a preset error.

### C68, KR101444850B1 (Samsung Techwin, Yonsei), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/KR101444850B1/en),
2026-12-31, **Korean original, in quotes given by the fetch tool**; the English here is this note's own.
Independent claims 1 (device) and 6 (method), with the same steps.

- "네 방향에 대해 차이가 가장 작은 화소의 방향성을 산출하고" (find, among four directions, the one with the smallest
  difference), then estimate the pixel along it: **not met**. The design has no directions.
- "기준 값 이하이면 노이즈가 포함된 불량화소로 검출" (detect as defective if the difference is **at or below** a
  reference value): **not met**. H1 flags large excesses.
- "패턴 매칭으로 가중치를 산출하고" (weights from matching the patterns around pixels): **not met**. H4 is a median,
  and H6's weights come from value differences, not from matching patterns.

### C70, US10404930B2 (Samsung), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (apparatus), 6 and 8 (systems with "an image sensor"). All three need:

- "a compensated pixel value ... corresponds to an average or median pixel value for neighboring pixels
  present within a reference distance": met by H4.
- "a local noise level ... by calculating a mean value and a variation value for the neighboring pixels and
  dividing the mean value by the variation value": **not met** by H2 or H6.
- "a global noise level ... based on at least one of an analog gain or exposure time information": **not
  met**; neither is read.
- "in response to ... the target pixel is a bad pixel, output the compensated pixel value", and otherwise
  "a weighted average between the first pixel value and the compensated pixel value": not met. H6 averages
  individual neighbors, not the pixel with its median, and also runs on replaced pixels.

### C71, US12713149B2 (Arm), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (method), 14 (device) and 15 (program medium), with the same steps.

- "the pixel error is a difference between a pixel value under consideration and an estimated pixel value":
  met by H3's rise, where the estimate is a median.
- "an isotropic dispersion ... a measure of how much pixel values in a set of neighboring pixel values
  uniformly distributed around the pixel under consideration vary": **not met**. H1 uses the brightest
  neighbor, and H2's noise is measured over the photo, not from the neighbors around this pixel.
- "a directional dispersion ... a weighted measure of how much pixel values ... in a given direction vary",
  and a comparison with "a directional threshold": **not met**. The claim flags a pixel on "at least one of
  the comparison results", but both comparisons must still be made.

**Keep it so:** do not take H2's noise from the spread of the pixel's own neighbors, by direction.

### C72, US10417747B2 (Varex), in force

**Verdict: Unclear** on "a range based on the noise value and the value of the identified pixel", and on
"a noise value based on the value of the identified pixel and the detector". Source: USPTO PDF,
2026-12-31, **exact text, OCR** from page images. Independent claims 1 (method), 13 (system with "a
detector") and 21 (means-plus-function). Claim 12 is a program medium for claim 1. The claims are short
and name neither X-rays nor a color layout; the description covers a "visible color image detector",
Bayer data and a median replacement.

| Claim 1 | H1 and H4 | H6 (noise reduction) |
|---|---|---|
| "determining a value of an identified pixel of a plurality of pixels of an image from a detector" | Met | Met |
| "determining a noise value based on the value of the identified pixel and the detector" | **Open in the design:** H1 says "the noise expected there", not whose brightness sets it. Met if the candidate's own value does; not if a neighbor's does. "And the detector": unclear, since the noise is measured from the photo | Own value: met. "And the detector": unclear, as for H1 |
| "determining a range based on the noise value and the value of the identified pixel" | **Unclear.** H1 builds its limit from the brightest neighbor, not from the candidate. With noise from the candidate, the same test can be rewritten as a range below the candidate | **Unclear.** Smooth weights set no range; a cutoff difference beyond which a neighbor counts for nothing would |
| "comparing the range and a value of at least one pixel of the pixels other than the identified pixel" | As above | As above |
| "adjusting the value of the identified pixel in response to the comparison" | Met by H4 | Met |

- **Avoiding change for H1:** state that the expected noise comes from the same-color neighbors (the
  brightest one, or their median), never from the candidate. Then neither the noise value nor the limit
  is based on the identified pixel's value. This costs nothing in design terms, and a hot pixel's own
  value is a poor guide to its noise.
- **H6 is a question about noise reduction on its own**, with or without the hot pixel step, and this
  patent is not in the [noise reduction note](noise-reduction-design-patents.md). That note's D5 says the
  prototype cuts weights to 0 beyond a set difference. Dropping the cutoff moves H6 away from "range".
- Claim 13 needs "an image processor coupled to the detector", which desktop software lacks. Claim 21
  follows claim 1.
- Earlier dates (priority here 2017-11-22): darktable 2011; Apple US 8,259,198, 2009; and, in the noise
  reduction note, Kodak US 2002/0126892, published 2002-09-12, whose threshold "is a function of the
  pixel value".

### C73, US9420206B2 (Canon), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1 and 5 both need stored known defect
positions that set the weights of several detection methods. The design stores none (H5).

Source: [Google Patents](https://patents.google.com/patent/US9420206B2/en), 2026-12-31. Independent
claims 1 and 5. **Paraphrase.** With stored known defect positions, find new defects in pixel groups
sharing circuitry by combining several detection methods with weights set by the number of known
defects in the group.

### C74, US9762827B2 (Samsung), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/US9762827B2/en),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Independent claims 1 (image sensor), 7
(application processor) and 12 (method). All three need stored coordinates, **not met** (H5): "only the
coordinates of the representative pixel are stored as representative pixel information in a non-volatile
memory" (claim 12; claims 1 and 7 say "in a bad pixel memory"), and a test run only "when the
representative pixel is included in the kernel".

### C75, US12684261B2, and C76, US12519926B2, in force

**C75: Does not read.** Source: [Google Patents](https://patents.google.com/patent/US12684261B2/en),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Independent claims 1 (device), 10
(method) and 15 (electronic device with "an image sensor"). No color layout but "a regular pattern" is named.

- "a grade map comprising a plurality of grades indicating defect levels": **not met**. H1 and H3 give yes or
  no. A yes or no map might be argued to hold two grades, so the next points matter.
- "select one or more candidate pixels ... based on whether the plurality of grades correspond to a correction
  level": **not met**; there is no level to choose, only one switch (H5).
- "replicate the image patch for each of the one or more candidate pixels": **not met**.
- "calculate one or more correction values based on the one or more candidate pixels and a plurality of
  neighboring pixels": not met if H4's median leaves out the hot pixel, as advised under C91.

**C76: Does not read** (from the paraphrase only). Claims 1, 11 and 15 all need several images, chosen by
brightness, gain and exposure time, to find a defect at a fixed place. The design uses one photo (H5).

[C76](https://patents.google.com/patent/US12519926B2/en), claims 1, 11, 15, **paraphrase**: select
target images by average (green) value, analog gain and exposure time, and detect a fixed-location
defect from them.

### C77, US9779490B2 (Imagination Technologies), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/US9779490B2/en),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Independent claims 1 (method), 11
(unit), 18 and 19 (program media), with the same steps.

- "for each of a plurality of directions which intercept the target pixel: (a) determining a gradient of pixel
  values in one of said colour channels along said direction; and (b) determining a candidate value for the
  target pixel using: (i) the determined gradient, and (ii) a pixel value": **not met**. The design has no
  directions and no gradients.
- "determining the median of the plurality of candidate values": H4's median is of the pixel values
  themselves, not of values adjusted by gradients.

**Keep it so:** do not adjust the neighbors by a local slope before taking the median.

### C81, US7671909B2 (Samsung), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (method) and 13 (apparatus), with the same steps.

- "comparing the minimal value of the absolute values of the differences with first and second thresholds":
  half met. For a pixel brighter than all its neighbors, the smallest difference is the one to the
  brightest neighbor, as in H1; but H1 has one limit, not two: **not met**.
- "deciding the pixel information signal based on a third threshold on which average variance in the
  neighborhood of the current pixel is reflected when the minimal value is between the first and second
  thresholds": **not met**. H2's noise is measured over the photo, and there is no middle zone.
- "interpolating the bad pixel using neighbor pixel data": met by H4, read broadly.

**Keep it so:** do not add a zone of doubtful pixels that a local variance then settles.

### C84, CN112365435B, and C85, CN108965749B, in force

**C84: Does not read** (from the paraphrase only). Its one independent claim needs a normal range around a
four-pixel average, and a repair chosen by classing the defect as isolated, cluster or edge. H1 uses no
average and H4 has one replacement for all.

**C85: Does not read** (from the paraphrase only). Claims 1 and 7 both need color difference compensation
into one channel and a total variation test. H1 compares one color and sums no differences.

[C84](https://patents.google.com/patent/CN112365435B/en), one independent claim, **paraphrase of a
machine translation**: 5x5 same-channel window; average of the four nearest and the gap between their
second-largest and second-smallest give a normal range; outside it, directional differences classify
an isolated defect, a cluster or an edge; repair along the edge, by a wider average, or by the
four-pixel average. [C85](https://patents.google.com/patent/CN108965749B/en), claims 1 and 7,
**paraphrase of a machine translation**: color difference compensation by the window median converts
to one channel; total variation over up to 100 neighbors detects defects, with a threshold low in
smooth areas and high in fine texture; repair.

### C86, US8164660B2 (OmniVision), and C87, US7649555B2 (Mila), in force

**C86: Does not read** (from the paraphrase only). Claims 1 and 17 both need other-color values converted
to the target's color, to judge and to replace. H3 compares each touching pixel with its own color and
converts nothing; H4 uses the pixel's own color.

**C87: Does not read** (from the paraphrase only). Claims 1, 8, 13, 15 and 16 all need stored row flags and
a block replaced according to their sum. The design judges each pixel alone.

[C86](https://patents.google.com/patent/US8164660B2/en), claims 1 and 17, **paraphrase**: in one row,
estimate the second color's values as first-color values, judge the target from them, and replace a
defective one with the converted estimate. [C87](https://patents.google.com/patent/US7649555B2/en),
claims 1, 8, 13, 15, 16, **paraphrase**: flag dead pixels by comparison with an adjacent pixel of the
row, store, then replace block data according to the sum of flags against a threshold.

### C89, EP4241438B1 (Goodix), in force with a caveat

**Verdict: Unclear**, and close, for green pixels; on "a weighted maximum local brightness difference
determined for the set of pixels located adjacent to and the same colour as the selected pixel" and on "the
local brightness difference ... exceeds an upper threshold value". Source:
[EPO publication server, B1](https://data.epo.org/publication-server/rest/v1.2/patents/EP4241438NWB1/document.html),
2026-12-31. **Exact text, in short quotes given by the fetch tool** (not seen as page images).
Independent claim 1 (method); claim 12 (processor unit) and claim 13 ("Computer program") refer to it, so
no camera is needed.

| Claim 1 | Design |
|---|---|
| "Determining the respective local brightness difference between a selected pixel and a set of pixels located adjacent to the selected pixel and assigned to the same colour" | **Met by H3.** The candidate's "rise" is its value minus a median of its own color nearby. The description allows a "medium value" (sic, paragraph 31), "the mean value or the median value of all pixels of the same colour" (paragraph 50) and a 5x5 window (paragraph 34) |
| "when the local brightness difference for the selected pixel exceeds an upper threshold value or is less than an lower threshold value" | **Unclear.** Only one side is needed, so "bright pixels only" does not help. H1 tests the value, not the rise; but a pixel passing H1 always has a rise above 4 times the noise |
| "and when the local brightness difference for the selected pixel exceeds a weighted maximum local brightness difference determined for the set of pixels located adjacent to and the same colour" | **Unclear; plausibly met by H3 for green.** In X-Trans, most greens stand in 2x2 blocks, where each touches two others by its side. H3 then asks that the candidate's rise exceed about 1/15% (6.7) times the largest rise among them. Open: whether the two touching greens are "the set", and whether H3's further tests on other colors matter |

- **Red and blue: not met.** No touching pixel has the candidate's color, and H1 alone weights the brightest
  neighbor's value, not a neighbor's difference.
- **Avoiding change:** let H3 look only at touching pixels of **another** color. H1 already compares the
  candidate with its own color. The effect on detail needs a trial.
- The description names Bayer, Quad Bayer, RGBW and others, not X-Trans, and says the conditions are "in
  principle, independent from the colour filter array" (paragraph 22).
- Earlier dates (priority here 2022-01-12): a factor on the brightest same-color neighbor, darktable 2011. No
  source in this note compares a pixel's difference with its neighbors' own differences.
- The US member, C90, is pending, so its claims can still change. It should be read again before release.

### C91, US12776013B2 (Teledyne FLIR), in force

**Verdict: Unclear** on claim 1's two "if" steps; claims 11 and 12 do not read. Source: USPTO PDF,
2026-12-31, **exact text, OCR** from page images. Independent claims 1 and 11 (methods) and 12 (system).

- Claim 1, "receiving an image frame" and "selecting a kernel of the plurality of pixels comprising a
  center pixel and a plurality of neighbor pixels": met by H1's window. No color layout is named.
- Claim 1, "if the center pixel value exhibits a first anomalous pixel condition, calculating a first
  replacement pixel value using a gradient associated with at least a subset of pixel values": **no such
  element** in the design. **Unclear** whether a step that starts with "if" must be present when its
  condition never arises. That is a legal question about conditional steps in a method claim.
- Claim 1, "if the center pixel value exhibits a second anomalous pixel condition different from the
  first ..., calculating a second replacement pixel value using a median pixel value of the kernel": close
  to H4. The kernel includes the center pixel, and H4 does not say whether its median does.
- Claim 11: "sorting the pixel values of the kernel; selecting a pixel value limit from the sorted pixel
  values" is close to H1, but the only replacement is "using a gradient": not met by a median.
- Claim 12: needs the gradient too, and to "repeat the select and the calculate for a plurality of kernels
  of the processed image frame": not met (H5, one pass).

**Avoiding change:** state that the median in H4 leaves out the hot pixel itself, so it is a median of the
neighbors and not "of the kernel"; and never replace from a gradient. Earlier dates (priority here
2023-01-12): detect, then replace with a median, Sun and Neuvo 1994; same-color median on a mosaic, Agilent
EP 1401196, 2004-03-24.

### C95, C96 and C97, in force

**C95, EP2373048B1 (LG Innotek): Does not read.** Source:
[EPO publication server, B1](https://data.epo.org/publication-server/rest/v1.2/patents/EP2373048NWB1/document.html),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Claim 1 is the only independent claim.
It needs "creating (S21) and storing (S22) a plurality of image frames", storing "a bad block location
including the bad pixel in a memory", and "substituting (S46) the luminance value of the current sub-block
by the luminance value of the previous sub-block": none met (H5, and H4 writes a median).

**C96, US7683948B2 (NXP): Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page
images. Independent claims 1 (method), 13 (method in a camera) and 15 (processor).

- "determining if the green pixel exceeds a plurality of green-neighboring pixels by a first green
  threshold difference" (claim 1): met by H1 for green; red and blue have like steps.
- "determining if the green pixel is less than the plurality of green-neighboring pixels by a second green
  threshold difference": **not met** (H5, no dark pixels). All three claims need such dark tests.
- "determining if an area around the red pixel is locally flat by determining a maximum difference in
  neighboring green pixels", and "locally dark": **not met**. All three claims need a flat and a dark test.
- "replacing each pixel determined to be likely corrupt with a statistical function of a plurality of
  nearby pixels" (claim 1): met by H4. Claims 13 and 15 instead need an average for green, and a maximum
  or mean for red: not met.

**C97, US9131196B2 (Apple): Does not read.** Source: the [PDF linked from Google Patents](https://patentimages.storage.googleapis.com/f0/ed/86/5c3e77f56ff69d/US9131196.pdf), 2026-12-31,
**exact text, OCR** from page images. Independent claims 1, 5, 15, 18 and 21.

- All five need "removing two neighboring pixels from the set of neighboring pixels", where the two "correspond to a
  maximum pixel value and a minimum pixel value" (claims 18 and 21 say "remove"): **not met**. H1 compares with the
  maximum and removes nothing.
- All five then decide from gradients to the remaining neighbors, or from their average: not met by H1.
- **Keep it so:** do not drop the brightest and darkest neighbors before the test.

### C63b, US7590301B2 (iCatch), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (method), 9 and 16 (systems), with the same needs, none met: "interpolating the pixel
with red, green and blue colors" before detection (the design runs before demosaicing); "a first chroma
signal and a second chroma signal"; and "computing edge features of the pixel and neighboring pixels, and
selecting pixel values from the neighboring pixels in accordance with the edge features".

### C63f, US8913163B2 (LG Innotek), in force

**Verdict: Does not read** (from the paraphrase only). The one independent claim needs several stored frames
and a stored bad block location. The design uses one frame and stores none (H5).

Source: [Google Patents](https://patents.google.com/patent/US8913163B2/en), 2026-12-31. One
independent claim. **Paraphrase.** Store several frames of a subject; scan them; store a found bad
pixel's location as a bad block; on capture, divide the frame by the stored location and correct
sub-blocks by comparing a luminance difference ratio between successive sub-blocks with a threshold.

### C63g, US9807324B2 (Zhaoxin, Glenfly), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1 and 12 both need good, weak and bad labels
from counts of differing pixels, and a pair of weak pixels relabelled bad. The design has no counts, no
weak class and no pairs.

Source: [Google Patents](https://patents.google.com/patent/US9807324B2/en), 2026-12-31. Independent
claims 1 and 12. **Paraphrase.** Label each pixel of a block good, weak or bad from counts of
significantly different surrounding pixels in a full-channel block and a same-channel block; find a
pair of weak pixels, relabel them bad, and correct all bad pixels. Method and apparatus.

### C63i, US8976161B2 (Apple), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/US8976161B2/en),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Independent claims 1 and 24 (methods),
19, 21 and 23 (system and devices). All five need, and the design lacks, "an image sensor" with "a
horizontal scaler", and "replacing the respective pixel value with only one or two pixel values that
correspond to one or two pixels that are horizontally adjacent to the respective pixel using a linear
filter when the respective pixel is flagged and at least five pixels adjacent to the respective pixel are
not flagged". H4 writes the median of a 5x5 window.

### C61a, US8817135B2, and C61b, US7969488B2 (Micron), in force

**Verdict, both: Does not read** (from the paraphrase only). Every independent claim (C61a: 1, 7; C61b: 1, 8,
9, 20, 21, 27) needs pairs or pluralities of neighbors checked for defects, and a replacement from a
defect-free pair's average (claim 8 also from a single pixel). H4 takes the median of all the same-color
pixels and checks none of them.

Sources: [US8817135B2](https://patents.google.com/patent/US8817135B2/en),
[US7969488B2](https://patents.google.com/patent/US7969488B2/en), 2026-12-31. **Paraphrase.**

- US8817135 claim 1: pick two nearest pairs of same-color pixels, symmetric about the pixel to
  correct; if none of the four is defective, average and difference each pair and replace with the
  average of the pair with the smaller difference. Claim 7: locate a defective pixel; select opposite
  nearest same-color pairs; if none contains a defect, replace with the average of one pair.
- US7969488 claims 1, 8, 9, 20, 21, 27: around a defective pixel, check pairs (a first, then a second
  plurality) for defects and substitute the average of a defect-free pair; claim 8 falls back to a
  single pixel; claims 20 and 27 compare pair differences. Method, device and system forms.

### C32, US8035704B2 (Aptina), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1, 7 and 10, all methods.

- Claim 1: "determining a first sum value from output values of a first set of pixels proximal to the
  target pixel", a second sum from an exclusive second set, and "comparing the target pixel value to
  the greater of the first and second sum values": not met. H1 uses a maximum, no sums.
- Claim 7: the interpolation includes "storing a temporary adjusted value for each identified proximal
  defective pixel" and values "adjusted to enhance image sharpness based in part on the local average
  color value and the local average luminance value": not met. H4 finishes before demosaicing and
  stores no temporary values.
- Claim 10: broad on detection ("analyzing the stored pixel values"), but "the demosaicing process also
  enhancing the contrast of the image and reducing the effects of pixel noise", with "a local average
  luminance value": not met. H6 reduces noise in a separate step before demosaicing.

### C2, US7929798B2 (Micron), in force

**Verdict: Does not read**, but the hot pixel step removes the reason relied on so far. Source: USPTO PDF,
2026-12-31, **exact text, OCR** from page images. Independent claims 1 and 3 (methods), 5 and 7 (imaging
devices with "a pixel array"), 9 and 11 (program media). Claims 1, 5 and 9 share one wording; 3, 7 and
11 another.

| Claims 1, 5, 9 | Design |
|---|---|
| "selecting a noise amplitude threshold as a function of analog or digital gains applied to amplify pixels signals in the image" | **Not met.** H2 measures the noise from the photo; no gain or ISO is read |
| "after first denoising the image to remove spurious noise; performing a denoising operation" | **Plausibly met by H1 and H4.** The description calls spurious noise "noise greater than 6 standard deviations", removed by an earlier filter |
| "an average value calculated from the value of the target pixel along with values from each of the same-color neighboring pixels which have an associated difference that is less than or equal to the noise amplitude threshold" | Close to H6; a weighted average is not clearly this one |
| "the values of previously de-noised, same-color neighboring pixels are used in replacing the value of the target pixel" | **Plausibly met.** A median put in by H4 comes from the "first denoising", so H6 may read "previously de-noised" values. The description means the filter's own earlier outputs, but the claim does not say so |

- Claims 3, 7 and 11: "the method is performed partially recursively, such that the calculating,
  determining and substituting steps comprise using values of previously de-noised same-color
  neighboring pixels". Not met: H6 never reads its own output, and H4 is not one of those steps. They
  need the gain threshold too.
- [ADR-0042](../adrs/0042-cahun-may-include-same-color-noise-reduction-with.md) set this patent aside
  because the filter "reads only the original sensor values". With H4 in front, that no longer
  separates claims 1, 5 and 9. What does is the threshold, which no gain sets.
- **Keep it so:** never take the noise level in H6 from ISO or gain before the patent ends
  (2027-09-20, G).

### C3, US7580589B2 (STMicroelectronics), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (method) and 19 (a device with "a processor", same steps).

- "selecting ... a plurality of peripheral pixels and a central pixel for analysis using a diamond
  shaped or rectangular window": met by H1's 5x5 window.
- "calculating an absolute value in differences of intensity for pairs of neighboring pixels" and
  "comparing the absolute values to a threshold": not met. H1 compares the pixel once, with a limit
  built from the brightest neighbor; H3 compares rises above medians, not pairs of pixels.
- "excluding a presence of each potentially defective pixel when no more than one of the absolute
  values is larger than the threshold, otherwise deciding ... as a function of the comparing": not
  met. The design counts no differences.

Neither claim mentions Gaussian noise filtering or a noise-based threshold (claims 3, 4 and 12, which
depend on claim 1, do), so H6 is not reached.

### C6, US9129393B2 (STMicroelectronics), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1 and 12 both need a mean per color channel,
and a replacement that depends on comparing the pixel, and its channel's mean, with the other channels'
means. H1 uses a maximum of its own color; H3 uses medians and compares each color with itself.

Source: [Google Patents](https://patents.google.com/patent/US9129393B2/en), 2026-12-31. Independent
claims 1 and 12. **Paraphrase.** The claims were also read in the
[noise reduction note, row 20](x-trans-noise-reduction-patents.md#other-options).

- Claim 1 (method): for a block of pixels of each color channel, compute a mean; replace the original
  value of a central pixel with a smaller correction value when it exceeds the other channels' means
  and its own channel's mean is not greater than any of them. Quoted fragment: "replacing an original
  value of a central pixel in one of the blocks with a correction value".
- Claim 12 (image processor): a submask circuit computes the per-channel means; a correction circuit
  applies the same condition to the central pixel.

### C7, US9094565B2 (Analog Devices), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (method) and 11 (integrated circuit).

- "determining a maximum individual value of the operating pixel and neighbor pixels on different channels of
  the integrated circuit" and "generating a scale factor from the maximum individual value of the operating
  pixel and the neighbor pixels": **not met**, in both claims. H1's factor is fixed, and its maximum leaves
  out the pixel under test and the other channels.
- "removing impulse noise from a Bayer pattern image": not met as worded; X-Trans is not a Bayer pattern.
- "replacing the value of the operating pixel with an output of the adaptive median filter if the operating
  pixel is identified to contain impulse noise and unsuitable for image detail": close to H1, H3 and H4
  together.
- "inputting the Bayer pattern image into a memory interface of an integrated circuit" (claim 1) could be
  argued to cover any computer. Claim 11 needs "a register array" and "noise removal channel units". The
  verdict does not rest on these.

**Keep it so:** do not scale the limit by a maximum that includes the pixel under test.

### C8, CN112884667B (Hunan Xingxin), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1 and 8 both need a valid interval from the
neighbors' minimum and maximum, and dead pixels clamped to it. H1 has no lower bound and H4 writes the
median. The order (defects first, then a weighted average by value difference) does match H6, so
**keep** the median and do not clamp to the brightest neighbor.

Source: [Google Patents](https://patents.google.com/patent/CN112884667B/en), 2026-12-31. Independent
claims 1 and 8. **Paraphrase**, from the site's English machine translation of a Chinese text.

- Claim 1 (method): Bayer-domain noise reduction; takes the eight nearest same-channel pixels, derives
  a valid interval from their minimum and maximum, clamps dead pixels to it, then builds current and
  neighbor pixel domains, computes weights from color and distance differences, and denoises the
  current pixel.
- Claim 8 (system): modules mirroring claim 1.

### C9, US9088740B2 (Himax Imaging), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1 and 9 both need similar pixels split into two
groups at the maximum leap, and the larger group's median or mean. H4 takes the median of all the
same-color pixels, and H6 averages with weights.

Source: [Google Patents](https://patents.google.com/patent/US9088740B2/en), 2026-12-31. Independent
claims 1 and 9. **Paraphrase.**

- Claim 1 (system): a color filter array sensor; a noise reduction device that takes same-color
  neighbors in a process mask, counts those within a noise threshold as similar, splits the similar
  pixels and the original into two groups at the maximum leap, selects the larger group and gives its
  median or mean as the new pixel; then color interpolation.
- Claim 9: the method form.

### C13, US8953882B2 (Apple), in force

**Verdict: Unclear** on claim 32. Source: the [PDF linked from Google Patents](https://patentimages.storage.googleapis.com/a4/f7/7c/999802bee9ec6f/US8953882.pdf), 2026-12-31, **exact
text, OCR** from page images. Independent claims 1, 11, 21, 26, 30, 31 and 32.

The Planned design does not say how H2 measures the noise. This compares the method the approved noise
reduction uses, D2 and D3 of the [noise reduction note](noise-reduction-design-patents.md#planned-design), which
H2 is assumed to share.

| Claim 32 | Design (D2, D3) |
|---|---|
| "Image signal processing circuitry, comprising: an image processing pipeline configured to compute noise statistics" | **Unclear.** The design is software on a desktop computer. Whether a computer running it is such circuitry is a legal question |
| "identifying a plurality of portions of the frame of the image data, wherein each portion of the plurality of portions comprises a flat surface" | **Unclear.** Every 48x48 area is measured, and then only the lowest tenth of variances in each brightness bin is used, which favors flat areas |
| "calculating a plurality of gradients for each portion" | **Unclear.** D3 uses d = (p00 - p01 - p10 + p11)/2 in 2x2 blocks: a difference between pixels, though not along one direction |
| "determining a standard deviation value for the plurality of gradients for each portion" | **Close.** D3 takes the mean of d^2, a variance and not its square root |
| "generating a standard deviation versus pixel intensity curve based at least in part on the standard deviation value" | **Close.** D3 fits variance against the green signal |
| "storing the standard deviation versus pixel intensity curve in a memory" | Met if the two numbers a and b are such a curve |

- Claims 1, 11, 21 and 26 need a "dominant gradient orientation": not met. Claim 30 needs "a peak gradient
  magnitude": not met. Claim 31 needs "a mean value of gradient magnitudes", stored for each portion: D3 takes the
  mean of squares, so not met as worded, but close.
- **This reaches the approved noise reduction itself**, which ADR-0042 covers. This patent is not in its note.
- **Avoiding change:** measure the spread of same-color pixel values, with no differences between pixels. Smooth
  shading would then count as noise, so this needs a trial.
- Earlier dates (priority here 2012-05-31): Foi and others, 2008, on fitting noise against signal from one raw photo
  ([noise reduction note](x-trans-noise-reduction-patents.md#prior-art)).

### C15, US10440299B2 (Apple), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1, 7 and 16 all need a defect location table
with a confidence value per pixel. The design stores none (H5).

Source: [Google Patents](https://patents.google.com/patent/US10440299B2/en), 2026-12-31. Independent
claims 1, 7 and 16. **Paraphrase.**

- Claim 1 (apparatus): an image sensor and signal processor whose dynamic defect stage detects
  defective pixels under several failure scenarios and raises or lowers a per-pixel confidence value
  in a defect location table; pixels at or above a threshold are corrected. Quoted fragment: "a
  dynamic defect processing component configured to:".
- Claim 7: the method form.
- Claim 16 (system): static and dynamic defect components; the static one replaces table-marked
  pixels with a same-color neighbor value; the dynamic one updates confidence values and corrects
  pixels at or above the threshold.

### C18, US11589035B1 (Apple), in force

**Verdict: Does not read** (from the paraphrase only). Claims 1, 12 and 23 all need two comparisons with two
thresholds: one with surrounding same-color tiles, one inside the pixel's own tile. X-Trans does have
2x2 green tiles, but H1 makes one comparison over its whole window.

Source: [Google Patents](https://patents.google.com/patent/US11589035B1/en), 2026-12-31. Independent
claims 1, 12 and 23. **Paraphrase.**

- Claim 1 (circuit): a first comparator flags a pixel brighter or darker by a first threshold than
  same-color pixels in surrounding tiles; a second comparator makes the check against other pixels in
  its own tile with a second threshold; a classifier marks it defective when both flags are true.
- Claim 12: the method form.
- Claim 23 (system): an image sensor with same-color pixel tiles and a circuit doing the same.

### C20, US8885077B2 (AltaSens, now Samsung), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (system), 14 (method) and 20 (image sensor).

- Claims 1 and 20: "detects whether the neighbor pixels cover a flat region or a non-flat region",
  "selects a predefined parameter as a function of" that, and "compares the value of the given pixel
  to the high threshold and the low threshold": not met. The design has no flat or non-flat decision
  and no low threshold. Claim 20 is also "An image sensor" with "a pixel array".
- Claim 14: detection is broad ("based upon the neighborhood statistics"), but a defective pixel then
  needs "respectively comparing a subset of the values of the neighbor pixels to a high threshold and
  a low threshold", "a predefined temporary value", "magnitudes of a plurality of edges", and an
  "average of the values of the neighbor pixels that belong to the minimum edge": not met. H4 is a
  median.
- "belong to a particular Bayer domain" (all three): an X-Trans mosaic is not a Bayer pattern, though
  the description says "other patterns are intended to fall within the scope". The verdict does not
  rest on this.

### C21, US9124832B2 (AltaSens, now Samsung), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (system), 13 (image sensor) and 17 (image signal processor) share the detection
wording; 13 and 17 add "a buffer", and 13 "a pixel array".

- "detects whether a value of a given pixel ... is defective based upon neighborhood statistics": met by
  H1, whose maximum is a statistic "based on values of neighbor pixels".
- "compares the value of the given pixel to a high threshold and a low threshold ... the high threshold
  and the low threshold being a function of a predefined parameter and the neighborhood statistics":
  the high threshold is met by H1. The low one is **not met** (H5: only pixels that are too bright), and
  the wording does not make it optional.
- "belong to a particular Bayer domain": doubtful for X-Trans, as in C20.
- "replaces the value of the given pixel": met by H4.

**Keep it so:** this is a broad claim with one clear gap. Adding a dark-pixel test with a limit from the
neighbors would fill it, leaving only the Bayer wording. Treat that as a new design needing a new check.

### C22, US8902336B2 (AltaSens, now Samsung), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (system), 20 (method) and 26 (image sensor). All three need an "exposure ratio",
"a ratio of a first exposure time of a first subset of pixels of the pixel array to a second exposure
time of a second subset", which is received and used to adjust a neighbor's value: not met. The design
reads one exposure and no ratio. Detection ("based upon the neighborhood statistics") and replacement
are otherwise broad enough for H1 and H4.

### C27, US9179038B2 (Sony Semiconductor Solutions), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (device), 5 (method) and 6 (program medium), with the same three needs, none met:

- "determines a texture direction in a vicinity region", "the direction where the differential value is the
  smallest out of a plurality of directions": the design has no directions.
- "a secondary differential value ... with regard to a grouping of a predetermined number of pixels
  including the target pixel which are lined up to be continuous in the texture direction": none.
- "determines whether the target pixel is a defective pixel based on the secondary differential values of
  a plurality of the groupings": H1 compares with the brightest neighbor instead.

The description also covers checking a correction against adjacent pixels of other colors, close in purpose
to H3, but no claim here covers it. Whether a related patent does was not checked.

### C30, US7920186B2 (Qualcomm), in force

**Verdict: Does not read.** Source: [Google Patents](https://patents.google.com/patent/US7920186B2/en),
2026-12-31, **exact text, in short quotes given by the fetch tool**. Independent claims 1, 9 and 16
(modules) and 23 (method).

- Claim 1: "compare a difference between a pixel value of a current pixel in an image and a pixel value of
  only one good neighbor pixel to a threshold selected to create zero noticeable bad pixels in the image".
  H1 does compare with one value, the brightest neighbor's. But no neighbor is known to be "good": the
  description means one "already processed and known to be good", while H5 judges every pixel from the
  values before the step: **not met**. Nor is the threshold chosen by what the eye can see.
- Claims 9, 16 and 23: also "a threshold based on a human visual system response to the color", and a second
  "full-test" in a kernel: **not met**. H1's limit comes from the photo's noise, and there is one test.

**Keep it so:** do not add a quick first test against a neighbor already found good.

### C28, US8134616B2 (JVCKenwood), in force

**Verdict: Does not read.** Source: USPTO PDF, 2026-12-31, **exact text, OCR** from page images.
Independent claims 1 (imaging apparatus) and 8 (method, same steps). Claims 4 and 10, which depend on
them, describe H1's comparison: the pixel is "higher than a level that is an addition of the level of the
selected pixel signal and a second reference level".

- "a highest-level pixel signal ... and a first second-level pixel signal": the highest is met by H1; the
  second-highest is not used.
- "calculating an average luminance level of the second pixel signals" and "determining whether a
  particular pixel ... causing generation of the highest-level pixel signal is defective or not": **not
  met**. H1 takes the brightest neighbor as it is and never asks whether it is defective.
- "outputting the selected pixel signal in place of the first pixel signal", that is the highest or
  second-highest neighbor: **not met**. H4 writes the median.
- "third pixel signals generated from different-color neighboring pixels": only read in claims 1 and 8.
  Their use to tell defects from white detail is in claims 5 and 11, by second- and third-highest levels
  against the lowest, not by H3's medians.
- "converting an input optical signal, via an imaging device": desktop software does not do this.

**Keep it so:** do not test whether the brightest neighbor is itself hot and then fall back to the next.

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
| GP page (while drafting) | US8854511B2, US7580589B2 (twice), US10984504B2, US7929798B2, US8098304B2, US8576309B2 | **all 7 refused** (anti-bot redirect, not followed) |
| GP page (later) | `/patent/<number>/en` for every patent with a status above, and US10984504B2 (read before the resumed session) | loaded |
| GP page (later) | further parts of long pages (claims, citation lists) for C10, C15, C16, C18, C20 to C22, C27, C29, C34b, C37, C42, C44, C45, C53, C63i, C70, C91 and others | loaded |
| GP page (later) | US10554914B2 | HTTP 404; `US10554914B1` loaded |
| GP page (later) | two fetches turned away by the project's pacing hook (too many queued), 21:48 and 22:05 | not sent; repeated later (US8164660B2, US12244979B2) |
| GP page, citation tables read in the same fetch | seeds included C19, C28, C29's family, C31a, C33, C36 to C38, C43 to C45, C50, C51, C55a, C70, C71 | leads for C70 to C97 |
| GP ext (2) | pixel not corrected if an adjacent other-color pixel is also high relative to its own color median; multiple of the same-color maximum plus noise deviation, median replacement | nothing new beyond old grants |
| GP ext (2) | X-Trans 6x6 defect correction without a defect list; defect replacement followed by same-color noise reduction | nothing new for 6x6 |
| GP (2) | other color channels change sharply, treat as edge, after 2010; 坏点检测 相邻异色像素 也突变 边缘 不校正 | C78 to C83 |
| USPTO | patent PDF 8854511 | scanned images; no PDF renderer on the machine |
| USPTO (claim stage) | patent PDFs, read whole as page images: 7580589, 7590301, 7671909, 7683948, 7796806, 7929798, 8035704, 8134616, 8154632, 8885077, 8902336, 9077873, 9094565, 9124832, 9179038, 10404930, 10404931, 10417747, 12244979, 12634601, 12713149, 12776013 | claims read; 12776013 loaded on a second try |
| USPTO (claim stage) | patent PDF 12348885 | loaded, not read; its claims were taken from Google Patents |
| USPTO (claim stage) | patent PDFs 8953882 (C13), 9131196 (C97) | not obtained: aborted 3 times; over the 10 MB limit. The server cut off every later direct download after about 60 seconds |
| Google file storage | the "Download PDF" links of US8953882B2 and US9131196B2 | complete; claims read by OCR |
| EPO publication server (claim stage) | EP4241438 B1 (twice: claims, description), EP2373048 B1 | claims quoted |
| GP page (claim stage, one at a time) | US7920186 (twice), US8036483, US8971659, US8976161, US9762827, US9779490, US12348885, US12684261, CN107248147, KR101444850, JP6095350, with the later parts of long pages | claims quoted; no refusal |
| GP page (claim stage) | US8953882 (twice), US9131196 | page text ends before the claims |
| Web (2), Web ext (2) | claims of US8953882 and US9131196 | fragments and summaries only, from a patent listing |
| EPO publication server | EP2491710, EP1594308, EP1401196, EP1003332, EP1605403, EP2101487 | loaded |
| GitHub | darktable history (2), commit da89ff1, `hotpixels.c` (current, da89ff1); RawTherapee `badpixels.cc`, `rawimagesource.cc` history | loaded; last one empty |
| dcraw | dcraw.c (offsets 0 and 100000), RCS file (first 100,000 characters) | code read; no log text |

Refused or failed: Google Patents (the 7 fetches made while drafting); HTTP 403 from patents.justia.com,
insight.rpxcorp.com, freepatentsonline.com, worldwide.espacenet.com and uspto.report on direct
fetch; 9235.net asked for a login; `data.epo.org/gpi/EP1518397A1` HTTP 404. Where a link above points
to one of these sites, the facts came from the search tool's summary, not a fetch.

## Open uncertainties

**For a person to do first**

- **C37 reads on H1 followed by H3.** Decide with counsel whether to change the design, seek a license, or
  ask if the two earlier publications in [its entry](#c37-us9077873b2-stmicroelectronics-in-force) matter.
  Also open: whether "peak" covers what H3 finds, and whether running H3 first is a real difference.
- **C89, C42, C72, C91 and C13 are unclear.** Decide whether to adopt the changes in [Summary](#summary).
  C91 also turns on a legal question: whether a method claim's "if" step must be present when its
  condition never arises.
- **C72 touches noise reduction itself**, with or without hot pixels, and is not in the
  [noise reduction note](noise-reduction-design-patents.md). Decide whether that note needs reopening.
- **C2 and ADR-0042.** With H4 in front, "reads only the original sensor values" no longer keeps out claims 1,
  5 and 9. The gain-based threshold still does. Decide whether that is enough until 2027-09-20.
- **C45 claim 8** is kept out only by "configuring an image sensor". Decide whether that gap is enough.
- **The design leaves open** whose brightness sets H1's noise, whether the noise curve is one or one per
  color, how H2 measures it, and whether H4's median includes the hot pixel. Settle these first.
- **C13 claim 32 is unclear, and touches noise reduction itself** through how the noise is measured. Decide
  together with C72 whether the noise reduction question needs reopening, and fix how H2 measures noise.
- **Claim wording.** 24 verdicts rest only on a paraphrase: C6, C8, C9, C15, C16, C18, C29, C31a, C36, C43,
  C44, C48, C53, C61a, C61b, C63f, C63g, C67, C73, C76, C84, C85, C86, C87. Of these, C8, C48, C67, C84 and
  C85 paraphrase a machine translation. C49 is an exact quote of one.
- **Related patents** of C37 and C27, whose descriptions come close to H1 and H3, were not checked.
- **Blank statuses.** C47 and C98 ("Ceased"), C52 and C82 ("Withdrawn"), C90 ("pending"). A person can
  confirm these applications have no granted or pending family member that matters. **C90, the US member of
  C89, is pending, so its claims can change**; look again before release.
- **Conflicting pages.** C89 and C95 are shown "Active" while their events list national lapses:
  check the EPO register. C29's status is one value for the European publication; national
  validations were not checked.
- **Status close to a date.** C50, C51, C69 and C80 are shown lapsed with terms that also ended
  earlier in 2026.

**By element.** The first draft's searches were followed by a pass of about 40 patent pages from
citation lists, plus six web searches. It stopped at that budget.

- **H1 with H4:** stopped on the page budget while still adding candidates. Not saturated.
- **H2:** stopped on the page budget. No patent was found, from titles and summaries, that measures
  the noise from the same photo to set a defect threshold. C13 claims a
  noise curve from one frame, but not a defect threshold.
- **H3:** stopped on the page budget; the last batches still added candidates (C85, C86). No
  touching-pixel test against that pixel's own-color median was seen in what was read.
- **H5:** covered only through the H1 searches; stopped with them.
- **H6:** stopped on the page budget; late leads still added C70 and C94. Noise reduction patents in
  the two noise reduction notes were not re-read for the combination.
- **X-Trans and 6x6:** one further search added nothing new. No patent found that detects hot pixels
  from the photo on a 6x6 layout; that is not proof none exists. Fujifilm's filings were searched
  only by keyword.

**Leads seen in citation lists and not screened** (the next places to look): US7843501, US7676084,
US8036456, US20090040343, US9781365, US9832402, US9066033, US10158815, US10536621, US9729805,
US10672588, US20150172576, US20070165118, US20060044409, US9420164, US8797429, US7920751,
US8660335, US10984505, US20260214350, US12720224, US12820326, US12501184, US6977681, US6934056,
US20050058362, CN105451015, CN105338342, CN110650334, CN105611196, CN107637068, CN108198150,
CN116418974, CN103888690, CN112911174, CN110807731, CN117221747, CN100546335, CN107016670,
CN105430385, CN107305695, CN101588447, CN110035281, CN101969570, EP3119080, EP4315845,
KR102215055, KR101114586, KR101442242, KR20240134714, KR20260063393, JP5311945, JP6063728,
WO2017105846, TWI395958, TWI538515, TWI505702. Families of the candidates were not listed in
general.

**Not searched:** Espacenet (refused when tried), USPTO full-text search, J-PlatPat, CNIPA, KIPRIS and
any CPC class (H04N 25/68 and neighbors). Citation lists were read only partly: long pages were cut,
and most seeds' full "Cited By" tables were not read.

**Prior art not established:** dates of dcraw's `bad_pixels()` and `remove_zeroes()`; the first
release of RawTherapee's filter; darktable's first X-Trans hot pixel commit; the publication date of
CN1692630A. US20080266428, left undated under Prior art, is Toshiba's, published 2008-10-30 (priority
2007-04-27; [page](https://patents.google.com/patent/US20080266428A1/en)). The Apple date and link
there (US 8,259,198) are unchanged; that patent has since lapsed (C10). No published paper on
on-the-fly correction was read.

**Assumed**

- A Google "Expired - Fee Related" means lapsed for fees even where the term date shown has since
  passed (C31b, C50, C51, C63c, C69, C80).
- Patents on dead and cold pixels stay candidates where their wording also covers bright ones.
- The paraphrases, quotes and dates returned by the fetch tool match the pages; they were not checked
  against a second source, except where an entry cites the USPTO PDF.

**Cited but not read in full:** most Google Patents pages (summarized by the fetch tool, and long
pages cut at 100,000 characters); the EPO documents (through a page-summarizing tool); dcraw,
darktable and RawTherapee code (summaries and short excerpts); the RawTherapee manual (search
excerpt); Tukey, Sun and Neuvo, Hwang and Haddad (not read); the earlier notes' findings (taken as
written).
