# Patent status of X-Trans demosaicing

Research note, 2026-12-27. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

## Planned design

The main method, E4 to E8, is Frank Markesteijn's published X-Trans algorithm, to be written anew from
this description. The decision that followed this note is
[ADR-0030](../adrs/0030-x-trans-files-are-demosaiced-with-markesteijn-s.md).

E4 to E8 were corrected on 2027-01-01 from a [full description of the method](x-trans-demosaicing-method.md).
The claims of rows 3, 7 and 43 were read again that day against the corrected method, with three passes; their
verdicts did not change. **The analysis of every other row was made on the earlier wording**, which that file keeps.

Demosaicing in a raw photo editor that runs on a computer, not in a camera. Neural or learned
demosaicing is out of scope.

Input: the sensor values of a Fujifilm X-E3 (X-Trans III, about 24 megapixels, 14 bit) read from
an uncompressed raw file. Output: a full-size RGB image in 32-bit floating point.

- **E1. Layout as data.** The color filter array is described as a repeating 6x6 tile given to the
  algorithm as a table: 20 green, 8 red and 8 blue filters, every row and column holding all three
  colors, with 2x2 green blocks. Software only; the project makes no sensor or color filter array.
- **E2. Balance first.** Each sensor value has its black level subtracted, is scaled by a per-color
  white balance factor, and is kept in floating point without clipping before interpolation.
- **E3. Basic method**, used for the outer 8 pixels of the image and as a quick, lower-quality option. Each missing
  color is the distance-weighted average of the same-color samples in a 5x5 window around the pixel,
  with weights proportional to 1/distance squared, normalized per color over the samples present.
- **E4. Directional green estimates.** At each red or blue pixel, green is estimated separately
  along the row, the column and two diagonals from nearby green samples in that direction. Except
  along the line with two greens on each side, a correction is added from same-color (red or blue)
  samples along it. Each estimate is limited to the range of the six surrounding green samples.
- **E5. Red and blue from color differences.** In each direction's candidate, missing red and blue
  values are found by interpolating the differences red minus green and blue minus green, then adding
  green back. The pixels used are not always on that direction's own line: some steps use the row or
  the column, and two steps choose between these by how little green, or a color difference, changes.
- **E6. Refinement.** Two further passes recompute green from the red and blue estimates of the
  previous pass in three of the four directions, then repeat E5. The results of the first pass are
  kept too, which makes eight candidates.
- **E7. Homogeneity.** Each candidate is converted to CIELAB, as published (the
  claim analysis was made for a YPbPr-like space; no verdict turned on the choice). A second difference
  along its direction is squared and added up, with some lightness mixed into a\* and b\*. For each pixel
  the number of pixels in a 3x3 window, itself included, whose result is at or below a threshold of 8
  times the smallest one over all candidates is counted, then summed over a 5x5 window.
- **E8. Selection.** Of each direction's two candidates, the one with the lower homogeneity is dropped.
  The output pixel is the average of the candidates whose homogeneity is at least the maximum less
  the whole part of an eighth of it.
- **E9. Optional false color suppression.** A median filter over the color differences (red minus
  green, blue minus green) of the finished image, with green added back.
- **E10. Fast preview.** For on-screen preview only, each 3x3 block of the mosaic (every such block
  holds all three colors in this layout) is averaged per color into one RGB pixel of a reduced-size
  image, without demosaicing at full size.

## Summary

Stage 2 has read the independent claims of 14 rows: 43, 1, 2, 3, 6, 7, 8, 9, 12, 10, 14, 49, 44 and 50.
None reads on the design. Two are **Unclear**: row 43 (E7 with E8) and row 44 (one step of E4). The
other 12 do not read. Rows 3, 7 and 43 were read again on 2027-01-01 against the corrected E4 to E8, and
kept their verdicts with new reasons. **This clears no element:** every element still has candidate rows whose
claims were not read, and the candidate search is unfinished (Open uncertainties).

| Technique | Verdict on the rows read | Confidence in that verdict |
|---|---|---|
| E1. Layout as data | Does not read. As a table of data it triggers no claim read so far | medium: rows 13, 16 and the sensor rows not read |
| E2. Balance first | Does not read on row 9; its own rows (65, 66, 86) not read | low |
| E3. Basic method | Does not read (rows 1, 2, 7, 10) | high for those rows |
| E4. Directional green | **Unclear**: limiting to the range of surrounding greens (row 44). It also sets the region that row 43 turns on. Rows 13, 16, 45 not read | medium |
| E5. Color differences | Does not read (rows 1, 2, 3, 7, 50); row 7 is the closest | medium |
| E6. Optional refinement | Does not read (rows 44, 50) on its own | medium: rows 13, 16 not read |
| E7. Homogeneity | **Unclear**: row 43 (in force), with E8 | medium |
| E8. Selection | **Unclear**: row 43 (in force), with E7 | medium |
| E9. Optional false color suppression | Does not read (rows 8, 10, 14, 50) | medium: rows 13, 16 and most E9 rows not read |
| E10. Fast preview | Does not read (row 10) | low: rows 60, 61, 68 and others not analyzed |

Changes that would leave no Unclear among the rows read are under Claim analysis, "Design changes".

## Prior art

The earliest public description found for each element. "Earliest found" is not "earliest that
exists". dcraw dates are the revision dates in its
[RCS history](https://dechifro.org/dcraw/RCS/dcraw.c,v).

- **E1.** A repeating 6x6 red/green/blue array: Fujifilm's X-Pro1 announcement,
  [2012-01-09](https://www.engadget.com/2012-01-09-fujifilm-confirms-x-pro1-at-ces.html) (read as
  reproduced by Engadget, through search excerpts). Demosaicing that takes an arbitrary array
  layout as input: L. Condat, "A generic variational approach for demosaicking from an arbitrary
  color filter array", [ICIP 2009](https://hal.archives-ouvertes.fr/hal-00814067) (abstract read
  through search excerpts). dcraw's X-Trans code (rev. 1.455, 2013-06-01) handles the 6x6 array. No
  dated source was read for the first use of a 6x6 lookup table in software; dcraw added support
  for the X-Pro1, which has this array, in rev. 1.448, 2012-06-18.
- **E2.** dcraw rev. 1.84, 2002-12-17, log: "Do RGB scaling before vng_interpolate()". Floating
  point processing of X-Trans data: darktable
  [pull request 588](https://github.com/darktable-org/darktable/pull/588), opened 2014-06-09. See
  Open uncertainties for "without clipping".
- **E3.** dcraw rev. 1.7, 1997-08-24, log: "Devised a totally new interpolation algorithm, using a
  3x3 block." Rev. 1.128, 2003-07-17, added a simple bilinear option. The
  [current source](https://dechifro.org/dcraw/dcraw.c) (`lin_interpolate`) weights orthogonal
  neighbors 2 and diagonal neighbors 1 in a 3x3 window.
- **E4.** Second-difference (Laplacian) terms from red/blue samples used to choose a direction:
  Laroche and Prescott, Kodak,
  [US 5,373,322](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5373322), filed
  1993-06-30. Green average plus a second-difference correction from the same red/blue samples:
  Hamilton and Adams, Kodak,
  [US 5,629,734](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5629734), filed
  1995-03-17. Four directions including diagonals, with green limited to the range of surrounding
  greens, on X-Trans: Frank Markesteijn's algorithm, added to dcraw in rev. 1.455, 2013-06-01
  ("Added Frank Markesteijn's X-Trans demosaic algorithm."). The details are as read in the
  [current source](https://dechifro.org/dcraw/dcraw.c) and in
  [LibRaw 0.22.3](https://github.com/LibRaw/LibRaw/blob/0.22.3/src/demosaic/xtrans_demosaic.cpp),
  not in revision 1.455 itself.
- **E5.** Interpolating hue as a ratio or, on logarithmic values, a difference from luminance: Cok,
  Kodak, [US 4,642,678](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4642678),
  filed 1986-02-03 (continuation of 1984 applications). Red/blue minus green differences:
  US 5,373,322 (above), 1993. Per direction, on X-Trans: Markesteijn, 2013 (above).
- **E6.** Recomputing green from interpolated red and blue in repeated passes: K. Hirakawa and
  T. W. Parks, "Adaptive homogeneity-directed demosaicing algorithm",
  [ICIP 2003](https://www.photoactivity.com/Pagine/Articoli/006NewDCRaw/hirakawa03adaptive.pdf),
  vol. 3, pp. 669-672 (section 3.3, combined with median filtering); journal version
  [IEEE TIP 14(3), 2005](https://doi.org/10.1109/TIP.2004.838691), received 2003-04-08. Multi-pass
  form on X-Trans: Markesteijn, 2013.
- **E7.** Counting neighbors within a CIELAB luminance and chrominance threshold, the threshold set
  adaptively from directional differences, then spatially averaging the count: Hirakawa and Parks,
  2003 (above; horizontal and vertical only, 3x3 average). The form with a derivative threshold,
  3x3 count and 5x5 sum: Markesteijn, 2013.
- **E8.** Keeping the pixel of the direction with the larger homogeneity: Hirakawa and Parks, 2003.
  Averaging the directions at or near the maximum: Markesteijn, 2013 (as in current source).
- **E9.** Median filter on a color difference, then added back: W. T. Freeman, Polaroid,
  [US 4,724,395](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4724395), filed
  1986-12-29, a division of a 1985-08-05 application. Also Hirakawa and Parks, 2003, and dcraw
  rev. 1.393, 2007-10-30 ("Added median filtering after interpolation.").
- **E10.** Half-size output without full demosaicing (Bayer): dcraw rev. 1.178, 2004-03-07 ("Added
  option for half-size output."). Half-size applied to X-Trans: dcraw rev. 1.456, 2013-06-16 ("Fix
  green spots when half-sizing Fuji X-Trans images."). No dated source was read for per-color
  averaging of X-Trans blocks.

## Candidates

Patents that might cover an element of the design and might still be in force. Status is read
from Google Patents by the agent; a human fills in any row where that lookup failed.

"Not read" in the term column means no page giving the filing date or term was read. Elements
given for unread claims come from the title or a search excerpt and are provisional.

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 1 | US8704922B2, mosaic processing method (weighted averages, color ratio or difference) | Fujifilm | pri. 2011-02-28; filed 2013-07-25 | 2031-07-29 | E1, E3, E5 | [link](https://patents.google.com/patent/US8704922B2/en) | **In force** | agent (Google Patents), 2026-12-27 |
| 2 | US8531563B2, color imaging apparatus with demosaicing | Fujifilm | pri. 2011-02-28; filed 2012-07-27 | 2031-07-29 | E1, E3, E5 | [link](https://patents.google.com/patent/US8531563B2/en) | **In force** | agent (Google Patents), 2026-12-27 |
| 3 | US9288454B2, color imaging apparatus (direction determination and demosaicing) | Fujifilm | pri. 2011-02-28; filed 2014-09-30 | 2031-07-29 | E1, E4, E5, E8 | [link](https://patents.google.com/patent/US9288454B2/en) | **In force** | agent (Google Patents), 2027-01-01 |
| 4 | US9313466B2, color imaging element | Fujifilm | pri. 2011-03-09 | not read | E1, E4 | [link](https://patents.google.com/patent/US9313466B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 5 | US9204020B2, color imaging apparatus | Fujifilm | pri. 2011-12-27 | not read | E1, E4 | [link](https://patents.google.com/patent/US9204020B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 6 | US9363491B2, imaging device, image processing device, method and program | Fujifilm | pri. 2013-03-05 | not read | E1, E4, E9 | [link](https://patents.google.com/patent/US9363491B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 7 | US9363493B2, image processing apparatus, method, medium | Fujifilm | pri. 2012-08-27; filed 2015-02-26 | 2033-08-21 | E1, E4 to E9 | [link](https://patents.google.com/patent/US9363493B2/en) | **In force** | agent (Google Patents), 2027-01-01 |
| 8 | US9325957B2, image processing device, method, medium | Fujifilm | pri. 2011-12-28 | not read | E1, E4 to E9 | [link](https://patents.google.com/patent/US9325957B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 9 | US9060159B2, image processing device and method | Fujifilm | pri. 2011-12-28 | not read | E1, E3 to E9 | [link](https://patents.google.com/patent/US9060159B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 10 | US8817141B2, image processing device and method | Fujifilm | pri. 2011-09-29 | not read | E1, E9, E10 | [link](https://patents.google.com/patent/US8817141B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 11 | EP2763417B1, filtering to reduce fixed pattern of the array period (claims read: no interpolation or direction step) | Fujifilm | pri. 2011-09-29; filed 2012-06-21 | 2032-06-21 (filing + 20) | E1, E9 | [link](https://patents.google.com/patent/EP2763417B1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 12 | US8854511B2, image processing apparatus and method | Fujifilm | pri. 2011-09-29 | not read | E1, E4 to E9 | [link](https://patents.google.com/patent/US8854511B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 13 | US10200663B2, image processing device, method, program | Fujifilm | pri. 2014-07-08 | not read | E1, E4 to E9 | [link](https://patents.google.com/patent/US10200663B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 14 | US9432643B2, image processing device and method | Fujifilm | pri. 2013-02-05 | not read | E1, E4 to E9 | [link](https://patents.google.com/patent/US9432643B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 15 | US20160080715A1, pixel interpolation device (application) | Fujifilm | pri. 2013-05-23 | not read | E3, E10 | [link](https://patents.google.com/patent/US20160080715A1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 16 | US20180040108A1, image processing device and method (application) | Fujifilm | pri. 2015-04-23 | not read | E1, E4 to E9 | [link](https://patents.google.com/patent/US20180040108A1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 17 | US9363435B2, moire-dependent low-pass filter processing | Fujifilm | pri. 2012-06-08 | not read | E9 | [link](https://patents.google.com/patent/US9363435B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 18 | US9172926B2, imaging device and image processing method (claims not read) | Fujifilm | pri. 2012-07-06; filed 2015-01-05 | 2032-12-28 | E1, E4 | [link](https://patents.google.com/patent/US9172926B2/en) | **Lapsed (fees)** | agent (Google Patents), 2026-12-27 |
| 19 | US9172927B2, imaging device and image processing method | Fujifilm | pri. 2012-07-06 | not read | E1, E4 | [link](https://patents.google.com/patent/US9172927B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 20 | US9148560B2, imaging device and image processing method | Fujifilm | pri. 2012-07-06 | not read | E1, E4 | [link](https://patents.google.com/patent/US9148560B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 21 | US9344620B2, imaging device and control method | Fujifilm | pri. 2012-09-19 | not read | E1, E10 | [link](https://patents.google.com/patent/US9344620B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 22 | US8810697B2, color mixing correction for such an array | Fujifilm | pri. 2011-07-13 | not read | E1 | [link](https://patents.google.com/patent/US8810697B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 23 | US8780239B2, signal value correction | Fujifilm | pri. 2011-07-13 | not read | E1 | [link](https://patents.google.com/patent/US8780239B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 24 | EP2685711B1, color image pickup element, 6x6 A/B array (claim 1 read) | Fujifilm | pri. 2011-03-09; filed 2011-07-29 | 2031-07-29 (filing + 20) | E1 | [link](https://patents.google.com/patent/EP2685711B1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 25 | EP2680589B1, color imaging device (claim 1 read: sensor) | Fujifilm | pri. 2011-02-21; filed 2011-07-29 | 2031-07-29 (filing + 20) | E1 | [link](https://patents.google.com/patent/EP2680589B1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 26 | US9431444B2, single-plate color imaging element | Fujifilm | pri. 2011-02-21 | not read | E1 | [link](https://patents.google.com/patent/US9431444B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 27 | US9210387B2, color imaging element and imaging device | Fujifilm | pri. 2012-07-06 | not read | E1 | [link](https://patents.google.com/patent/US9210387B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 28 | US9185375B2, color imaging element and imaging device | Fujifilm | pri. 2012-07-06 | not read | E1 | [link](https://patents.google.com/patent/US9185375B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 29 | US9184195B2, color imaging element and imaging device | Fujifilm | pri. 2012-07-06 | not read | E1 | [link](https://patents.google.com/patent/US9184195B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 30 | US9184196B2, color imaging element and imaging device | Fujifilm | pri. 2012-07-06 | not read | E1 | [link](https://patents.google.com/patent/US9184196B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 31 | US9219894B2, color imaging element and imaging device | Fujifilm | pri. 2012-07-06 | not read | E1 | [link](https://patents.google.com/patent/US9219894B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 32 | US9100558B2, color imaging element and apparatus | Fujifilm | pri. 2011-12-27 | not read | E1 | [link](https://patents.google.com/patent/US9100558B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 33 | US8730545B2, color imaging element, device, control program | Fujifilm | pri. 2011-03-24 | not read | E1 | [link](https://patents.google.com/patent/US8730545B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 34 | US8736743B2, color imaging element, device, control program | Fujifilm | pri. 2011-03-24 | not read | E1 | [link](https://patents.google.com/patent/US8736743B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 35 | US8804015B2, color imaging device | Fujifilm | pri. 2011-02-21 | not read | E1 | [link](https://patents.google.com/patent/US8804015B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 36 | US8743246B2, color imaging device | Fujifilm | pri. 2011-02-21 | not read | E1 | [link](https://patents.google.com/patent/US8743246B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 37 | US8456553B2, color imaging element | not read | not read | not read | E1 | [link](https://patents.google.com/patent/US8456553B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 38 | US8878970B2, color imaging apparatus | not read | not read | not read | E1 | [link](https://patents.google.com/patent/US8878970B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 39 | US8922683B2, color imaging element and apparatus | not read | not read | not read | E1 | [link](https://patents.google.com/patent/US8922683B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 40 | US9159758B2, color imaging element and device | not read | not read | not read | E1 | [link](https://patents.google.com/patent/US9159758B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 41 | US9324749B2, color imaging element and device | not read | not read | not read | E1 | [link](https://patents.google.com/patent/US9324749B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 42 | US8723993B2, imaging device and imaging program, 6x6 patterns | not read | not read | not read | E1 | [link](https://patents.google.com/patent/US8723993B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 43 | US8340407B2, demosaicing by comparing homogeneity arrays (claims read) | Cisco | pri. and filed 2009-01-14 | 2031-10-28 (adjusted) | E7, E8 | [link](https://patents.google.com/patent/US8340407B2/en) | **In force** | agent (Google Patents), 2026-12-27 |
| 44 | US10878533B2, demosaicing of color images, estimate of a missing color | Sony Mobile | not read | not read | E1, E3, E6 | [link](https://patents.google.com/patent/US10878533B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 45 | US8638342B2, demosaicing with weighted gradients | not read (Apple per a related application) | not read | not read | E4 | [link](https://patents.google.com/patent/US8638342B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 46 | US7502505B2, gradient-corrected linear interpolation | not read | not read | not read | E3, E4 | [link](https://patents.google.com/patent/US7502505B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 47 | US9844313B2, demosaicing images with highly correlated color channels | Intuitive Surgical | pri. 2011-02-14 | not read | E5 | [link](https://patents.google.com/patent/US9844313B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 48 | US8698885B2, same title as #47 | not read | not read | not read | E5 | [link](https://patents.google.com/patent/US8698885B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 49 | US8605164B2, homogeneity-based choice among directional results | not read | not read | not read | E7, E8 | [link](https://patents.google.com/patent/US8605164B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 50 | US20080253652A1, directional green with Laplacian term, median-filtered differences, multiple passes (application) | not read | not read | not read | E4, E5, E6, E9 | [link](https://patents.google.com/patent/US20080253652A1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 51 | US7791648B2, grant of application US20060087567A1: artifact removal with median-filtered color differences | STMicroelectronics (search excerpt) | not read | not read | E9 | [link](https://patents.google.com/patent/US7791648B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 52 | US20150195497A1, median filtering of chrominance after demosaicing (application) | not read | not read | not read | E9 | [link](https://patents.google.com/patent/US20150195497A1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 62 | US9479746B2, demosaicking artifact suppression (same title as #52) | not read | not read | not read | E9 | [link](https://patents.google.com/patent/US9479746B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 63 | US8086034B2, reducing color artifacts | not read | not read | not read | E9 | [link](https://patents.google.com/patent/US8086034B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 64 | US8165389B2, adaptive interpolation with artifact reduction | not read | not read | not read | E4, E9 | [link](https://patents.google.com/patent/US8165389B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 65 | US8035698B2, joint demosaicking and white balancing | not read | not read | not read | E2 | [link](https://patents.google.com/patent/US8035698B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 66 | US10726523B2, white balance gain on mosaic data with a highlight limit | not read (Canon per a search summary) | not read | not read | E2 | [link](https://patents.google.com/patent/US10726523B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 53 | US7643676B2, grant of application US20050200733A1: iterative adaptive interpolation (number, assignee and date from a search excerpt) | Microsoft or Malvar (sources differ) | filed 2005-01-29 | 2025-01-29 plus any adjustment (not read) | E6 | [link](https://patents.google.com/patent/US7643676B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 54 | US8270713B2, hardware-efficient demosaicing with direction choice | not read | not read | not read | E4 | [link](https://patents.google.com/patent/US8270713B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 55 | US7130491B2, interpolation with diagonal second-derivative terms | not read | not read | not read | E4 | [link](https://patents.google.com/patent/US7130491B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 56 | US7088392B2, adaptive demosaicing by neighborhood voting | not read | not read | not read | E8 | [link](https://patents.google.com/patent/US7088392B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 57 | US8144977B2, color interpolation (median filter search hit) | STMicroelectronics | pri. 2007-07-03 | not read | E9 | [link](https://patents.google.com/patent/US8144977B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 58 | US8233062B2, image processing apparatus (median filter search hit) | Sony | pri. 2009-01-23 | not read | E9 | [link](https://patents.google.com/patent/US8233062B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 59 | US8724895B2, reducing color artifacts | not read | not read | not read | E9 | [link](https://patents.google.com/patent/US8724895B2/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 60 | US7469059B1, block averaging of raw data without demosaicing | not read | not read | not read | E10 | [link](https://patents.google.com/patent/US7469059B1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 61 | US20180367775A1, luminance and chrominance from raw data without demosaicing (application) | Blackmagic Design | not read | not read | E10 | [link](https://patents.google.com/patent/US20180367775A1/en) | | fetch refused (HTTP 503), 2026-12-27 |
| 67 | EP2683167B1, imaging apparatus with direction determination and demosaicing (claim 1 read: apparatus only) | Fujifilm | pri. 2011-02-28; filed 2011-07-29 | 2031-07-29 (filing + 20) | E1, E4, E5, E8 | [EPO](https://data.epo.org/publication-server/rest/v1.2/patents/EP2683167NWB1/document.html) | | not fetched: Google Patents stopped, 2026-12-27 |
| 68 | EP2800376B1, line-thinned readout summing same-color pixels (claims read: imaging apparatus, method, program) | Fujifilm | pri. 2011-12-27; filed 2012-12-27 | 2032-12-27 (filing + 20) | E10 | [EPO](https://data.epo.org/publication-server/rest/v1.2/patents/EP2800376NWB1/document.html) | | not fetched: Google Patents stopped, 2026-12-27 |
| 69 | EP1967010B1, two-color clustering to reduce artifacts after a first demosaic (claim 1 read: method) | Microsoft | pri. 2006-01-30; filed 2007-01-25 | 2027-01-25 (filing + 20) | E9 | [EPO](https://data.epo.org/publication-server/rest/v1.2/patents/EP1967010NWB1/document.html) | | not fetched: Google Patents stopped, 2026-12-27 |
| 70 | US8761504B2, spatio-spectral color filter array design (search excerpt) | Harvard | pri. 2006-11-29 | not read | E1 | [link](https://patents.google.com/patent/US8761504B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 71 | US20100092082A1, wavelet analysis of mosaic images for denoising and demosaicing (application; inventor Hirakawa) | not read | not read | not read | E5, E9 | [link](https://patents.google.com/patent/US20100092082A1/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 72 | US7825965B2, direction choice at red and blue sites, then color differences | Seiko Epson | not read | not read | E4, E5 | [link](https://patents.google.com/patent/US7825965B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 73 | US8170331B2, pattern interpolation updating red and blue from interpolated green | not read | not read | not read | E5, E6 | [link](https://patents.google.com/patent/US8170331B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 74 | US8576313B2, color filters and demosaicing techniques (continuation of a 2009-10-30 application) | Searete | not read | not read | E1 | [link](https://patents.google.com/patent/US8576313B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 75 | US10223772B2, denoising and demosaicing artifact suppression (filed date from a search excerpt) | Algolux | filed 2017-03-22 | 2037-03-22 (filing + 20) | E9 | [link](https://patents.google.com/patent/US10223772B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 76 | US10735698B2, converting non-Bayer mosaic data to Bayer data | Qualcomm | pri. 2015-08-20 | not read | E1 | [link](https://patents.google.com/patent/US10735698B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 77 | US9344690B2, learned demosaicing for any array layout (design is not learned) | Microsoft | not read | not read | E1, E10 | [link](https://patents.google.com/patent/US9344690B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 78 | US10984504B2, demosaicing with angle compensation and defective pixel correction | Intel | pri. 2019-06-26 | not read | E9 | [link](https://patents.google.com/patent/US10984504B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 79 | US8743229B2, image processing for Bayer images (median filter search hit) | Samsung | pri. 2009-09-14 | not read | E9 | [link](https://patents.google.com/patent/US8743229B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 80 | US6975354B2, color filter array interpolation in a still camera | Texas Instruments | pri. 2000-07-14 (European counterpart EP1175101) | not read | E5 | [link](https://patents.google.com/patent/US6975354B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 81 | US20140139709A1, 6x6 color filter array (application) | Fujifilm | not read | not read | E1, E10 | [link](https://patents.google.com/patent/US20140139709A1/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 82 | WO2014030390A1, image processing device, imaging device, method and program, classified as demosaicing (title from a search excerpt) | Fujifilm | not read | not read | E4, E5 | [link](https://patents.google.com/patent/WO2014030390A1/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 83 | US8229212B2, interpolation system (title from a search excerpt) | not read | not read | not read | E5 | [link](https://patents.google.com/patent/US8229212B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 84 | US8571312B2, interpolation using color filter array pattern characteristics | not read | not read | not read | E3 | [link](https://patents.google.com/patent/US8571312B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 85 | EP1650979A1, image interpolation (application) | not read | not read | not read | E3 | [link](https://patents.google.com/patent/EP1650979A1/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 86 | US9686448B2, adaptive black level restoration | Apple | not read | not read | E2 | [link](https://patents.google.com/patent/US9686448B2/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 87 | US20110090242A1, demosaicing with weighted gradients (application) | Apple | not read | not read | E4 | [link](https://patents.google.com/patent/US20110090242A1/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 88 | US20190306472A1, method for a 6x6 color and wideband filter array (application) | not read | not read | not read | E1, E10 | [link](https://patents.google.com/patent/US20190306472A1/en) | | not fetched: Google Patents stopped, 2026-12-27 |
| 89 | WO2018077357A1, binning color filter array sensor (application) | not read | not read | not read | E10 | [link](https://patents.google.com/patent/WO2018077357A1/en) | | not fetched: Google Patents stopped, 2026-12-27 |

Status values: **In force**, **Lapsed (fees)**, **Expired (term)**, **Abandoned**, **Invalidated**,
**Not found**. **Checked** names who settled the status and when ("agent (Google Patents),
<date>" or a person's name and date), or, while Status is blank, why the lookup failed.

Expired by term (filing date + 20 years, plus any printed term adjustment, is in the past), listed
for completeness and needing no check:

- [US 4,642,678](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4642678), Kodak
  (Cok), filed 1986-02-03: hue interpolation (E5).
- [US 4,724,395](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/4724395), Polaroid
  (Freeman), filed 1986-12-29: median filtering of color differences (E9).
- [US 5,373,322](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5373322), Kodak
  (Laroche, Prescott), filed 1993-06-30: chrominance-gradient direction choice (E4, E5).
- [US 5,629,734](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5629734), Kodak
  (Hamilton, Adams), filed 1995-03-17: second-difference corrected interpolation (E4, E5).
- US 5,506,619, Kodak (Adams, Hamilton), filed 1995-03-17, as stated in the cross-reference of
  [US 5,629,734](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5629734): companion
  of the above (E4).
- [US 5,652,621](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5652621), Kodak
  (Adams, Hamilton), filed 1996-02-23: direction classifiers with thresholds (E4, E5).
- US 4,774,565, Polaroid (Freeman), median filtering of color differences (E9). The filing date
  1987-08-24 is the US priority (serial 88,801) printed in
  [EP 0 304 643](https://data.epo.org/publication-server/rest/v1.2/patents/EP0304643NWA2/document.html);
  a search excerpt ties that serial number to US 4,774,565.
- [EP 1 289 310](https://data.epo.org/publication-server/rest/v1.2/patents/EP1289310NWB1/document.html),
  Aptina (proprietor), filed 2002-05-03: adaptive demosaicing method (E4). Its US priority
  application 940825 (2001-08-27) was not identified by patent number or checked.
- [US 7,030,917](https://patents.google.com/patent/US7030917B2/enExample), Hewlett-Packard
  (Taubman), image demosaicing, priority 1998-10-23 (search excerpt; filing date and any term
  adjustment not read).
- US 5,382,976 (Hibbard), issued January 1995 according to the references printed on
  [US 5,652,621](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5652621); not
  itself read.

## Claim analysis

Stage 2, 2026-12-27: of the 17 rows chosen for this pass, 14 were read and 3 (rows 13, 16, 45)
were not. Rows 3, 7 and 43 were read again on 2027-01-01 against the
[corrected method](x-trans-demosaicing-method.md), whose section numbers their analysis uses. A verdict
compares claim text with **Planned design**. It is not a legal opinion on infringement or validity.

Except for row 43, the text is OCR of the USPTO's own PDFs, and **every quote below marked (OCR)
comes from it**, with line-break hyphens joined and obvious misread letters corrected. Term ends are
estimates: the earliest US or international filing date on the front page plus 20 years, plus any
printed adjustment. They ignore unpaid fees and the effect of a terminal disclaimer.

| Row | Patent | Status | Verdict | Deciding or missing element |
|---|---|---|---|---|
| 43 | US8340407B2 | In force | **Unclear** | neighborhood that "includes the same pixel locations as" the interpolation region |
| 1 | US8704922B2 | In force | Does not read | equal color proportions in every line; ratio or difference of weighted averages |
| 2 | US8531563B2 | In force | Does not read | the same two, and the imaging element |
| 3 | US9288454B2 | In force | Does not read | one of four directions, found from adjacent first-color mosaic pixels |
| 7 | US9363493B2 | In force | Does not read | 1:1 weights on every row and column of the mosaic area |
| 8 | US9325957B2 | status not checked | Does not read | extracting a region by spatial frequency; reducing chroma there |
| 9 | US9060159B2 | status not checked | Does not read | stored color mix ratios |
| 12 | US8854511B2 | status not checked | Does not read | defective pixel correction |
| 10 | US8817141B2 | status not checked | Does not read | larger-than-period filter with equal sums per position |
| 14 | US9432643B2 | status not checked | Does not read | point image restoration |
| 49 | US8605164B2 | status not checked | Does not read | signal intensity from saturation |
| 44 | US10878533B2 | status not checked | **Unclear** | "range value" |
| 50 | US20080253652A1 | application; status not checked | Does not read | updated gradients; inverse gradient weights; frequency transform |
| 6, 13, 16, 45 | see Candidates | status not checked | Unclear: claims not read | not analyzed |

### Row 43: US 8,340,407 B2 (Cisco). Verdict: Unclear

Source: page images of the USPTO PDF, read by the agent. The quotes are transcribed from those
images, not from a text layer. Front page: filed Jan. 14, 2009; term "extended or adjusted under
35 U.S.C. 154(b) by 1017 days", which gives 2031-10-28, as in the Candidates table. No earlier
priority is printed. Independent claims: 1 (method), 16 (computer-readable medium) and 31 (system
with memory and processors). None needs a sensor or camera, and the description says the technique
may run solely on a computer system (col. 6).

Claim 1, element by element:

| Claim 1 element | Planned design |
|---|---|
| "A computer-implemented method for generating an interpolated output image" | Met: demosaicing software on a computer. |
| "generating a first interpolation array, using one or more processors, for a portion of an input image based on a first interpolation region, wherein each pixel location in the portion includes a red color value, a green color value, or a blue color value, and the first interpolation array includes, at each pixel location in the portion, red, green, and blue (RGB) color values, at least one of which is interpolated" | Met by E4 and E5: one direction's full-color candidate. The claim is not limited to a Bayer array; the description gives Bayer as one embodiment. |
| "generating a second interpolation array based on a second interpolation region and including, at each pixel location in the portion, RGB color values, at least one of which is interpolated" | Met by E4 and E5: a second direction's candidate. |
| "generating a first homogeneity array based on the first interpolation array that includes, at each pixel location in the portion, a homogeneity value calculated based on a first homogeneity neighborhood that includes the same pixel locations as the first interpolation region" | **Deciding element.** E7 computes a homogeneity value per pixel and direction. Whether its neighborhood "includes the same pixel locations as" the interpolation region is unclear; see below. |
| "generating a second homogeneity array based on the second interpolation array that includes, at each pixel location in the portion, a homogeneity value calculated based on a second homogeneity neighborhood that includes the same pixel locations as the second interpolation region" | Same question, for the second direction. |
| "determining that, for a first pixel location in the portion, the homogeneity value in the first homogeneity array is greater than the homogeneity value in the second homogeneity array" | Met by E8, which finds the maximum, at any pixel where two directions differ. |
| "outputting to a display or to a memory the RGB color values at the first pixel location in the first interpolation array" | Met by E8 at any pixel where only one direction reaches 7/8 of the maximum: the average of one candidate is that candidate. Not met where several are averaged. |

Claims 16 and 31 recite the same steps as instructions on a medium and as a configured system, so
the same element decides them.

What decides it:

- **Broad reading:** a neighborhood "includes the same pixel locations" if it contains all of them
  and possibly more. E7 with E4 as tested below then meets the element.
- **Narrow reading:** the neighborhood has the same shape as the region. E7 then has no such
  element, since its window is the same square for every direction. The description supports this
  reading: it presents linear regions with roughly circular neighborhoods as the prior-art problem
  (col. 3, Figs. 3A and 3B) and gives matching locations as the advantage (col. 10).
- **Against the narrow reading:** claim 9 says "having the same pixel locations" where claim 1 says
  "includes the same pixel locations", so the two may differ in scope.

Triggered by E7 with E8. The options E3, E6, E9 and E10 play no part.

**Can a precise version avoid both readings?** The patent's interpolation region is the set of
pixels a direction is interpolated from: in its example, "the two pixel locations to the left" and
"the two pixel locations to the right" of the pixel (col. 10). Tested version: E4 uses samples up
to 3 pixels away along its direction.

- *Area E7 draws on.* A 3x3 count summed over 5x5 uses derivatives up to 3 pixels away on each axis.
  A derivative over adjacent pixels adds 1 along the direction, so the reach is 4.
- *Tested version:* every region reaches at most 3, so it lies inside. **The broad reading is met.**
- *Distance needed to fall outside:* at least one sample 5 or more pixels away along the direction
  (4 if the derivative's own reach is not counted). The claim needs only two directions whose
  regions are inside, so at least three of the four directions must reach that far.
- *What the array offers:* along a diagonal, the nearest same-color samples of a red or blue pixel
  are at 3 on both sides, so both diagonals stay inside. That alone meets the broad reading, whatever
  the horizontal and vertical directions use.
- *Shrinking E7 to a 3x3 count with no 5x5 sum:* the reach falls to 2 (1 without the derivative).
  The diagonals, at 3, are now outside. Horizontal and vertical are not: within 3 pixels, one axis
  has only greens at 1 on each side, and the other has greens at 1 and 2 and a same-color sample
  at 2. Forcing those axes out to samples at 4 or 6 fixes red and blue pixels only. At the green
  pixel in the center of each 3x3 block, E5's red and blue samples are at 1 and 2 on both axes. The
  patent lets the claimed "portion" be only some of the pixels (col. 9), so those pixels are enough.

**No natural version avoids the broad reading.** Any window centered on the pixel and wide enough to
be useful contains some direction's short region. Shrinking the window does not achieve it.

Prior art in this note that predates 2009-01-14: Hirakawa and Parks, ICIP 2003 and IEEE TIP 2005
(E7, E8; horizontal and vertical directions). The front page lists the 2005 paper, so the examiner
had it on record. The patent's own Fig. 3B, labeled prior art, shows a radius-two neighborhood that
contains the five-pixel horizontal and vertical regions of Fig. 3A, also labeled prior art. For E5:
US 5,373,322, filed 1993. Markesteijn's 2013 code is later than this patent and is not prior art
to it.

**Read again on 2027-01-01 against the corrected method: still Unclear, for the same words.** Claims 1, 16
and 31 were compared as OCR text, which drops a line in 16 and in 31; the 2026-12-27 reading used page images.

- *Which pixels are the region.* The description ties it to green: "the green color values are interpolated
  first using interpolation regions, and then the red and the blue color values are determined differently"
  (OCR, col. 8), even "in the same manner regardless of interpolation direction". So taking the diagonals'
  red and blue from a row or column (sections 3 and 4) does not take the design outside the claims.
- *Broad reading: met.* The first green estimate reaches 2 pixels on the row and column and 3 on the
  diagonals; red and blue reach at most 3. E7's 3x3 count and 5x5 sum cover 3 in every direction. The later
  passes depend on pixels further away, but E7's window includes the pixel itself, so the homogeneity value,
  traced back the same way, depends on all of them too. The region falls outside the window only if it is
  traced back and the window is not.
- *Narrow reading: not met.* E7's window is the same square for every candidate. No region is that square. The
  description names this as the problem to solve: noise arises "when the interpolation region is different than
  the neighborhood used to determine homogeneity" (OCR, col. 3). It also says the neighborhood "is the
  same as the interpolation region" (OCR, cols. 15 to 16).
- *Homogeneity value.* The description counts pixels whose color is within a threshold of the center's (cols.
  8 to 9). E7 counts small second differences. Claim 1 does not define the value, and that
  count appears only in dependent claim 8, so this difference is weak support for "does not read".
- *Pairing (section 10).* It compares the two sums of one direction's first and refined candidates. Read
  broadly, this is a second way to meet "greater than the homogeneity value in the second homogeneity array",
  since claim 1 does not say that the two regions must differ. Read narrowly, the arrays belong to different
  directions, as in every example. Pairing removes no claimed step, and E8 compares directions anyway.
- *Output.* Still met only where one candidate is left at the cut-off. Pairing leaves at most four, except
  on ties, so this may happen more often. It was not measured.

Against the prior art listed in this note (the papers were not read again):

| Part of the method | Difference from the prior art before 2009-01-14 |
|---|---|
| Row and column regions | None in kind: Hirakawa and Parks, and Fig. 3A. The weights and the array differ. |
| Diagonal regions, with red and blue from a row or column | Differs: none listed has diagonal candidates judged by homogeneity. |
| One window for every direction, and the larger count wins | None in kind: Hirakawa and Parks, and Fig. 3B. |
| Second differences, 8 times the smallest, 3x3 count, 5x5 sum | Differs in detail: they use distances in color, an adaptive threshold and a 3x3 average. |
| Pairing a direction's first and refined candidates | Differs: none listed compares the results of two passes. |

### Row 44: US 10,878,533 B2 (Sony Mobile). Verdict: Unclear, status not checked

Front page: international filing Jan. 21, 2016; adjustment 296 days; no earlier priority and no
terminal disclaimer printed. Estimated term end 2036-11-12. Independent claims: 1 (method), 17
(computer-readable medium), 18 (device), with the same steps. No camera is needed: the description
covers "a personal computer or server" (OCR, col. 5) and any color filter array (col. 6).

| Claim 1 element (OCR) | Planned design |
|---|---|
| "A computer-implemented method for interpolating a missing color at a current pixel in a color image produced by a digital image sensor having a color filter array, the current pixel having a current color that differs from the missing color" | Met by E4: green at a red or blue pixel. |
| "computing a range value for color values of pixels within a first local region around and including the current pixel, said range value being computed for one of: pixels having the missing color and pixels having the current color" | **Deciding element.** E4 finds the smallest and largest surrounding greens (the missing color) as limits. It never computes one from the other. |
| "computing an interpolation value at the current pixel as a function of the range value and color values for pixels having the missing color within a second local region around the current pixel" | Met if the two limits are a "range value": the limited estimate depends on them and on nearby greens. |
| "setting the missing color at the current pixel to the interpolation value" | Met by E4 and E8. |

What decides it:

- **Against:** the description says "the range of a set of data is given by the difference between
  the largest and smallest values in this set" (OCR, cols. 7 to 8). It uses that single number as a
  measure of "structural instability" to adjust the interpolation. E4 has no such number: it uses
  the smallest and largest values separately, as limits.
- **For:** claim 2 adds "computing a difference between the largest and smallest color values"
  (OCR), which suggests that claim 1's "range value" may be wider than the difference.

The description leans toward "does not read", but claim 2 keeps it open. Triggered only by E4's
last sentence. **Removing the limit takes the design outside all three independent claims**, since
each needs a range value. Replacing it with another limit built from smallest and largest
neighbors keeps the question. E3's fixed weights and E7's derivatives compute no range of missing-
or current-color samples.

Prior art in this note before 2016-01-21: Markesteijn's X-Trans code in dcraw, 2013-06-01, which
limits green to the range of surrounding greens ("What the 2013 code contains", below). Second-difference correction: US 5,629,734, filed 1995.

### Rows 1 and 2: US 8,704,922 B2 and US 8,531,563 B2 (Fujifilm). Verdict: Does not read

Priority Feb. 28 and Jul. 25, 2011 (Japan); both continue PCT/JP2011/067419, filed Jul. 29, 2011.
Row 1: filed Jul. 25, 2013, continuation of row 2, adjustment 0 days, **terminal disclaimer**.
Row 2: filed Jul. 27, 2012, adjustment 0 days. Estimated term end 2031-07-29 for both. The only
independent claims are claim 1 of each: a method (row 1), and an apparatus with the same steps
(row 2).

| Row 1, claim 1 element (OCR) | Planned design |
|---|---|
| (a) "acquiring a mosaic image from a single-plate color imaging element including color filters ... where all colors are periodically arranged in each line in the horizontal and vertical directions" | Met by the input and E1, if reading a raw file is "acquiring". |
| (b) "calculating weighted average values of each color through weighted average filters with predetermined filter coefficients" | Met by E3. |
| (b) "... set so that proportions of sums of the filter coefficients of each color in the lines in the horizontal and vertical directions are equal" | **No such element.** See below. |
| (c) "interpolating a pixel value of the target pixel based on a color ratio or a color difference between the calculated weighted average values of the color and the another color of the target pixel" | **No such element.** E3 outputs the average itself. |
| (d) "repeating the steps (b) and (c) while shifting the local area" | Shifting is met by E3; step (c) is not. |

- *Equal proportions.* The description makes the sums 1:1:1 in every row and column (col. 9). E3's
  1/distance squared weights do not. Around the green pixel in the center of a 3x3 block, the middle
  row sums to 2 for one of red and blue and 0.5 for the other, and the row above holds only one of
  them. The proportions are neither 1:1:1 nor the same from line to line.
- *E5* does use color differences, but between single samples and green estimated at the same pixel
  along one direction, not between averages from filters meeting that condition.
- *Row 2* also claims "a single-plate color imaging element" (OCR) as part of the apparatus, which
  the project does not make.

Two elements are missing, so no option of the design triggers these rows. Avoid adding a "local
average color ratio or difference" variant to E3: that is what they claim.

### Row 7: US 9,363,493 B2 (Fujifilm). Verdict: Does not read

Claims 1, 15 and 16 read again on 2027-01-01 against the corrected method. Status: in force.

Priority Aug. 27, 2012 (Japan); continuation of PCT/JP2013/072278, filed Aug. 21, 2013; filed Feb.
26, 2015; adjustment 0 days. Estimated term end 2033-08-21. Independent claims: 1 (processing
apparatus), 15 (method), 16 (recording medium). Claim 14 adds a camera. The description names "RAW
development software" on a personal computer (OCR, cols. 27 to 28) and shows this 6x6 array.

| Claim 1 element (OCR, shortened; 15 and 16 match) | Planned design |
|---|---|
| "acquire a mosaic image ... from an image pickup element provided with color filters" with first and second colors | Met by the input and E1. |
| "calculate a product-sum operation value for the first color and ... for each color among the second colors ... on a pixel value of a pixel of the first color and a pixel value of a pixel of each color of the second colors in a local area extracted from the mosaic image" | E3 has such sums. Each difference in E5 needs two colors at one pixel, and a mosaic pixel has only one, so at least one of the two is **estimated**, not a mosaic pixel's value. |
| "a ratio between a total sum of the first weighting coefficients and a total sum of the second weighting coefficients on pixel lines in the first direction and the second direction in the kernel size is 1:1" | **No such element.** E3 fails as in row 1. E5, written out in mosaic samples, fails for every kind of candidate; see below. |
| "calculate a pixel value of each color of the second colors ... based on the pixel value of the first color at the pixel position, and the product-sum operation value[s]" | Similar in form to E5. |

E5 in mosaic samples, worked out for red at a solitary green whose two row neighbors are red (section 4):

- *Row candidate.* The greens used lie in the same row, so that row can balance. The columns of the two red
  samples hold red weight and no green weight, so they are not 1:1.
- *Diagonal candidates, row line.* The reds lie in the row, but the greens estimated at them come from diagonal
  neighbors in other rows. The row itself now has red weight and no green weight. So color differences
  along a row or column move the diagonals **further** from the 1:1 condition, not closer.
- *Later passes* recompute green from measured greens and estimated red or blue. They calculate the first
  color, while the claims calculate "a pixel value of each color of the second colors" (OCR).

This is the closest of the "does not read" rows. If estimated values counted as pixels "in a local area
extracted from the mosaic image" (OCR), each difference in E5 would weight green and red or blue 1:1
on every line, for the diagonals as well. That was so before the correction too. The description treats
estimated greens separately, as G' (cols. 14 and 23), which supports the verdict. Prior art: color
differences with green estimated first, US 5,373,322, filed 1993.

### Row 3: US 9,288,454 B2 (Fujifilm). Verdict: Does not read

Claims 1, 11, 12 and 13 read again on 2027-01-01 against the corrected method. Status: in force. The OCR
drops the first line of claim 1, which its dependent claims call "the color imaging apparatus".

Priority Feb. 28 and Jul. 25, 2011 (Japan); filed Sep. 30, 2014, continuation of 13/560,458 (US
8,878,970, row 38), itself of PCT/JP2011/067420, filed Jul. 29, 2011; adjustment 0 days; **terminal
disclaimer**. Estimated term end 2031-07-29. Independent claims: 1 and 11 (apparatus with a color
imaging element, which the project does not make); 12 and 13 (methods, no sensor to be made).

| Claim 12 element (OCR, shortened) | Planned design |
|---|---|
| array with first filters adjacent to each other horizontally, vertically and on both diagonals; "acquiring a mosaic image" | Met by E1 and the input. |
| "acquiring ... pixel values which correspond to the first filters near the target pixel and are conterminously arranged in each of the horizontal direction, the vertical direction, the upper right oblique direction and the upper left oblique direction and determining which one ... is a correlation direction of luminance based on the pixel values of the conterminously arranged pixels" | **No such element.** E4 interpolates in every direction without choosing one. E5's two choices are between two lines, and use estimated greens; see below. E7 and E8 choose afterwards, from interpolated candidates. |
| "difference absolute values of pixel values of adjacent pixels are calculated in each of the horizontal direction, the vertical direction, the upper right oblique direction and the upper left oblique direction, and a direction with a minimum difference absolute value ... is determined as the correlation direction" | **Not met.** One choice in E5 sums absolute differences, but only for two lines, never an oblique one. |
| "a pixel value of a pixel of the another color in the correlation direction ... is used" | Met in part: E5 takes red and blue from the line it chose. That line is not the claimed "correlation direction". |

The method's two choices, which the first reading did not know of:

| The claims need | Red at blue, blue at red (section 3) | Solitary greens, diagonal candidates (section 4) |
|---|---|---|
| mosaic pixels of the first color | No. The center's green is estimated, and so are the ends', except the solitary green. | No. Only the center is measured. The greens at the ends are estimated. |
| "conterminously arranged" (adjacent) | In part: one line compares pixels at distance 1, the other at 3. | In part: distances 1 and 2. |
| one of four directions, two of them oblique | No: row or column. | No: row or column. |
| smallest absolute difference (claims 1, 12) | In part: sums of absolute differences, one of them doubled before comparing. | No: squares of second differences and of differences between color differences. |
| ratio closest to 1 (claims 11, 13) | No ratio. | No ratio. |

- *As a whole.* E7 does take second differences in all four directions, but from interpolated candidates in
  CIELAB, and uses the smallest to set a threshold, not to choose a direction. Adding E5's two choices to it
  still gives no direction found from adjacent green pixels of the mosaic.
- *Description.* It uses "the 2×2 G pixels adjacent to each other" (OCR, col. 11), to work "at minimum
  pixel intervals". This supports reading the words as measured greens that touch.

Claims 1 and 11 need the same direction determination, and the imaging element. Claims 11 and 13 use ratios
of adjacent pixels in place of differences. Choosing a direction from the raw 2x2 green blocks, for example
to save time, would bring this row into play.

### Row 49: US 8,605,164 B2 (Canon). Verdict: Does not read, status not checked

Priority Apr. 20, 2009 (Japan); filed Apr. 14, 2010; adjustment 508 days. Estimated term end
2031-09-04. Independent claims: 1 (apparatus) and 7 (method); claim 8 is a medium storing claim 7.
None needs a camera to be made.

| Claim 1 element (OCR, shortened) | Planned design |
|---|---|
| interpolation "in each of a plurality of predetermined directions" giving "a plurality of color image data" | Met by E4 and E5. |
| "calculating, based on dispersion of signals of pixels included in a predetermined-sized region, homogeneity of a pixel located in a center" | Arguably met by E7. |
| "calculating, based on saturation of signals of pixels included in the predetermined sized region, signal intensity of the pixel" | **No such element.** |
| evaluation value "by using homogeneity and signal intensity" | **No such element.** E8 uses homogeneity alone. |
| "select ... one signal" or generate one "by combining the signals" | Met by E8. |

The description measures signal intensity as saturation, computed from the size of the two chroma
values and averaged over the region (col. 9). E7 converts to luminance and two color differences,
but uses them only for how they change along a direction, never for how large they are. Adding a
"prefer the less saturated direction" test to E7 or E8 would bring this row into play. Prior art:
Hirakawa and Parks, 2003 and 2005, for everything except saturation.

### Rows 8, 9, 10, 12 and 14 (Fujifilm). Verdict: Does not read, status not checked

All have a missing element that nothing in E1 to E10 resembles. All cover processing on a computer
as well as cameras.

- **Row 8, US 9,325,957 B2.** Priority Dec. 28, 2011; PCT/JP2012/083220, filed Dec. 21, 2012; filed
  Jun. 27, 2014; adjustment 117 days; est. term end 2033-04-17. Independent claims 1, 8, 13, 14, 15,
  16. Each needs to "extract a region containing a spatial frequency at which the second color image
  is not reproducible while the first color image is reproducible" and to "reduce chroma of an image
  corresponding to the region" (OCR). E9 filters the whole image with a median and finds no such
  region. Acquiring the mosaic and demosaicing it are met. Limiting E9 to such regions would bring
  this row into play.
- **Row 9, US 9,060,159 B2.** Priority Dec. 28, 2011; PCT/JP2012/083838, filed Dec. 27, 2012; filed
  Jun. 27, 2014; adjustment 0 days; est. term end 2032-12-27. Independent claims 1, 2, 6, 7. Each
  needs a storage unit "configured to store each of color mix ratios corresponding to each of pixels
  in the IxJ pixels" and a correction with them, then a white balance gain calculated from average
  values (OCR). E2 applies a given white balance factor and corrects no color mixing. Applying
  white balance to the mosaic is met.
- **Row 10, US 8,817,141 B2.** Priority Sep. 29, 2011; PCT/JP2012/065837, filed Jun. 21, 2012; filed
  Jan. 24, 2014; adjustment 0 days; est. term end 2032-06-21. Published as US 2014/0139709 A1,
  **which is row 81**. Independent claims 1, 16, 17 (claim 18 adds a camera). Each needs a filter
  larger than the repeating pixel configuration, with coefficients weighted to the center and "sums
  of the filter coefficients ... which ... correspond to pixels that are in identical positional
  relationship on the pixel configuration of MxN pixels ... all equal to each other" (OCR). E3's 5x5
  window is smaller than the 6x6 tile, and its sums are not equal even for the 3x3 period of the
  green filters. E9 is a median with no coefficients. E10 averages one 3x3 block.
- **Row 12, US 8,854,511 B2.** Priority Sep. 29, 2011; PCT/JP2012/065836, filed Jun. 21, 2012; filed
  Mar. 26, 2014; adjustment 0 days; est. term end 2032-06-21. Independent claims 1, 11, 12. Each
  needs "first correction data containing a coordinate of a defective pixel" and a stored "correction
  pattern" (OCR). E1 to E10 correct no defective pixels, and no direction is determined in the
  independent claims. **A later dead-pixel step on this array needs its own check against this row.**
- **Row 14, US 9,432,643 B2.** Priority Feb. 5, 2013; PCT/JP2013/062466, filed Apr. 26, 2013; filed
  Jul. 27, 2015; adjustment 0 days; est. term end 2033-04-26. Independent claims 1 and 14 (claim 15
  is a medium for claim 14). Each needs "a point image restoration process on the luminance system
  image data", controlled by whether it would intensify aliasing (OCR). E1 to E10 restore no lens
  blur. Demosaicing is met. **A later lens-blur correction needs its own check.**

No terminal disclaimer is printed on these five. Direction determination appears in this group only
in dependent claims (row 12 claim 4, row 14 claim 11), as it does in row 7 (claim 10).

### Row 50: US 2008/0253652 A1 (Aricent). Verdict: Does not read

This is a published **application**. An application is not enforceable; whether it was granted, and
with what claims, was not checked. Priority Apr. 10, 2007 (India); filed Apr. 9, 2008; estimated
term end of any grant 2028-04-09. Independent claims as published: 1, 17, 34 (30 to 33 are programs
and media for claims 1 and 17).

- **Claim 1** estimates color values "based on the set of first gradient values", then "updating the
  first set of gradient values" from a second pixel's gradients, and "selecting one of the plurality
  of orientations ... based on the updated set" (OCR). Computing values in several orientations is
  met by E4. No single set of values in the design plays all three parts: E4's second difference
  feeds the estimate but is never updated or used to select, and E7's derivative is computed after
  the estimate.
- **Claim 17** needs "computing inverse gradient weighted average" (OCR). E8 averages without
  weights.
- **Claim 34** needs "a 1 dimensional frequency based transformation" (OCR). The design has none.

Prior art before 2007-04-10: US 5,373,322 (1993), US 5,629,734 (1995), Hirakawa and Parks (2003).

### Row 6: US 9,363,491 B2 (Fujifilm). Verdict: Does not read, status not checked

Filed Jul. 21, 2015, adjustment 0 days. Independent claims: 1 (imaging device), 21 (image processing
device comprising that device), 22 (method) and 23 (medium). Each needs the detection of "abnormal
oblique incident light" (OCR) from average values of four types of determination pixel. The design has no
such step. A later correction for light striking the sensor at an angle would need this patent checked.

### What the 2013 code contains

Every revision of dcraw.c was rebuilt from its author's
[RCS history](https://dechifro.org/dcraw/RCS/dcraw.c,v), and its `xtrans_interpolate` function compared:

| Revision | Date | The function |
|---|---|---|
| 1.455 | 2013-06-01 | Added |
| 1.456 | 2013-06-16 | Same; also same as the [GitHub mirror's commit](https://github.com/ncruces/dcraw/tree/dc658ae0d1367530369b7079b4e60421971652e7) of that date |
| 1.468 | 2015-01-30 | Red at blue pixels, and blue at red, may be taken from pixels 3 away |
| 1.472 | 2015-02-23 | Borders are filled in at the end |
| 1.478 | 2018-06-01 | Same as 1.472 |

Revision 1.455 already has the steps that matter to rows 43 and 44: each green estimate is limited to the
smallest and largest of the six surrounding greens; four directions are interpolated; neighbors within 8
times the smallest derivative are counted in a 3x3 window and summed over 5x5; and directions at 7/8 of
the maximum or more are averaged.

- **Row 44** was filed on 2016-01-21, after all of these. If its claims cover the limit on green, they
  cover what was already public.
- **Row 43** was filed on 2009-01-14, before all of these, so only the earlier papers count as prior art.
  On the broad reading, its claim also seems to cover the arrangement its own Figs. 3A and 3B label as
  prior art; on the narrow reading, E7 does not meet it. This is an argument, not a finding: a granted
  patent is presumed valid, and the 2005 paper was before the examiner.

### Design changes

The smallest set that would leave no Reads or Unclear among the 14 rows read. Image quality costs
are expectations, not measurements, and unread rows may still touch the changed design.

1. **E4: remove the limit to the range of the surrounding greens** (row 44). Expected cost: small to
   moderate. Overshoot, seen as bright or dark dots, at sharp high-contrast edges. A smaller fixed
   gain on the second-difference correction would reduce it, with slightly softer detail.
2. **E7 or E8: one of these** (row 43), to be confirmed by a person:
   - **E7: leave the pixel's own line out of each direction's window**, count only neighbors off
     that line, and drop the 5x5 sum, which would bring the line back. Every directional region
     has samples on that line, so the window does not contain it on either reading. Contrived, but
     the smaller change. Expected cost: moderate. More wrong directions, so more zipper and maze
     patterns, on one-pixel lines and in noise. **Doubtful since 2027-01-01:** at solitary greens the diagonal
     candidates take red and blue from a row or column, which a window without the diagonal can still contain.
   - **E8: always average at least the two best directions.** The output is then never one
     direction's values, so the last step is missing on either reading. Expected cost: moderate to
     large. Softer edges and some zippering wherever one direction is clearly right.

Choosing by the smallest summed derivative in place of a count is not a clean way out, since a low
derivative can itself be called a homogeneity value. Choosing from raw greens leads toward row 3.
Turning off E3, E6, E9 or E10 changes neither Unclear.

## Search log

All entries are dated 2026-12-27, except the last three. "Web" is a general web search returning about ten links, with
no total. "GP list" is the Google Patents result list
(`https://patents.google.com/xhr/query?url=...`); only the first 100,000 characters (about 25 to 30
results) of each page were read unless stated.

| Database | Query | Date | Hits | Result |
|---|---|---|---|---|
| Web | Hirakawa Parks adaptive homogeneity-directed demosaicing algorithm IEEE Transactions on Image Processing 2005 patent | 2026-12-27 | about 10 | paper; no patent |
| Web | Frank Markesteijn X-Trans demosaicing algorithm dcraw xtrans_interpolate homogeneity history dcraw 9.20 | 2026-12-27 | about 10 | attribution |
| Web | Fujifilm patent image processing device demosaicing 6x6 color filter array 2x2 green pixels direction correlation "basic array pattern" | 2026-12-27 | about 10 | #4, #42 |
| Web | Fujifilm US patent "imaging device" demosaicing X-Trans color filter "correlation direction" 2x2 G pixels US 8804012 OR US 9100558 image processing | 2026-12-27 | about 10 | #4 |
| Web | patents.google.com Fujifilm Hayashi "image processing device" "color imaging element" demosaicing direction of minimum brightness gradient G filters adjacent 2x2 patent US | 2026-12-27 | about 10 | #4 |
| Web | dcraw 9.16 OR 9.17 OR 9.18 "X-Trans" Markesteijn demosaic added 2013 changelog | 2026-12-27 | about 10 | lineage |
| Web | RawTherapee OR darktable 2014 "Markesteijn" X-Trans demosaic added commit release notes "3-pass" | 2026-12-27 | about 10 | lineage |
| Web | patent Hirakawa Parks "homogeneity" demosaicing inventor Cornell Research Foundation US patent mosaiced image interpolation direction selection | 2026-12-27 | about 10 | #43; no author patent |
| Web | site:patents.google.com Hirakawa Keigo inventor demosaicing patent US image interpolation "mosaic" Hirakawa University of Dayton | 2026-12-27 | about 10 | none confirmed on demosaicing |
| Web | LibRaw 0.16 changelog X-Trans support Markesteijn demosaic release date 2013 | 2026-12-27 | about 10 | lineage |
| Web | dpreview 2013 Frank Markesteijn X-Trans demosaicing dcraw 9.19 announcement Fuji X-Pro1 | 2026-12-27 | about 10 | lineage |
| Web | Hamilton Adams "adaptive color plane interpolation in single sensor color electronic camera" US patent 5629734 filing date; Laroche Prescott 5373322; Adams Hamilton 5652621 | 2026-12-27 | about 10 | nothing relevant |
| Web | Cok US patent 4642678 ...; Freeman US 4724395 median filter color samples Polaroid filing date | 2026-12-27 | about 10 | Cok |
| Web | Adobe Digital Negative DNG specification 1.0 September 2004 CFARepeatPatternDim CFAPattern tag color filter array description | 2026-12-27 | about 10 | tags; specification not read |
| Web | Condat "color filter array" random OR arbitrary pattern generic demosaicking variational 2009 paper; Lukac Plataniotis "Universal demosaicking ..." 2005 | 2026-12-27 | about 10 | Condat |
| Web | white balance before demosaicking color processing pipeline paper Adams Parulski Spaulding "Color processing in digital cameras" IEEE Micro 1998 | 2026-12-27 | about 10 | paper not read |
| Web | Fujifilm X-Trans color filter array announcement X-Pro1 January 2012 press release 6x6 array | 2026-12-27 | about 10 | announcement |
| Web | Cisco Kalman demosaicing patent 8340407 homogeneity claims directions interpolated images; US 8340407 claim 1 | 2026-12-27 | about 10 | #43 |
| Web | patent demosaicing X-Trans sensor non-Fujifilm assignee 6x6 color filter array interpolation method US patent Sony OR Samsung OR Apple OR Adobe OR Phase One | 2026-12-27 | about 10 | #44 |
| Web | Adobe patent "color filter array" demosaicing "non-Bayer" mosaic patterns US Chakrabarti OR Chan OR Paris ... | 2026-12-27 | about 10 | none added |
| Web | US10878533B2 ... Sony claims status; US9344690B2 Microsoft image demosaicing claims | 2026-12-27 | about 10 | neither shown |
| Web | "Demosaicing with The Bayer Pattern" OR dcraw half-size "-h" superpixel ... X-Trans third-size preview darktable 2014 | 2026-12-27 | about 10 | Bayer superpixel only |
| Web | Lukac Plataniotis "Universal demosaicking" ... Pattern Recognition 2005 DOI | 2026-12-27 | about 10 | not used |
| Web | Freeman US patent 4774565 "median filter" reconstructing missing color samples Polaroid filed | 2026-12-27 | about 10 | Freeman family |
| Web | US patent demosaicing "color difference" "median filter" false color suppression ... 2008 2010 claims Sony OR Canon OR Nikon OR Olympus ... | 2026-12-27 | about 10 | #50, #51, #52 |
| Web | patent generating preview image from raw mosaic data by averaging same color pixels in block without demosaicing reduced size display photo editing software | 2026-12-27 | about 10 | #60, #61 |
| Web | Markesteijn patent demosaicing inventor Frank Markesteijn | 2026-12-27 | about 10 | no patent by that name seen |
| Web | patent demosaicing green interpolation horizontal vertical diagonal directions second derivative clamp to range of neighboring green pixels US patent granted filed after 2007 | 2026-12-27 | about 10 | #45, #46, #50, #54, #55 |
| Web | patent iterative demosaicing refine green channel using previously estimated red and blue color difference multiple passes US patent | 2026-12-27 | about 10 | #44, #50, #53 |
| Web | patent demosaicing "homogeneity" count neighboring pixels threshold select interpolation direction CIELAB Apple OR Texas Instruments OR STMicroelectronics patent | 2026-12-27 | about 10 | #43, #45, #47, #56 |
| Web | Fujifilm European patent EP2763417 OR EP2685711 image processing device 6x6 color filter demosaicing direction determination claims | 2026-12-27 | about 10 | #24 |
| Web | Apple patent raw image processing demosaicing "non-Bayer" OR "color filter array" binning preview image signal processor US 2012 demosaic patent claims gradients Tg filter | 2026-12-27 | about 10 | Bayer or quad-Bayer; none added |
| Web | US 7,502,505 Malvar ... filing date; US 8,638,342 Apple ...; US 8,270,713 ... Micron filed | 2026-12-27 | about 10 | #46 grant only |
| Web | US20080253652A1 method of demosaicing digital mosaiced image inventor assignee granted patent number status | 2026-12-27 | about 10 | nothing on it |
| Web | US 7,469,059 raw grayscale data ... assignee filed; US 8,724,895 reducing color artifacts digital images filed | 2026-12-27 | about 10 | nothing on either |
| Web | Canon OR Nikon patent demosaicing generates plurality of interpolation images per direction evaluates homogeneity selects synthesizes ... | 2026-12-27 | about 10 | #47, #48, #49 |
| Web | 富士フイルム 特許 デモザイク 6×6 基本配列パターン 相関方向 画像処理装置 X-Trans JP patent image processing method program | 2026-12-27 | about 10 | no 6x6 method patent surfaced |
| Web | 马赛克 X-Trans 去马赛克 专利 CN 6×6 彩色滤光阵列 插值方法 大学 申请 demosaicing 6x6 CFA Chinese patent | 2026-12-27 | about 10 | no 6x6 method patent surfaced |
| Web | US 9,288,454 OR US 9,204,020 Fujifilm "color imaging apparatus having color imaging element" demosaicing claims weighted average | 2026-12-27 | about 10 | #3 |
| Web | US 5,629,734 "Adaptive color plan interpolation ..." Hamilton Adams filed March 17 1995 Eastman Kodak | 2026-12-27 | about 10 | patent document link |
| Web | US20060087567A1 demosaicing artifact removal STMicroelectronics status; US20180367775A1 Blackmagic raw image processing granted patent number | 2026-12-27 | about 10 | #51, #62, #63, #64 |
| Web | patent demosaic raw preview reduced resolution thumbnail from color filter array each block one pixel image editing application Adobe OR Apple patent raw file fast preview | 2026-12-27 | about 10 | none added |
| Web | patent white balance gain applied to mosaic data before demosaicing floating point no clipping highlight raw processing patent claims | 2026-12-27 | about 10 | #65, #66 |
| GP list | (demosaicing) assignee Fujifilm (2x2 G pixels) | 2026-12-27 | 50 | both pages read; #11, #19, #20 |
| GP list | ("color filter array" correlation direction interpolation 6x6) assignee Fujifilm, US | 2026-12-27 | 0 | none |
| GP list | ("basic array pattern") (demosaicing) (correlation direction) US | 2026-12-27 | 64 | all read; #1 to #42 mostly from here |
| GP list | ("X-Trans") (demosaic) | 2026-12-27 | 181 | first 32 read only |
| GP list | (demosaicing) (homogeneity) (direction) US, priority after 2006 | 2026-12-27 | 247 | first 25 read only |
| GP list | (demosaicing) ("median filter" "color difference") US, priority after 2006 | 2026-12-27 | 113 | first 28 read only; #57, #58 |
| GP list | (mosaic preview "without demosaicing") (reduced resolution ... average block) US, priority after 2006 | 2026-12-27 | 3 | read; not triaged |
| GP list | (demosaicing) ("arbitrary color filter array") US, priority after 2006 | 2026-12-27 | 0 | none |
| GP list | (demosaicing) (6x6) ("color difference") -(fujifilm) US | 2026-12-27 | 3 | only 1 shown |
| GP list | (demosaicing) ("homogeneity map") | 2026-12-27 | 4 | #43; others are non-US |
| GP list | ("mosaic image" demosaic) ("directional candidates" OR "candidate images" homogeneity) US | 2026-12-27 | 0 | none |
| GP list | ("color filter array" preview demosaicing) ("superpixel" OR "binning" ...) US | 2026-12-27 | 0 | none |
| GP list | (demosaicing) (homogeneity directional interpolation ...) US, filed 2006 to 2012 | 2026-12-27 | none | refused (503) |
| GP page | US8531563B2 (bibliography and citation lists) | 2026-12-27 | 1 | read |
| GP page | US8704922B2 (bibliography and citation lists) | 2026-12-27 | 1 | read |
| GP page | US9172926B2 | 2026-12-27 | 1 | read: Expired - Fee Related |
| GP page | US8340407B2 (status and claims) | 2026-12-27 | 1 | read: Active |
| dcraw | dcraw.c and RCS/dcraw.c,v at dechifro.org (read in parts) | 2026-12-27 | 2 | dates and logs above |
| EPO | publication server, EP2685711, EP2763417, EP2680589 | 2026-12-27 | 3 | read |
| USPTO | patent PDFs 4642678, 4724395, 5373322, 5629734 | 2026-12-27 | 4 | front pages read |
| USPTO | patent PDF 5652621 | 2026-12-27 | 1 | fetched, not read |
| Google patent images | US9313466.pdf | 2026-12-27 | 1 | scanned pages, not read |
| GP page | rows 3 to 10, 12 to 14, 19 to 21, 26 to 28 and 30 to 42, rows 15, 16, 29 (batch) | 2026-12-27 | none | refused (503) |
| GP page | rows 11, 17, 22 to 25, 44, 46 to 66 (batch), row 45 (single) | 2026-12-27 | none | refused (503) |
| GP page | US9313466B2 and US9288454B2, repeated single retries | 2026-12-27 | none | refused (503) |
| GP page | US5629734A | 2026-12-27 | none | refused (503) |
| Web page | Udayton lab software page (Hirakawa) | 2026-12-27 | 1 | read |
| Web page | Hirakawa and Parks, ICIP 2003 and TIP 2005 copies | 2026-12-27 | 2 | read |
| Web page | LibRaw xtrans_demosaic.cpp 0.22.3; darktable pull request 588; dechifro.org/dcraw | 2026-12-27 | 3 | read |
| Web page | Engadget X-Pro1 announcement | 2026-12-27 | 1 | read |
| Web page | hal-00814067 (Condat); dblp HirakawaP03 | 2026-12-27 | none | refused (bot check) |
| GP page | US9288454B2, second pass, one request at a time (3 tries, other searches between) | 2026-12-27 | none | refused (503) 3 in a row; all Google Patents fetching stopped |
| Web | inventor "Keigo Hirakawa" US patent granted Justia inventions color filter array | 2026-12-27 | about 10 | #70, #71 |
| Web | "Cornell Research Foundation" patent demosaicing color filter array interpolation inventor Thomas W. Parks | 2026-12-27 | about 10 | none |
| Web | "Markesteijn" inventor patent image processing US OR EP OR WO "Frank Markesteijn" | 2026-12-27 | about 10 | none by that name |
| Web | "Thomas W. Parks" inventor patent image interpolation demosaicing Muresan "optimal recovery" patent Cornell | 2026-12-27 | about 10 | none |
| Web | patent demosaicing white balance gains applied to raw mosaic before interpolation black level subtraction floating point image processing method claim | 2026-12-27 | about 10 | #45 mentions pre-demosaic gains |
| Web | US8743229 US10984504 US8259213 US10735698 patent demosaicing assignee filed abstract | 2026-12-27 | about 10 | #78 |
| Web | US 8,576,313 color filters demosaicing techniques claims; US 10,223,772 Algolux ... claims filed | 2026-12-27 | about 10 | #74, #75 |
| Web | US 11,516,402 Lux Optics ...; US 9,575,304 Huron ... | 2026-12-27 | about 10 | neither shown |
| Web | US 6,975,354 ... Texas Instruments filed; US 8,958,000 Fujifilm thinned readout; US 20240354896 Samsung ... | 2026-12-27 | about 10 | #80 |
| Web | patent demosaicing missing color weighted average same color pixels 5x5 window weights inverse square distance normalized arbitrary color filter array claim | 2026-12-27 | about 10 | none added |
| Web | patent demosaicing interpolate red minus green blue minus green color differences along each candidate direction non-Bayer 6x6 ... US | 2026-12-27 | about 10 | #72 |
| Web | patent iterative update of green using interpolated red and blue residual interpolation demosaicing Olympus OR Tokyo Institute of Technology US patent | 2026-12-27 | about 10 | #73 |
| Web | patent 3x3 pixel block mixed into one RGB pixel reduced image 6x6 color filter array thinning display live view Fujifilm pixel mixing ... US | 2026-12-27 | about 10 | #81 |
| Web | US 8743229 ... Samsung; US 10735698 Qualcomm converting non-Bayer color filter array claims filed | 2026-12-27 | about 10 | #76, #79 |
| Web | US 7643676 ...; US 7825965 ...; US 8170331 pattern interpolation assignee | 2026-12-27 | about 10 | nothing relevant |
| Web | "US 7030917" image demosaicing and enhancement Hewlett-Packard Taubman filed; "US 8229212" ... | 2026-12-27 | about 10 | US7030917 only |
| Web | "11516402" Lux Optics realtime image analysis and feedback patent claims | 2026-12-27 | about 10 | nothing |
| Web | "9575304" Huron Technologies pathology slide scanner patent demosaicing preview claims | 2026-12-27 | about 10 | nothing |
| Web | "8958000" Fujifilm Hayashi Tanaka imaging device thinned readout color filter patent filed | 2026-12-27 | about 10 | nothing |
| Web | "7643676" "adaptive interpolation" patterned sensors patent assignee inventor filed | 2026-12-27 | about 10 | #53 |
| Web | "7825965" interpolating missing colors in a color filter array patent assignee filed | 2026-12-27 | about 10 | #72 |
| Web | Fujifilm European patent image processing device 6x6 demosaicing direction discrimination method program EP granted ... EP 2800377 OR EP 2800382 | 2026-12-27 | about 10 | neither shown |
| EPO | publication server: EP2683167, EP2800376, EP1289310, EP1967010, EP0304643, EP1175101 | 2026-12-27 | 6 | read; #67 to #69 |
| USPTO | patent PDF 5652621 (read after the earlier fetch) | 2026-12-27 | 1 | read |
| USPTO | stage 2: patent PDF [8340407](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8340407) | 2026-12-27 | 1 | all 20 pages read as images; claims quoted |
| USPTO | stage 2: patent PDF 8704922 (2 tries) | 2026-12-27 | none | both fetches aborted, no reason given |
| USPTO | stage 2: patent PDF 8531563 (1 try) | 2026-12-27 | none | no data for 30 seconds; third failure in a row, the agent stopped fetching |
| USPTO | stage 2: PDFs of 8704922, 8531563, 9288454, 9363493, 9325957, 9060159, 8854511, 8817141, 9432643, 8605164, 10878533 and publication 20080253652, downloaded outside the agent's run with longer waits (as reported to the agent: the server was slow, not refusing) | 2026-12-27 | 12 | OCR text made locally. Front pages and all independent claims read; descriptions read in full for 10878533 and 20080253652, in part for 8704922, 9363493 and 8605164, otherwise not read |
| USPTO | stage 2: 9363491, 10200663, 20180040108, 8638342 | 2026-12-27 | none | not obtained |
| GP page | US9288454B2 (status) | 2027-01-01 | 1 | read: Active, anticipated expiration 2031-07-29; first 100,000 characters |
| GP page | US9363493B2 (status) | 2027-01-01 | 1 | read: Active, anticipated expiration 2033-08-21; first 100,000 characters |
| USPTO | OCR text of 9288454, 9363493 and 8340407, from the PDFs downloaded earlier | 2027-01-01 | 3 | independent claims and the description pages in the text read again; page images could not be opened |

Refused or failed: Google Patents answered HTTP 503 to most requests after a burst of fetches.
patents.justia.com, freepatentsonline.com and uspto.report answered 403 to direct fetches.
www.dechifro.org failed certificate validation (dechifro.org worked). One fetch of the US 5629734
PDF timed out before a second succeeded.

## Open uncertainties

From stage 2, for a person to settle:

- **Status still to check, of the 17 rows in this pass:** row 44 (Unclear), and rows 13, 16 and
  45 (claims not read). Rows 3, 7 and 43 have a status. Rows 8, 9, 10, 12, 14, 49 and
  50 do not read, so they need no status check unless the design changes.
- **Claims still to read:** rows 13, 16 and 45 of this pass, and the rows outside it. Row 16 is an
  application: the number of any granted patent is needed first.
- **Row 43:** does "a first homogeneity neighborhood that includes the same pixel locations as the
  first interpolation region" cover a larger square window that contains the region, or only a
  window of the same shape? On the first reading no natural version of E7 avoids it. Also, may the two
  "interpolation arrays" be one direction's first and refined candidates, which the pairing compares?
- **Row 44:** is a "range value" only the difference between the largest and smallest values, as the
  description says, or do the two limits used by E4 also count?
- **Row 7:** a person may want to confirm that greens estimated at red and blue pixels are not
  pixels "of the first color ... extracted from the mosaic image". The verdict rests on that, for the
  diagonal candidates too.
- **Rows 3 and 7:** the verdicts compare the claims' literal words. Whether a court could treat a
  different step as equivalent was not considered.
- **Corrected method:** the other rows, row 44 among them, have not been read again against it.
- **Design changes or acceptance:** settled. The developer chose the published algorithm unchanged,
  accepting the open questions on rows 43 and 44 ([ADR-0030](../adrs/0030-x-trans-files-are-demosaiced-with-markesteijn-s.md)).
- **Text quality:** the OCR of the deciding claim words was legible, so no PDF page was reread for
  them. A person relying on a quote should compare it with the PDF. The descriptions of rows 2, 3,
  8, 9, 10, 12 and 14 were not read in full, since their missing elements did not turn on a
  definition.

From stage 1:

No element's candidate search is covered: **the search for every element, E1 to E10, is
unfinished.** Queries were still turning up new candidates when the step ended.

Status and term:

- Only rows 1, 2, 3, 7, 18 and 43 have a Status; rows 3 and 7 got theirs on 2027-01-01. Rows 3 to 17, 19 to
  66 were refused by Google Patents (HTTP 503) on the first pass; rows 67 to 89 were never fetched there. On the second pass, three
  one-at-a-time fetches of row 3 were refused in a row and fetching from Google Patents stopped.
  For the rows stage 2 has not settled, a person needs to open each link. The same pages would give
  filing dates, term adjustments, assignees and claims that are "not read" in the table. For the
  rows read in stage 2, those details are under Claim analysis.
- Many rows have no filing date, so whether their term can still run is not established. Any of
  them may be expired or never granted. Applications may have been granted under another number or
  abandoned.
- Row 80's term may have ended: its European counterpart claims US priorities of 2000, and the
  US filing date was not read.
- A search excerpt, not a fetch of the page, reported row 51 as "Expired - Fee Related". Row 51's
  Status is left blank.
- Term end "filing + 20" (rows 11, 24, 25) ignores any adjustment and, for European patents, says
  nothing about which national validations are kept up.

Search coverage:

- Google Patents result lists were cut off after about 25 to 30 results a page. "X-Trans" (181),
  homogeneity (247) and median filter (113) were read only in part, and later list queries were
  refused.
- Citation lists were read for US8531563B2 and US8704922B2 only. Their "Families citing this
  family" list (about 96 entries for US8531563B2) was not read: it is on the Google Patents page,
  which was not fetched once refusals reached the limit. No other candidate's citations were
  followed.
- Espacenet, USPTO full-text search, J-PlatPat and CNIPA were not searched. Japanese and Chinese
  counterparts were not listed one by one; the Fujifilm family includes at least JP 2011-042514,
  JP 2011-162414, WO2012117583A1 and CN103283240B. European counterparts were checked only for
  a few patents. Fujifilm also has published US applications and EP members on the same array
  (for example US20130335603A1, US20140307121A1) that have no row here.
- Fujifilm list hits about autofocus, split-image display, phase-difference pixels, restoration
  filtering and pixel mixing were left out on their titles alone. Their claims were not read.
- Seen in searches and still not triaged, with no element established: US11516402, US9575304,
  US8958000, US20240354896, WO2023155999, WO2023188511A1, US4663655 (none of their claims or
  abstracts was seen).
- Left out after triage: US8259213 (Nikon; a search excerpt describes optical low-pass filter
  strength).
- E2, E3, E5, E6 and E10 each had only one or two element-specific web queries, and those queries
  still returned new numbers, so none of these searches is finished.

Claims that matter and were not read: the independent claims of most Fujifilm rows. Rows 26 to 42
are titled as color imaging elements or devices; whether any of them claims a method, a program or
an image processing device is not established. Of the rows whose titles or excerpts point at
processing, rows 4, 5, 13, 15, 16 and 19 to 21 are still unread.

Authors of the two closest methods:

- Hirakawa's lab page says
  ["Patent applications have been filed for many of these algorithms"](https://sites.google.com/a/udayton.edu/issl/software)
  and does not say which. No patent on adaptive homogeneity-directed demosaicing was found in web
  queries by inventor (Hirakawa, Parks) and assignee (Cornell Research Foundation). The Hirakawa
  results were rows 70 and 71. These were general web searches, not a patent office's inventor or
  assignee index.
- No patent by Markesteijn was seen in two web queries.

Prior art:

- E1: no dated source for the first use of a 6x6 lookup table in software. The Condat paper's page
  refused the fetch.
- E2: no dated source for scaling in floating point *without clipping* before interpolation.
- E4, E7, E8: Markesteijn's details were read in the current dcraw (rev. 1.478) and LibRaw sources,
  not in rev. 1.455 of 2013-06-01. Settled since: see Claim analysis, "What the 2013 code contains".
- E10: no dated source for per-color block averaging on the 6x6 array. dcraw's half-size method may
  differ from the design's.

The description of E1 (counts and 2x2 green blocks) is taken from the brief.

Sources cited but not read in full: the Fujifilm announcement (through Engadget), the Condat paper
(search excerpts only), Google Patents pages (first 100,000 characters), dcraw.c and its RCS file
(in parts), and the USPTO patent documents cited as prior art (bibliographic pages relied on).
