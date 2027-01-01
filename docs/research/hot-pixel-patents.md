# Patent status of finding and fixing hot pixels in the photo

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

**Read this first.** 110 candidate rows, of which 105 have a status from Google Patents: 61 in
force, 34 lapsed for fees, 7 expired by term and 3 abandoned. Five applications (C47, C52, C82, C90,
C98) show a status that maps to none of these. Google Patents refused fetches earlier on this date,
when the note was drafted, and answered later. **No claim text here is verbatim:** the fetch tool
summarizes pages and would not quote claims, so every entry under
[Claim analysis](#claim-analysis) is a paraphrase, and four patents in force (C13, C75, C96, C97)
have no claim text at all. Descriptions in the candidate tables are short and often date from the
first draft's search summaries, which can be wrong. The candidate search is **not complete**.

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

No claim was compared with the design, so there is no verdict. The last column suggests where the
claim reading could start among patents shown in force; it is not a ranking of risk, and every row in
force needs reading.

| Element | Verdict | Read first |
|---|---|---|
| H1 with H4 (same-color extreme, median) | Not analyzed | C32, C39, C40, C30, C81, C84, C89, C96 |
| H2 (noise from the photo) | Not analyzed | C3, C13, C37, C43, C45, C72 |
| H3 (touching pixels of other colors) | Not analyzed | C6, C28, C63g, C77, C85, C86 |
| H5 (single frame, no defect list) | Not analyzed | C31a, C65, C73, C74 (stored coordinates) |
| H6 (noise reduction reads replaced values) | Not analyzed | C2, C3, C8, C9, C70 |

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

Claims are gathered here, not judged. The fetch tool summarizes pages and often declines to quote
more than 125 characters. **Each entry says whether its text is verbatim or a paraphrase.** The next
stage compares exact wording, so a paraphrased entry must first be replaced from the linked page.

### C29, EP2721810B1 (Fraunhofer), in force

Source: [Google Patents](https://patents.google.com/patent/EP2721810B1/en), 2026-12-31. Independent
claims 1 and 9. **Paraphrase.** Google's status is one value for the European publication; national
validations were not checked.

- Claim 1 (camera apparatus): a sensor in a housing captures a raw image with a defect pixel position;
  a compensator in the housing interpolates it; the compressed result and the defect position go to a
  processor outside the housing, which after decompression discards the interpolated value and
  replaces it by a second compensation of higher complexity.
- Claim 9: the method form.

### C31a, US8063957B2 (Qualcomm), in force

Source: [Google Patents](https://patents.google.com/patent/US8063957B2/en), 2026-12-31. Independent
claims 1, 11, 17, 23, 24, 25 and 26. **Paraphrase.**

- Claim 1 (method): disable static bad pixel correction; run dynamic detection on pixels of a
  controlled image; store value and coordinates of detected bad pixels only; re-enable static
  correction and apply it to those stored pixels.
- Claims 11 and 17: circuit and device for the same. Claims 23 to 25: an image with corrected pixels
  produced that way, receiving it, transmitting it. Claim 26: a medium storing the coordinate and
  value data structure.

### C34b, US8971659B2 (Qualcomm), in force

Source: [Google Patents](https://patents.google.com/patent/US8971659B2/en), 2026-12-31. Independent
claims 1, 10, 13, 18, 24, 27 and 28. **Paraphrase.**

- Claim 1 (method): two adjacent or diagonal test pixels; a threshold from a color-and-value table;
  decides whether the pair is a bad cluster by comparison with a surrounding group that includes
  pixels not nearest to either.
- Claim 10 (method): checks for a cluster with nearest neighbors; if none, checks for a single bad
  pixel against an extended group.
- Claim 13 (system): flags two test pixels whose values exceed a representative value of the
  surrounding pixels by a table-derived threshold.
- Claims 18, 24, 27: upper and lower limits from a color-based lookup and at least eight surrounding
  pixels; corrected data is output to a display.
- Claim 28: instructions for the table-based test of two pixels with cluster membership.

### C36, US8351696B2 (Foveon, now Sigma), in force

Source: [Google Patents](https://patents.google.com/patent/US8351696B2/en), 2026-12-31. Independent
claims 1, 3, 5, 7, 10, 12, 14 and 16. **Paraphrase.** Each replaces a defective value in one color
channel from one or two other channels that are good there, using the average (or weighted average)
of color differences (claims 1 to 7) or color ratios (claims 10 to 16) over neighbors.

### C37, US9077873B2 (STMicroelectronics), in force

Source: [Google Patents](https://patents.google.com/patent/US9077873B2/en), 2026-12-31. Independent
claims 1, 11, 16, 18, 20 and 21. **Paraphrase.**

- Claims 1, 11, 16: decide whether a single-color pixel is in a flat or non-flat area, then whether
  it is defective from that and a noise curve; correct with a flat or non-flat type of correction.
- Claim 18 (method): a pixel first judged defective is determined correct if it forms a peak or
  valley of its image region.
- Claim 20 (apparatus): the same, with the corrector leaving such a pixel uncorrected.
- Claim 21 (method): CFA raw; a selection mask of same-channel pixels around the center; flat or
  non-flat; defect decision with a predetermined noise curve; matching correction.

### C38, US8036483B2 (STMicroelectronics), in force

Source: [Google Patents](https://patents.google.com/patent/US8036483B2/en), 2026-12-31. Independent
claims 1, 12 and 23. **Paraphrase.** A preliminary filter for couplets (two adjacent defective
pixels) replaces the first pixel's value while ignoring the second, then a main filter runs on the
result; as method, system and image sensor apparatus.

### C39, US7796806B2 (Nokia, now WSOU), in force

Source: [Google Patents](https://patents.google.com/patent/US7796806B2/en), 2026-12-31. Independent
claims 1, 12 and 21. **Paraphrase.** Claim 1 (method): capture an image with an electronic device;
remove singlet and couplet defects with a second or higher order ranking: for each pixel, find the
second maximum of neighboring pixels and replace the pixel with it if the value minus a first
threshold exceeds it, otherwise leave it. Claims 12 and 21: device and means-plus-function forms.

### C40, US8154632B2 (Lifesize, now Enghouse), in force

Source: [Google Patents](https://patents.google.com/patent/US8154632B2/en), 2026-12-31. Independent
claims 1, 11, 21, 25 to 28. **Paraphrase.** Claim 1: detect hot pixels by comparing a pixel with its
brightest and then its second-brightest neighbor through a function of each neighbor's value. Claim
11: the cold-pixel mirror; claim 21 both; 25 to 27 system and medium forms. Claim 28 was cut off.

### C41, US10404931B2 (Safran), in force

Source: [Google Patents](https://patents.google.com/patent/US10404931B2/en), 2026-12-31.
**Paraphrase, incomplete** (claim text cut off after claim 7). Claim 1: process each pixel; on an
unusual result increment a counter; class the pixel as defective when the count reaches a threshold
("associating said pixel with a classification value representing a defective pixel"). Claim 5 uses
claim 1 for a reliability method; claim 7 is a device.

### C42, US12244979B2 (Texas Instruments), in force

Source: [Google Patents](https://patents.google.com/patent/US12244979B2/en), 2026-12-31. Independent
claims 1, 6 and 13. **Paraphrase.** Claim 1 (method): identify the pixel's color channel and a
threshold function for it; identify same-channel nearest neighbors; apply the function to their values;
judge the sensor pixel defective by comparison with the result; identifying the function includes
identifying a neighbor offset pattern specific to the color channel subset. Claim 6 (subsystem) and
claim 13 (system, with a pixel corrector) claim the same.

### C43, US12272041B1 (TriEye), in force

Source: [Google Patents](https://patents.google.com/patent/US12272041B1/en), 2026-12-31. Independent
claims 1 and 10. **Paraphrase.** Claim 1: on the fly, per pixel, select a cell shape of pixel-adjacent
pixels; find sharp edges by gradient analysis along linear sets in several directions and conform a
linear cell to them; statistical distribution analysis of the cell; allowed statistical distance as
the larger of an allowed deviation and a minimum distance; mark the pixel defective beyond it. Claim
10: system form.

### C44, US12432338B1 (Fairchild, now BAE Systems), in force

Source: [Google Patents](https://patents.google.com/patent/US12432338B1/en), 2026-12-31. Independent
claims 1, 8 and 18. **Paraphrase.** Circuitry (claim 1), image sensor (claim 8) and medium (claim 18):
average the neighbor values excluding maximum and minimum; set thresholds from that average and the
gap between the second-highest and second-lowest values; flag the pixel under correction when it
crosses one; correct it on that signal or a mapped-defect signal.

### C45, US12634601B2 (SRI International), in force

Source: [Google Patents](https://patents.google.com/patent/US12634601B2/en), 2026-12-31. Independent
claims 1, 8 and 16. **Paraphrase.** Claim 1 (apparatus): image sensor and detector with a dynamic
threshold range from neighbors' amplitudes, using candidate pixel patterns; an amplitude detector
whose level includes at least a dark current noise, measured or determined mathematically. Claim 8
(method): the range from neighbors and patterns; a substitute value when the pixel is outside the
range plus a fractional factor. Claim 16 (camera system): adds random telegraph, dark current and
read noise detectors whose combined noise input sets the threshold.

### C48, CN110891172B (Fullhan), in force

Source: [Google Patents](https://patents.google.com/patent/CN110891172B/en), 2026-12-31. One
independent claim. **Paraphrase of a machine translation.** Claim 1 (device): data input; multi-channel
gain compensation; a detection intensity unit sending 0 or 1; six dead pixel detection units; a fusion
unit including a neural network judgment module; a correction unit.

### C49, CN107248147B (SmartSens), in force

Source: [Google Patents](https://patents.google.com/patent/CN107248147B/en), 2026-12-31.
**Paraphrase of a machine translation**; claims after 12 were cut off. Claim 1 (method): convert the R
and B pixels of a RAW-RGB image to G by an interpolation formula; detect dead pixels in the G-domain
image and restore them from data of the pixel's row and the row above.

### C16, US10554914B1 (Apple), in force

Source: [Google Patents](https://patents.google.com/patent/US10554914B1/en), 2026-12-31. Independent
claims 1, 11 and 19. **Paraphrase.** A table of per-location defect confidence values; dynamic
detection of a pixel; a flat-region test; the confidence value is updated only when the pixel is in a
flat region (otherwise retained) and the pixel is corrected when the value is at or above a threshold.
Circuit (1), method (11), image signal processor (19).

### C53, US8111307B2 (OmniVision), in force

Source: [Google Patents](https://patents.google.com/patent/US8111307B2/en), 2026-12-31. One
independent claim. **Paraphrase.** Claim 1: a color filter array with color and panchromatic channels;
capture the panchromatic channel with a different exposure time from a color channel; derive a
luminance channel from the color channels; find defective color pixels whose luminance does not match
the panchromatic value; improve each by adding a color-minus-luminance difference to a panchromatic
value.

### C66, US12348885B2 (Gentex), in force

Source: [Google Patents](https://patents.google.com/patent/US12348885B2/en), 2026-12-31.
**Paraphrase of claim 1** (other independent claims not obtained): find a target pixel by a readout
fault against nearby pixels; take operating pixels in two overlapping regions; assign the target a
weighted average of them.

### C65, JP6095350B2 (Canon), in force

Source: [Google Patents](https://patents.google.com/patent/JP6095350B2/en), 2026-12-31.
**Paraphrase of a machine translation** of claim 1: detect defective pixels; from addresses found in
a first image (with photodiode transfer) remove those found in a second (without transfer).

### C67, CN107016669B (Rockchip), in force

Source: [Google Patents](https://patents.google.com/patent/CN107016669B/en), 2026-12-31. Independent
claims 1 and 16. **Paraphrase of a machine translation.** Sort an NxM block around the pixel; median;
pick a small and a big reference value by a boundary threshold and take their difference; take a
second difference according to the side of the median the pixel is on; flag a suspected dead pixel
when the quotient exceeds a preset error.

### C68, KR101444850B1 (Samsung Techwin, Yonsei), in force

Source: [Google Patents](https://patents.google.com/patent/KR101444850B1/en), 2026-12-31. Independent
claims 1 and 6. **Paraphrase of a machine translation; incomplete page text.** Estimate the pixel along
the least-difference direction of four; flag it when the estimate differs from it by **no more than**
a threshold (as the page gives it); output a weighted sum with pattern-matching weights. The page
marks claims 3, 5, 7, 8 abandoned.

### C70, US10404930B2 (Samsung), in force

Source: [Google Patents](https://patents.google.com/patent/US10404930B2/en), 2026-12-31. Independent
claims 1, 6 and 8. **Paraphrase.** A bad pixel circuit with a line memory flags a target pixel and
computes a compensated value (average or median of neighbors); weight information from a local noise
level (neighborhood mean over its variation) and a global noise level (analog gain or exposure time);
a noise removal circuit outputs the compensated value for bad pixels and otherwise a weighted average
of original and compensated, with no memory of its own. Claims 6 and 8: system forms.

### C71, US12713149B2 (Arm), in force

Source: [Google Patents](https://patents.google.com/patent/US12713149B2/en), 2026-12-31. Independent
claims 1, 14 and 15. **Paraphrase.** Per pixel, compare its error with an isotropic neighborhood
dispersion against one threshold and with a weighted directional measure against another; flag it
from at least one of the two results. Method, device, medium.

### C72, US10417747B2 (Varex), in force

Source: [Google Patents](https://patents.google.com/patent/US10417747B2/en), 2026-12-31. Independent
claims 1, 13 and 21. **Paraphrase.** Derive a noise value from the target pixel's value and the
detector; set a range from the noise value and pixel value; compare it with at least one other
pixel; adjust the target.

### C73, US9420206B2 (Canon), in force

Source: [Google Patents](https://patents.google.com/patent/US9420206B2/en), 2026-12-31. Independent
claims 1 and 5. **Paraphrase.** With stored known defect positions, find new defects in pixel groups
sharing circuitry by combining several detection methods with weights set by the number of known
defects in the group.

### C74, US9762827B2 (Samsung), in force

Source: [Google Patents](https://patents.google.com/patent/US9762827B2/en), 2026-12-31. **Paraphrase**
of claims 1 and 7 (later claims not visible): check whether a stored representative bad pixel falls in
a kernel around a pixel; if so, test and compensate that pixel from another in the kernel; only the
representative's coordinates are stored.

### C75, US12684261B2, and C76, US12519926B2, in force

[C75](https://patents.google.com/patent/US12684261B2/en): **claims not obtained**; the summary
describes grading pixels by defect level, a grade map, and correcting selected grades.
[C76](https://patents.google.com/patent/US12519926B2/en), claims 1, 11, 15, **paraphrase**: select
target images by average (green) value, analog gain and exposure time, and detect a fixed-location
defect from them.

### C77, US9779490B2 (Imagination Technologies), in force

Source: [Google Patents](https://patents.google.com/patent/US9779490B2/en), 2026-12-31.
**Paraphrase of claim 1, cut off** before the replacement step; other independent claims not
obtained. For several directions through the target, take a gradient in one color channel, form a
candidate from it and the aligned pixel of the target's channel, take the median of the candidates as
a prediction, and decide defectiveness by comparing.

### C81, US7671909B2 (Samsung), in force

Source: [Google Patents](https://patents.google.com/patent/US7671909B2/en), 2026-12-31. Independent
claims 1 and 13. **Paraphrase.** Mark the current pixel good or bad from differences with its
neighbors; when the smallest difference lies between two thresholds, decide with a third tied to the
neighborhood's average variance; interpolate bad pixels. Method and apparatus.

### C84, CN112365435B, and C85, CN108965749B, in force

[C84](https://patents.google.com/patent/CN112365435B/en), one independent claim, **paraphrase of a
machine translation**: 5x5 same-channel window; average of the four nearest and the gap between their
second-largest and second-smallest give a normal range; outside it, directional differences classify
an isolated defect, a cluster or an edge; repair along the edge, by a wider average, or by the
four-pixel average. [C85](https://patents.google.com/patent/CN108965749B/en), claims 1 and 7,
**paraphrase of a machine translation**: color difference compensation by the window median converts
to one channel; total variation over up to 100 neighbors detects defects, with a threshold low in
smooth areas and high in fine texture; repair.

### C86, US8164660B2 (OmniVision), and C87, US7649555B2 (Mila), in force

[C86](https://patents.google.com/patent/US8164660B2/en), claims 1 and 17, **paraphrase**: in one row,
estimate the second color's values as first-color values, judge the target from them, and replace a
defective one with the converted estimate. [C87](https://patents.google.com/patent/US7649555B2/en),
claims 1, 8, 13, 15, 16, **paraphrase**: flag dead pixels by comparison with an adjacent pixel of the
row, store, then replace block data according to the sum of flags against a threshold.

### C89, EP4241438B1 (Goodix), in force with a caveat

Source: [Google Patents](https://patents.google.com/patent/EP4241438B1/en), 2026-12-31. Claims 1, 12,
13. **Paraphrase.** Local brightness difference from same-color adjacent pixels; defective when it is
beyond an upper or lower threshold and also beyond a weighted maximum or minimum of the neighboring
differences.

### C91, US12776013B2 (Teledyne FLIR), in force

Source: [Google Patents](https://patents.google.com/patent/US12776013B2/en), 2026-12-31. Claims 1, 11
and 12. **Paraphrase.** Claim 1: a first anomalous condition of a kernel's center is replaced from a
gradient of neighbors, a second one from the kernel median. Claim 11: compare the center with a limit
picked from the sorted kernel; replace from a neighbor gradient. Claim 12 (system): replace from a
gradient over many kernels, then repeat on the processed frame.

### C95, C96 and C97, in force

[C95, EP2373048B1](https://patents.google.com/patent/EP2373048B1/en), claim 1, **paraphrase**: store
bad block locations from several frames; split a bad block into sub-blocks and replace a sub-block's
luminance with the previous one's when their difference ratio exceeds a threshold.
[C96, US7683948B2](https://patents.google.com/patent/US7683948B2/en) and
[C97, US9131196B2](https://patents.google.com/patent/US9131196B2/en): **claims not obtained** (the
fetched page text lacked them).

### C63b, US7590301B2 (iCatch), in force

Source: [Google Patents](https://patents.google.com/patent/US7590301B2/en), 2026-12-31. Independent
claims 1, 9 and 16. **Paraphrase.** Interpolate red, green and blue for a pixel; derive two chroma
signals and filter them; flag the pixel as defective when either filtered signal is below a
threshold; compute edge features and select neighbor values by them to correct it.

### C63f, US8913163B2 (LG Innotek), in force

Source: [Google Patents](https://patents.google.com/patent/US8913163B2/en), 2026-12-31. One
independent claim. **Paraphrase.** Store several frames of a subject; scan them; store a found bad
pixel's location as a bad block; on capture, divide the frame by the stored location and correct
sub-blocks by comparing a luminance difference ratio between successive sub-blocks with a threshold.

### C63g, US9807324B2 (Zhaoxin, Glenfly), in force

Source: [Google Patents](https://patents.google.com/patent/US9807324B2/en), 2026-12-31. Independent
claims 1 and 12. **Paraphrase.** Label each pixel of a block good, weak or bad from counts of
significantly different surrounding pixels in a full-channel block and a same-channel block; find a
pair of weak pixels, relabel them bad, and correct all bad pixels. Method and apparatus.

### C63i, US8976161B2 (Apple), in force

Source: [Google Patents](https://patents.google.com/patent/US8976161B2/en), 2026-12-31. Independent
claims 1, 19, 21, 23 and 24. **Paraphrase.** In an image sensor with a horizontal scaler, a
one-dimensional correction: flag a pixel whose difference from horizontally adjacent pixels exceeds a
threshold; when at least five adjacent pixels are unflagged, replace it from one or two horizontal
neighbors with a linear filter; then display or downscale.

### C61a, US8817135B2, and C61b, US7969488B2 (Micron), in force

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

Source: [Google Patents](https://patents.google.com/patent/US8035704B2/en), 2026-12-31. Independent
claims 1, 7, 10. **Paraphrase** (the tool declined verbatim text twice).

- Claim 1: image processing that stores single-color pixel data in a line buffer; decides whether a
  target pixel is defective from high contrast against nearby like-colored pixels, by computing two
  sums over different, non-overlapping sets of them and comparing the target with the greater sum;
  adjusts a defective value; then interpolates multi-component color values from the buffer.
- Claim 7: line buffer and defect check; the interpolation step checks nearby unchecked pixels,
  stores temporary adjusted values, computes a local average per color and a local average
  luminance, and computes interpolated values adjusted to enhance sharpness.
- Claim 10: store three adjacent lines; find and replace defective pixels in the middle line; demosaic
  that line with contrast enhancement and noise reduction using local average color and luminance.

### C2, US7929798B2 (Micron), in force

Source: [Google Patents](https://patents.google.com/patent/US7929798B2/en), 2026-12-31. Independent
claims 1, 3, 5, 7, 9, 11. **Paraphrase.**

- Claim 1 (method): a noise amplitude threshold set from analog or digital gain; after a first pass
  removes spurious noise, each pixel is compared with its same-color neighbors and replaced with the
  average of itself and those whose differences are within the threshold, using previously denoised
  neighbor values.
- Claim 3 (method): selects pixels around a target, checks each same-color difference against a
  gain-dependent threshold and substitutes the average of the target and qualifying neighbors
  (partially recursive).
- Claims 5 and 7: an imaging device with a pixel array and a circuit performing claim 1 or claim 3.
- Claims 9 and 11: a non-transitory medium with a program for claim 1 or claim 3.

### C3, US7580589B2 (STMicroelectronics), in force

Source: [Google Patents](https://patents.google.com/patent/US7580589B2/en), 2026-12-31. Independent
claims 1 and 19. **Paraphrase.**

- Claim 1 (method): determines at least one defective pixel in a two-dimensional pixel set; selects a
  central and peripheral pixels with a diamond-shaped or rectangular window; computes absolute
  intensity differences between neighboring pixel pairs and compares them with a threshold; excludes
  a defect when no more than one difference exceeds it, and otherwise decides from the comparison.
- Claim 19 (device): a processor-based device performing the steps of claim 1.

### C6, US9129393B2 (STMicroelectronics), in force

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

Source: [Google Patents](https://patents.google.com/patent/US9094565B2/en), 2026-12-31. Independent
claims 1 and 11. **Paraphrase.**

- Claim 1 (method): input a Bayer image through a memory interface of an integrated circuit; identify
  the operating pixel's color; apply a color-based filter window; find a maximum among the operating
  pixel and neighbors across channels and derive a scale factor; generate thresholds for an adaptive
  median filter; detect impulse noise with it; replace the pixel with the filter output if it is noise
  and unsuitable for image detail.
- Claim 11 (integrated circuit): memory interface separating channels, register array, and noise
  removal channel units, each with an adaptive median filter, doing the same general steps.

### C8, CN112884667B (Hunan Xingxin), in force

Source: [Google Patents](https://patents.google.com/patent/CN112884667B/en), 2026-12-31. Independent
claims 1 and 8. **Paraphrase**, from the site's English machine translation of a Chinese text.

- Claim 1 (method): Bayer-domain noise reduction; takes the eight nearest same-channel pixels, derives
  a valid interval from their minimum and maximum, clamps dead pixels to it, then builds current and
  neighbor pixel domains, computes weights from color and distance differences, and denoises the
  current pixel.
- Claim 8 (system): modules mirroring claim 1.

### C9, US9088740B2 (Himax Imaging), in force

Source: [Google Patents](https://patents.google.com/patent/US9088740B2/en), 2026-12-31. Independent
claims 1 and 9. **Paraphrase.**

- Claim 1 (system): a color filter array sensor; a noise reduction device that takes same-color
  neighbors in a process mask, counts those within a noise threshold as similar, splits the similar
  pixels and the original into two groups at the maximum leap, selects the larger group and gives its
  median or mean as the new pixel; then color interpolation.
- Claim 9: the method form.

### C13, US8953882B2 (Apple), in force

[Google Patents](https://patents.google.com/patent/US8953882B2/en), 2026-12-31. **Claims not
obtained:** the fetched page text ended among the image links, twice. Read them from the page or its
PDF.

### C15, US10440299B2 (Apple), in force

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

Source: [Google Patents](https://patents.google.com/patent/US11589035B1/en), 2026-12-31. Independent
claims 1, 12 and 23. **Paraphrase.**

- Claim 1 (circuit): a first comparator flags a pixel brighter or darker by a first threshold than
  same-color pixels in surrounding tiles; a second comparator makes the check against other pixels in
  its own tile with a second threshold; a classifier marks it defective when both flags are true.
- Claim 12: the method form.
- Claim 23 (system): an image sensor with same-color pixel tiles and a circuit doing the same.

### C20, US8885077B2 (AltaSens, now Samsung), in force

Source: [Google Patents](https://patents.google.com/patent/US8885077B2/en), 2026-12-31. Independent
claims 1, 14 and 20. **Paraphrase.**

- Claim 1 (system): statistics from same-Bayer-domain neighbors; decides flat or non-flat; sets high
  and low thresholds from a parameter chosen for the region type; flags a pixel outside them; a
  replacement component corrects it.
- Claim 14 (method): the same as steps; for a defective pixel, compares not-yet-processed neighbors
  with the thresholds, replaces out-of-range ones with a temporary value, computes edge magnitudes,
  and replaces the pixel with the average of the minimum edge's neighbors.
- Claim 20 (image sensor): pixel array, buffer and the same detection; replaces with the neighbor
  mean or median in flat regions and the minimum-edge average in non-flat ones.

### C21, US9124832B2 (AltaSens, now Samsung), in force

Source: [Google Patents](https://patents.google.com/patent/US9124832B2/en), 2026-12-31. Independent
claims 1, 13 and 17. **Paraphrase.**

- Claim 1 (system): detects a defective pixel by comparing it with a high and a low threshold, both
  depending on a predefined parameter and neighborhood statistics, then replaces it. Quoted fragment:
  "the neighbor pixels and the given pixel belong to a particular Bayer domain".
- Claim 13 (image sensor) and claim 17 (image signal processor): the same logic with a buffer.

### C22, US8902336B2 (AltaSens, now Samsung), in force

Source: [Google Patents](https://patents.google.com/patent/US8902336B2/en), 2026-12-31. Independent
claims 1, 20 and 26. **Paraphrase.**

- Claim 1 (system): neighbors of one Bayer domain, adjusted by an exposure ratio when their exposure
  differs from the pixel's; statistics from the adjusted values; detection; replacement.
- Claim 20: the method form.
- Claim 26 (image sensor): claim 1's components plus an exception component that blocks replacement
  under a condition during differing exposure times.

### C27, US9179038B2 (Sony Semiconductor Solutions), in force

Source: [Google Patents](https://patents.google.com/patent/US9179038B2/en), 2026-12-31. Independent
claims 1, 5 and 6. **Paraphrase.**

- Claim 1 (device): finds the texture direction around a target pixel (smallest differential among
  candidate directions); judges the target defective from second-derivative values of groups of
  consecutive pixels, including the target, along that direction, comparing the groups.
- Claims 5 and 6: the method form and a non-transitory medium.

### C30, US7920186B2 (Qualcomm), in force

Source: [Google Patents](https://patents.google.com/patent/US7920186B2/en), 2026-12-31. Independent
claims 1, 9, 16 and 23. **Paraphrase.**

- Claim 1: a bad pixel detection module whose quick test compares the difference between the current
  pixel and only one good neighbor with a threshold chosen to leave no noticeable bad pixels.
- Claim 9: quick test with a threshold based on human vision for the color, plus a full test across a
  kernel.
- Claim 16: claim 9 in means-plus-function form. Claim 23: the method form.

### C28, US8134616B2 (JVCKenwood), in force

Source: [Google Patents](https://patents.google.com/patent/US8134616B2/en), 2026-12-31. Independent
claims 1 and 8. **Paraphrase.**

- Claim 1 (imaging apparatus): a color-filtered imaging device; extracts the highest and
  second-highest luminance signals from same-color neighbors; judges whether the brightest neighbor
  is defective by comparing it with the neighbors' average level; selects it or the second-highest as
  the replacement; judges whether the target pixel is defective; outputs the replacement only then.
  The one quoted fragment: "a replacing section to output the first pixel signal when it is determined
  that the target pixel is not defective."
- Claim 8: the method form of claim 1.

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
| EPO publication server | EP2491710, EP1594308, EP1401196, EP1003332, EP1605403, EP2101487 | loaded |
| GitHub | darktable history (2), commit da89ff1, `hotpixels.c` (current, da89ff1); RawTherapee `badpixels.cc`, `rawimagesource.cc` history | loaded; last one empty |
| dcraw | dcraw.c (offsets 0 and 100000), RCS file (first 100,000 characters) | code read; no log text |

Refused or failed: Google Patents (the 7 fetches made while drafting); HTTP 403 from patents.justia.com,
insight.rpxcorp.com, freepatentsonline.com, worldwide.espacenet.com and uspto.report on direct
fetch; 9235.net asked for a login; `data.epo.org/gpi/EP1518397A1` HTTP 404. Where a link above points
to one of these sites, the facts came from the search tool's summary, not a fetch.

## Open uncertainties

**For a person to do first**

- **Claim wording.** Every claim entry is a paraphrase by the fetch tool's summarizing model, which
  declined to quote more than 125 characters. Read the claims from the linked pages before comparing
  wording. Claims not obtained: C13, C75, C96, C97. Partial: C40 (claim 28), C41 (after claim 7),
  C49 (after claim 12), C66 (claim 1 only), C68, C74 (claims 1 and 7), C77 (claim 1, cut off).
  Chinese, Korean and Japanese claims are machine translations.
- **Blank statuses.** C47 and C98 ("Ceased"), C52 and C82 ("Withdrawn"), C90 ("pending"). A person can
  confirm these applications have no granted or pending family member that matters.
- **Conflicting pages.** C89 and C95 are shown "Active" while their events list national lapses:
  check the EPO register. C29's status is one value for the European publication; national
  validations were not checked.
- **Status close to a date.** C50, C51, C69 and C80 are shown lapsed with terms that also ended
  earlier in 2026.

**By element.** The first draft's searches were followed by a pass of about 40 patent pages from
citation lists, plus six web searches. It stopped at that budget.

- **H1 with H4:** stopped on the page budget while still adding candidates. Not saturated.
- **H2:** stopped on the page budget. No patent was found, from titles and summaries, that measures
  the noise from the same photo to set a defect threshold; claims in force on noise-derived
  thresholds were not compared on this point.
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
- The paraphrases and dates returned by the fetch tool match the pages; they were not checked
  against a second source.

**Cited but not read in full:** most Google Patents pages (summarized by the fetch tool, and long
pages cut at 100,000 characters); the EPO documents (through a page-summarizing tool); dcraw,
darktable and RawTherapee code (summaries and short excerpts); the RawTherapee manual (search
excerpt); Tukey, Sun and Neuvo, Hwang and Haddad (not read); the earlier notes' findings (taken as
written).
