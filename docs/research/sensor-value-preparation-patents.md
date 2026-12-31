# Patent status of sensor value preparation before compression

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

This note is for GitHub issue #45. The listed candidates have been compared with the design, but **the
candidate search is unfinished**, so there may be others. See "Open uncertainties".

## Planned design

A desktop program saves one photo's raw sensor values losslessly into a project file and reads them
back exactly. The values are about 24 million 14-bit integers held as unsigned 16-bit, one color
(red, green or blue) per pixel in Fujifilm's 6x6 X-Trans pattern, not demosaiced. Before an
off-the-shelf general compressor (deflate or Zstandard), one or both of P1 and P2 run in Cahun's own
code. P1 may be chosen alone, so its evidence is kept apart.

- P1. Byte splitting ("shuffle"): the 16-bit values are written as all the low bytes, then all the
  high bytes, and that byte stream goes to the compressor. The reader reverses it.
- P2. Prediction from same-color neighbors:
  - P2a. Pixels stay in their original raster order (no splitting into color planes).
  - P2b. For each pixel, a fixed table for its position in the 6x6 pattern names the four nearest
    pixels of the same color that come earlier in raster order (rows above, or to the left in the
    same row). Near the edges, fewer are used, or a constant if there are none.
  - P2c. The prediction is the plain integer mean of those values. No adaptation, no choice between
    predictors, no gradient or edge test, no context modelling, no signalling.
  - P2d. The stored value is the difference modulo 2^16, possibly zigzag-mapped so that small
    negatives become small unsigned numbers.
  - P2e. The differences are byte split as in P1, then compressed with the general compressor. No
    Golomb/Rice code and no custom entropy code.
  - P2f. Decoding adds the same mean, computed from already decoded values, in raster order, on a
    general-purpose processor.

Fully lossless. Not in the design: lossy steps, quantization, wavelets or other transforms,
separating or transforming color planes, green-to-red/blue prediction, compression inside a camera
or sensor, block or tile rate control, video, learned models. The general compressors are covered
in `project-file-compressors-patents.md` and were not searched here.

## Summary

| Technique | Verdict | Confidence |
|---|---|---|
| P1, byte splitting alone | **Unclear** on one patent (row 66, Samsung). No listed patent reads on it. | Low to medium: claims seen as short quotations, search unfinished |
| P2, same-color mean prediction, then P1 | **Reads** on one patent (row 32, ARRI). **Unclear** on three (row 13, RED/Nikon; row 33, ARRI Europe; row 66, Samsung). | Medium for row 32, low for the rest |

Every other in-force candidate whose claims were seen does not read on P1 or P2. Row 70 has no verdict.

Changes to the design that would remove a deciding element (each needs its own check before use):

- **Rows 32, 33 and 13:** use the same neighbor offsets for every pixel, with no table by position. X-Trans repeats
  after six columns, after six rows, and after three rows with three columns either way. So the pixels six to the
  left, six above, and three above with three to the left or right always have the pixel's own color. The other
  pixel is then not "selected in dependence on the pixel group", and a lone green is never predicted from a block
  green. Outside the image, use a constant, so that edges need no separate rule. These neighbors are farther away;
  the effect on file size was not measured.
- **Row 40:** keep one compressor over one stream. Do not compress the low and high bytes at the same time.
- **Row 66:** leaving out P1 removes the byte rearrangement.

## Prior art

These are the earliest descriptions found in the searches below. They are not proven to be the
earliest that exist.

### P1, byte splitting

- HDF5 shuffle filter. Source comments date `H5Z__filter_shuffle` to Kent Yang, 13 November 2002,
  and `H5Z__set_local_shuffle` to Quincey Koziol, 7 April 2003
  ([H5Zshuffle.c](https://sources.debian.org/src/netcdf/1%3A4.9.3-1/plugins/H5Zshuffle.c), a later
  copy of the source).
- OpenEXR ZIP compressor: splits the bytes into two halves (alternate bytes), then takes byte
  differences, before zlib
  ([ImfZip.cpp](https://sources.debian.org/src/povray/1%3A3.7.0.8-1/libraries/openexr/IlmImf/ImfZip.cpp),
  copyright line 2004). The project says it was first released as open source in 2003
  ([About OpenEXR](https://openexr.com/en/rb-3.1/about.html), seen as a search extract). The 2003
  source was not read.
- Related, not a split: PNG filters each byte of a 16-bit sample against the same byte of the
  earlier sample ([RFC 2083](https://www.rfc-editor.org/rfc/rfc2083.txt), March 1997).

### P2a, P2d, P2f: raster-order prediction, modular difference, matching decoder

- ITU-T T.81 (lossless JPEG), approved 18 September 1992
  ([ITU record](https://www.itu.int/rec/T-REC-T.81-199209-I)). The predictor table in the
  [text](https://www.w3.org/Graphics/JPEG/itu-t81.pdf) could not be read here.
- TIFF 6.0, section 14, "Differencing Predictor", dated 3 June 1992: horizontal differencing, with
  16-bit subtraction modulo 2^16
  ([TIFF 6.0](https://www.itu.int/itudoc/itu-t/com16/tiff-fx/docs/tiff6.pdf), seen as search
  extracts only).
- PNG, W3C Recommendation of 1 October 1996: Average filter, difference modulo 256, raster order,
  then deflate ([PNG filters](https://www.w3.org/TR/PNG-Filters.html)).

### P2b, P2c: same-color neighbors at fixed positions, and their mean

- US 5,057,917, granted 1991: DPCM predictor averaging two earlier samples of the same color
  subcarrier phase, in broadcast video
  ([Justia](https://patents.justia.com/patent/5057917), seen as a search extract).
- PNG Average (1996, above): integer mean of two earlier neighbors, without regard to color filters.
- US 7,656,561 (Phase One, priority 31 May 2004): predicts a mosaic pixel from earlier pixels of the
  same color; its simplest case is the previous same-color pixel
  ([patent](https://patents.google.com/patent/US7656561B2/en)).
- Chung and Chan, "A lossless compression scheme for Bayer color filter array images", IEEE TIP
  17(2), February 2008, doi 10.1109/TIP.2007.914153
  ([record](https://ira.lib.polyu.edu.hk/handle/10397/1473?mode=full)). Context matching, color
  difference and Rice codes. The full text was refused (403).
- Zhang and Wu, "Lossless compression of color mosaic images", IEEE TIP 15(6), June 2006, doi
  10.1109/TIP.2005.871116 ([dblp](https://dblp.org/rec/journals/tip/ZhangW06), search extract).
  Uses wavelet packets and Golomb-Rice codes, unlike the design.
- X-Trans itself: Alexey Danilchenko's decoder for Fujifilm compressed RAF, published 13 May 2016
  ([LibRaw news](https://www.libraw.org/node/2191)). It predicts from nearby same-color values with
  an edge-directed weighted average
  ([source copy](https://third-party-mirror.googlesource.com/libraw/+/refs/heads/master/src/decoders/fuji_compressed.cpp)).
  It is adaptive, unlike P2c. In the current
  [LibRaw source](https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/fuji_compressed.cpp)
  (header "2016-2019 Alexey Danilchenko"), whether a red or blue pixel is interpolated or decoded also depends on
  its position, as in `if (r_even_pos & 3)`. The 2016 version was not read.
- JP4892869B2 (Nikon, filed 25 May 2005): lossless prediction of mosaic data. Its description has separate formulas
  for green and for red and blue, some of them averages of same-color neighbors, chosen per block
  ([patent](https://patents.google.com/patent/JP4892869B2/en), translation, paraphrased).

### P2e: difference, then a general compressor

- PNG (1996) and TIFF 6.0 (1992, with LZW) filter or difference first, as above.
- OpenEXR ZIP (2003 to 2004, above) joins a byte split, differences and zlib. It splits first and
  differences second, the reverse of P2e.

### Combination and related raw formats

- Adobe DNG 1.0.0.0, September 2004, stores mosaic data with lossless JPEG
  ([Wikipedia](https://en.wikipedia.org/wiki/Digital_Negative), search extract; specification not
  read). dcraw and LibRaw decode it
  ([LibRaw source](https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/decoders_dcraw.cpp),
  dcraw material 1997 to 2018).
- LOCO-I (DCC 1996, basis of JPEG-LS) and CALIC (Wu and Memon, IEEE Trans. Commun. 45(4), 1997,
  doi 10.1109/26.585919) are adaptive predictive coders
  ([LOCO-I record](https://collaborate.princeton.edu/en/publications/loco-i-a-low-complexity-context-based-lossless-image-compression-/),
  [CALIC record](https://dblp.uni-trier.de/rec/journals/tcom/WuM97.html), search extracts).

## Candidates

Patents that might cover an element of the design and might still be in force. "Element" says what the title, abstract
or claims appear to touch. Term end is Google's "anticipated" or "adjusted" expiration. "OK" in Checked means "agent
(Google Patents), 2026-12-31". A blank Status needs a human. Rows 63 to 72 were added in stage 2.

### RED family ("Video camera" and green-data processing; now listed as Nikon)

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 1 | US7830967B1 | Nikon | 2007-04-11 / 2010-07-12 | 2028-04-11 | P2 (mosaic compression; camera) | [link](https://patents.google.com/patent/US7830967B1/en) | In force | OK |
| 2 | US8174560B2 | Nikon | 2007-04-11 / 2008-04-11 | 2030-08-14 | P2 (camera) | [link](https://patents.google.com/patent/US8174560B2/en) | In force | OK |
| 3 | US8237830B2 | Nikon | 2007-04-11 / 2009-04-13 | 2029-04-14 | P2 (same-color data; camera) | [link](https://patents.google.com/patent/US8237830B2/en) | In force | OK |
| 4 | US8358357B2 | Nikon | 2007-04-11 / 2012-08-03 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/US8358357B2/en) | In force | OK |
| 5 | US8878952B2 | Nikon | 2007-04-11 / 2012-08-03 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/US8878952B2/en) | In force | OK |
| 6 | US9019393B2 | Nikon | 2007-04-11 / 2014-09-16 | 2028-04-11 | P2f (decompress raw; processing system) | [link](https://patents.google.com/patent/US9019393B2/en) | In force | OK |
| 7 | US9230299B2 | Nikon | 2007-04-11 / 2014-09-12 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/US9230299B2/en) | In force | OK |
| 8 | US9245314B2 | Nikon | 2007-04-11 / 2014-09-12 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/US9245314B2/en) | In force | OK |
| 9 | US9436976B2 | Nikon, RED | 2007-04-11 / 2015-01-29 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/US9436976B2/en) | In force | OK |
| 10 | US9596385B2 | Nikon | 2007-04-11 / 2016-10-13 | 2028-04-11 | P2 (electronic apparatus) | [link](https://patents.google.com/patent/US9596385B2/en) | In force | OK |
| 11 | US9787878B2 | Nikon | 2007-04-11 / 2015-12-17 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/US9787878B2/en) | In force | OK |
| 12 | US9792672B2 | Nikon | 2007-04-11 / 2016-06-01 | 2028-04-11 | P2 (capture devices and methods) | [link](https://patents.google.com/patent/US9792672B2/en) | In force | OK |
| 13 | US9521384B2 | Nikon | 2013-02-14 / 2014-02-13 | 2034-02-13 | P2b, P2c, P2d, P2f (mean of green neighbors subtracted from green) | [link](https://patents.google.com/patent/US9521384B2/en) | In force | OK |
| 14 | US9716866B2 | Nikon | 2013-02-14 / 2016-06-03 | 2034-02-13 | P2b, P2c, P2d (green average subtraction) | [link](https://patents.google.com/patent/US9716866B2/en) | In force | OK |
| 15 | US11503294B2 | Nikon | 2017-07-05 / 2021-02-03 | 2038-07-03 | P2 (mosaic compression in electronic devices) | [link](https://patents.google.com/patent/US11503294B2/en) | In force | OK |
| 16 | US11818351B2 | Nikon | 2017-07-05 / 2022-10-21 | 2038-07-03 | P2 (same family as 15) | [link](https://patents.google.com/patent/US11818351B2/en) | In force | OK |
| 17 | US12301806B2 | Nikon | 2017-07-05 / 2023-10-09 | 2038-08-10 | P2 (same family as 15) | [link](https://patents.google.com/patent/US12301806B2/en) | In force | OK |
| 18 | US10582168B2 | RED family | 2013-02-14 | not shown | P2 (same family as 13) | [link](https://patents.google.com/patent/US10582168B2/en) | In force | OK |
| 19 | US8872933B2 | RED family | 2007-04-11 / 2012-05-04 | not shown | P2 (video camera) | [link](https://patents.google.com/patent/US8872933B2/en) | Lapsed (fees) | OK |
| 20 | CN101689357B | Nikon | 2007-04-11 / 2008-04-11 | not read | P2 (camera) | [link](https://patents.google.com/patent/CN101689357B/en) | In force | OK |
| 21 | JP5231529B2 | RED | 2007-04-11 / 2008-04-11 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/JP5231529B2/en) | In force | OK; but see note below |
| 22 | EP2145330B1 | RED | 2007-04 / 2008-04 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/EP2145330B1/en) | | status ambiguous: page shows "Revoked" |
| 23 | EP2419879B1 | RED | 2009-04-13 / 2010-03-26 | 2030-03-26 | P2 (camera) | [link](https://patents.google.com/patent/EP2419879B1/en) | | status ambiguous: page shows "Not in force" |
| 24 | JP5773984B2 | RED | 2009-04-13 / 2010-03-26 | not read | P2 (camera) | [link](https://patents.google.com/patent/JP5773984B2/en) | Lapsed (fees) | OK |

Note on row 21: a trade article says Japan's Intellectual Property High Court upheld invalidation of
key claims on 30 June 2026
([Y.M.Cinema](https://ymcinema.com/2026/08/08/what-killed-red-compressed-raw-patent-japan/), search
extract). Google's status and this report disagree. A human should check J-PlatPat. Also in this family:
application US20200005434A1 shows [Abandoned](https://patents.google.com/patent/US20200005434A1/en).

### Raw, mosaic and 16-bit prediction, other holders

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 25 | US8065354B1 | NVIDIA | 2005-03-04 / 2005-04-27 | 2030-09-22 | P2c, P2d, zigzag (16-bit values to predictors and errors, made nonnegative; claims also quantize) | [link](https://patents.google.com/patent/US8065354B1/en) | In force | OK |
| 26 | US8023752B1 | NVIDIA | 2005-03-04 / 2005-04-27 | 2030-06-01 | P2f (decompression side of 25) | [link](https://patents.google.com/patent/US8023752B1/en) | In force | OK |
| 27 | US7599975B1 | NVIDIA | 2005-03-04 / 2005-04-27 | 2027-08-30 | P2f (decompression of 16-bit data) | [link](https://patents.google.com/patent/US7599975B1/en) | In force | OK |
| 28 | US9516197B2 (WO2016064583A1) | Pixspan | 2014-10-21 / 2014-10-21 | 2034-10-21 | P2 (lossless mosaic compression; claims also cluster blocks) | [link](https://patents.google.com/patent/US9516197B2/en) | Lapsed (fees) | OK |
| 29 | CN101902650B | IME, Chinese Academy of Sciences | 2009-05-27 / 2009-05-27 | 2029-05-27 | P2b (lossless Bayer; same-color neighbors) | [link](https://patents.google.com/patent/CN101902650B/en) | Lapsed (fees) | OK |
| 30 | US7480417B2 | Microsoft | 2004-10-19 / 2004-10-19 | 2027-06-07 | P2 (lossless mosaic; uses a color transform) | [link](https://patents.google.com/patent/US7480417B2/en) | Lapsed (fees) | OK |
| 31 | JP4884734B2 | Microsoft | 2004-10-19 / 2005-09-16 | 2025-09-16 | P2 (same family as 30) | [link](https://patents.google.com/patent/JP4884734B2/en) | Lapsed (fees) | OK |
| 32 | US11146787B2 | ARRI | 2018-09-12 / 2019-09-12 | 2040-01-29 | P2b, P2c, P2d (position groups, prediction, difference) | [link](https://patents.google.com/patent/US11146787B2/en) | In force | OK |
| 33 | EP3624455B1 | ARRI | 2018-09-12 / 2019-09-12 | 2039-09-12 | P2 (European member of 32) | [link](https://patents.google.com/patent/EP3624455B1/en) | In force | OK |
| 34 | EP3624456B1 | ARRI | 2018-09-12 / 2019-09-12 | 2039-09-12 | P2d, P2e (difference written in fixed-length words) | [link](https://patents.google.com/patent/EP3624456B1/en) | In force | OK; lapsed in some states |
| 63 | US10785493B2 | ARRI | 2018-09-12 / 2019-09-12 | 2039-09-12 | P2d, P2e (US member of 34) | [link](https://patents.google.com/patent/US10785493B2/en) | In force | OK |
| 35 | JP4892869B2 | Nikon | 2005-05-25 / 2005-05-25 | 2025-05-25 | P2 (lossless mosaic prediction, formula chosen per block) | [link](https://patents.google.com/patent/JP4892869B2/en) | Lapsed (fees) | OK |
| 36 | US9264728B2 (US20150201200A1) | Sony | 2014-01-10 / 2014-05-05 | 2034-08-07 | P2b, P2c (same-color and cross-color prediction) | [link](https://patents.google.com/patent/US9264728B2/en) | In force | OK |
| 37 | US9716889B2 | Sony | 2014-12-09 / 2014-12-09 | 2035-02-11 | P2b (intra and inter-color prediction for Bayer) | [link](https://patents.google.com/patent/US9716889B2/en) | Lapsed (fees) | OK |
| 38 | US8428120B2 | Taiwan Imagingtek | 2007-12-11 / 2007-12-11 | 2032-02-20 | P2 (direct Bayer video compression) | [link](https://patents.google.com/patent/US8428120B2/en) | In force | OK |
| 39 | US8406314B2 | Sharp | 2007-11-28 / 2007-11-28 | 2031-06-16 | P2 (two-dimensional DPCM with PCM escape) | [link](https://patents.google.com/patent/US8406314B2/en) | Lapsed (fees) | OK |
| 40 | US10798420B2 | Apple | 2017-02-28 / 2017-08-22 | 2037-08-22 | P1, P2c, P2d, P2e (predict single-channel image, split bytes, then compress) | [link](https://patents.google.com/patent/US10798420B2/en) | In force | OK |
| 41 | US12087019B2 | Samsung | 2020-07-16 / 2021-06-17 | 2042-09-18 | P2 (compression using saturated pixel) | [link](https://patents.google.com/patent/US12087019B2/en) | In force | OK |
| 42 | CN110996105B | Samsung | 2018-10-02 / 2019-09-20 | 2039-09-20 | P2 (variable-rate compression) | [link](https://patents.google.com/patent/CN110996105B/en) | In force | OK |
| 43 | CN108200429B | Shanghai Tongtu Semiconductor | 2017-12-28 / 2017-12-28 | 2037-12-28 | P2 (Bayer compression) | [link](https://patents.google.com/patent/CN108200429B/en) | In force | OK |
| 44 | CN110049337B | Ankon (capsule endoscope) | 2019-05-24 / 2019-05-24 | 2039-05-24 | P2 (Bayer compression) | [link](https://patents.google.com/patent/CN110049337B/en) | In force | OK |
| 45 | WO2019023709A1 | NVIDIA | 2017-07-28 / 2018-07-30 | none | P1 (high and low bits stored apart) | [link](https://patents.google.com/patent/WO2019023709A1/en) | | application, shown "Ceased"; US grants are rows 64, 65 |
| 64 | US11212539B2 | NVIDIA | 2017-07-28 / 2018-07-27 | 2040-02-28 | P1 (as row 45) | [link](https://patents.google.com/patent/US11212539B2/en) | In force | OK |
| 65 | US11871011B2 | NVIDIA | 2017-07-28 | not shown | P1 (as row 45) | [link](https://patents.google.com/patent/US11871011B2/en) | In force | OK |
| 46 | US8275207B2 (WO2007013335A1) | Panasonic | 2005-07-26 / 2006-07-19 | 2030-01-20 | P2b (same-color differences; quantizes) | [link](https://patents.google.com/patent/US8275207B2/en) | In force | OK |
| 47 | US9106250B2 (WO2011061885A1) | Panasonic | 2009-11-20 / 2012-05-18 | 2032-02-08 | P2b (left same-color neighbor; quantizes) | [link](https://patents.google.com/patent/US9106250B2/en) | In force | OK |
| 62 | US9113846B2 | Given Imaging | 2001-07-26 / 2004-11-18 | 2027-02-28 | P2b (compresses mosaic data using nearest same-color neighbors) | [link](https://patents.google.com/patent/US9113846B2/en) | In force | OK |
| 66 | US11323654B2 | Samsung | 2017-07-21 / 2018-06-21 | 2039-04-07 | P1 (raw data rearranged, then compressed) | [link](https://patents.google.com/patent/US11323654B2/en) | In force | OK |
| 67 | US12373989B2 | Apple | 2021-09-13 / 2022-01-28 | 2044-01-01 | P2 (lossless; prediction and difference) | [link](https://patents.google.com/patent/US12373989B2/en) | In force | OK |
| 68 | US10721470B2 | Fraunhofer | 2018-07-06 / 2018-07-06 | 2038-10-15 | P2 (Bayer raw compression) | [link](https://patents.google.com/patent/US10721470B2/en) | In force | OK |
| 69 | US12333673B2 | intoPIX | 2019-10-30 / 2020-10-30 | 2041-12-25 | P2 (decorrelates mosaic data) | [link](https://patents.google.com/patent/US12333673B2/en) | In force | OK |
| 70 | JP6986868B2 | Canon | 2017-06-19 / 2017-06-19 | 2037-06-19 | Raw compression by wavelets and quantizing | [link](https://patents.google.com/patent/JP6986868B2/en) | In force | OK; claims not on page |
| 71 | US10497093B2 | Canon | 2016-09-30 / 2017-09-28 | 2038-02-10 | Raw compression after a tone change | [link](https://patents.google.com/patent/US10497093B2/en) | In force | OK |
| 72 | US8031937B2 | InterDigital | 2007-04-04 / 2007-12-10 | 2030-08-02 | Tile compression; neighbor prediction in dependent claims | [link](https://patents.google.com/patent/US8031937B2/en) | In force | OK |

### Broad mosaic compression that changes color planes (outside the design, listed to be safe)

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 48 | US8345969B2 | GoPro | 2006-03-22 / 2011-08-02 | 2027-03-22 | Mosaic compression with plane differences | [link](https://patents.google.com/patent/US8345969B2/en) | Lapsed (fees) | OK |
| 49 | US8538143B2 | GoPro | 2006-03-22 / 2012-11-21 | 2027-03-22 | Same family as 48 | [link](https://patents.google.com/patent/US8538143B2/en) | Lapsed (fees) | OK |
| 50 | US9736384B2 | GoPro | 2006-03-22 / 2016-07-20 | 2027-03-22 | Same family as 48 | [link](https://patents.google.com/patent/US9736384B2/en) | Lapsed (fees) | OK |
| 51 | US10212352B2 | GoPro | 2006-03-22 / 2017-07-19 | 2027-03-22 | Same family as 48 | [link](https://patents.google.com/patent/US10212352B2/en) | In force | OK |
| 52 | US11297337B2 | GoPro | 2006-03-22 / 2020-02-24 | 2027-07-15 | Same family as 48 | [link](https://patents.google.com/patent/US11297337B2/en) | In force | OK |
| 53 | US10848730B2 | Blackmagic | 2017-06-15 / 2018-06-13 | 2038-06-13 | Raw mosaic turned into luma and chroma, then compressed | [link](https://patents.google.com/patent/US10848730B2/en) | In force | OK |

### P1, byte splitting

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 54 | US10819369B2 | ZeroPoint Technologies | 2015-05-21 / 2019-10-15 | 2036-05-20 | P1 (dependent claims mention most significant bytes) | [link](https://patents.google.com/patent/US10819369B2/en) | In force | OK |
| 55 | US10062143B2 | AMD | 2016-09-12 / 2016-09-12 | 2036-09-30 | P1 (byte sorting in dependent claims) | [link](https://patents.google.com/patent/US10062143B2/en) | In force | OK |
| 56 | US8243086B1 | NVIDIA | 2007-12-13 / 2007-12-13 | 2030-04-17 | P1 (GPU variable-length compression) | [link](https://patents.google.com/patent/US8243086B1/en) | In force | OK |
| 57 | US8254701B1 | NVIDIA | 2007-12-13 | 2031-02-09 | P1 (same group as 56) | [link](https://patents.google.com/patent/US8254701B1/en) | In force | OK |
| 58 | US8295621B1 | NVIDIA | 2007-12-13 | 2031-08-22 | P1 (decompression side of 56) | [link](https://patents.google.com/patent/US8295621B1/en) | In force | OK |
| 59 | US9298730B2 (WO2014006465A1) | International Medical Solutions | 2012-07-04 / 2012-07-04 | 2032-12-12 | P1 (high and low bytes of a 16-bit image) | [link](https://patents.google.com/patent/US9298730B2/en) | In force | OK |
| 60 | US10602174B2 (US20180041766A1) | Intel | 2016-08-04 / 2017-01-23 | 2037-12-22 | P1, P2 (neighbor prediction, error, lossless) | [link](https://patents.google.com/patent/US10602174B2/en) | In force | OK |
| 61 | US12776071B2 (US20250014227A1) | Huawei | 2022-03-23 / 2024-09-19 | 2043-09-14 | P1, P2 (fitted regression; dependent claims split residuals into high and low bytes) | [link](https://patents.google.com/patent/US12776071B2/en) | In force | OK |

Expired by term (filing date + 20 years, plus any printed term adjustment, is in the past), needing no check:

- US7656561B2, Phase One, filed 2004-06-14, adjusted expiration 2026-04-30, Google shows "Expired -
  Lifetime" ([link](https://patents.google.com/patent/US7656561B2/en)). Same-color raw prediction.
- US6744929B1, Nikon, filed 1999-12-20, expiration 2019-12-20, "Expired - Lifetime"
  ([link](https://patents.google.com/patent/US6744929B1/en)). Raw image data compression.
- US7412104B2, Pixspan, filed 2006-01-30, adjusted expiration 2026-10-10, "Expired - Lifetime"
  ([link](https://patents.google.com/patent/US7412104B2/en)). Its description averages nearest neighbors.
- US7184603B2, Smith Micro, filed 2005-01-04, adjusted expiration 2025-06-25, "Expired - Lifetime"
  ([link](https://patents.google.com/patent/US7184603B2/en)). Lossless compression by blocks.

Lapsed for unpaid fees, found in stage 2 ("Expired - Fee Related"): US8311107B2 (Fujitsu), US7593148B2 (Olympus),
US10304420B2 (Samsung), and US20210337218A1, granted as US11405622B2 (Apple). Applications still pending:
CN120547343A (VeriSilicon, 2025) and CN122660641A (2026).

## Claim analysis

**How the claims were read.** Each granted patent's page was fetched from Google Patents, whose text may be OCR. The
fetch tool does not return the page itself: a model reads it and passes on quotations of at most 125 characters, with
the rest paraphrased. So no claim was seen whole. Words in quotation marks below are those quotations. A human must
check the deciding words against the granted text. A verdict compares text. It is not a legal opinion.

### Row 13, US9521384B2: green average subtraction

Independent claims 1, 16, 17 and 18. Claim 17 needs no camera as part of the apparatus, so it is the closest.

| Claim 17 element | Planned design (P2) |
|---|---|
| "An apparatus for processing mosaiced color image data", with "at least one memory device" and "one or more hardware processors" | A computer running Cahun on mosaic data. Met. |
| "access mosaiced color image data from the memory device" | Cahun reads the mosaic values. Met. |
| data "acquired by one or more image sensors of a video camera" | **Unclear.** The photo is a still from a Fujifilm camera, most of which also record video. |
| "a first green color channel, a second green color channel, a red color channel, and a blue color channel" | **Unclear.** The design names one green color, not two channels. See below. |
| for each of a plurality of second-green elements, "modifying an initial value corresponding to the respective picture element using a calculated value" | P2d subtracts the mean from the green value. Met if a second green channel exists. |
| value "derived from values of a plurality of picture elements of the first green color channel", "that are in spatial proximity to the respective picture element" | P2b and P2c use the mean of up to four near greens. Met if those greens are the first channel. |
| "compress the transformed mosaiced color image data to generate compressed mosaiced color image data" | P2e. Met. |
| result "can be decompressed and demosaiced and includes the second green color channel that has been transformed" | P2f restores the mosaic. Met. |

Why the green channels are unclear. In the standard X-Trans layout, some greens form 2x2 blocks and others stand
alone between four diagonal greens. For a lone green, the four nearest earlier greens all belong to
blocks. If the lone greens are called the second channel and the block greens the first, P2 does what the claim
says to every lone green. The claim does not say that the first green must stay unmodified, or that the pattern is
Bayer (dependent claim 11 adds Bayer). Against that, X-Trans has no named pair of green channels, and P2 treats
every green alike. The claim needs no subtraction from red or blue, no compression ratio and no lossy step.

- Claims 1 and 16: P2 has no video camera that acquires the data and stores the result ("storing the compressed
  mosaiced color image data in at least one memory device of the video camera"; "A video camera, comprising:").
- Claim 18 (decoding): the data must have been "encoded by one or more processors of the video camera". Cahun does its
  own encoding on a computer, so P2f lacks this element.
- Dependent claims 2 and 3 add "subtracting the calculated value from the initial value" and "an average of the
  values of the plurality". P2 does both.

**Verdict, P2: Unclear** (claim 17: "a first green color channel, a second green color channel", then "video camera").
**Verdict, P1: Does not read** (no pixel value is modified from other pixels).
Prior art that predates 14 February 2013: US 5,057,917 (1991) and PNG Average (1996) for a mean of earlier samples,
Zhang and Wu (2006) and Chung and Chan (2008) for mosaic data, and US7656561 (2004) for same-color prediction. None was
compared with the claim.

### Row 32, US11146787B2: neighbors chosen by pixel group

Claim 1 (method) is the only claim that stands alone. Claims 24 to 28 (program, medium, apparatus, motion picture
camera) all refer to claim 1. No claim covers decoding.

| Claim 1 element | Planned design (P2) |
|---|---|
| "A method of compressing image data (10) that comprise a plurality of pixel values", "in an arrangement of rows (16) and columns (14)" | Raster of sensor values. Met. |
| each row or column is "a pixel alignment having a predetermined order (R) of pixels" | Rows, left to right. Met. |
| "associating the respective pixel (12') with one of a plurality of pixel groups", "in accordance with a predetermined grouping scheme" | P2b picks a table entry from the position in the 6x6 pattern. The entries act as groups. Met. |
| each group is "defined by the pixels of a plurality of" alignments "or by a subset of pixels of a plurality of predetermined pixel alignments" | Each position recurs in every sixth row, so it is a subset of pixels of many rows. Met. |
| "determining an estimated pixel value of the respective pixel" from "at least one predetermined other pixel" | P2c, the mean of earlier same-color pixels. Met. |
| the other pixel "being selected in dependence on the pixel group of the respective pixel" | P2b: the table names the neighbors for each position. Met. |
| "forming a difference value" from the pixel and "the estimated pixel value" | P2d. Met. |
| "encoding the difference value (D1, D2, D3) using an encoding process" | P2e. The claim names no code (dependent claim 22 adds Golomb-Rice). Met. |

Dependent claims 2 ("correspond to the same color"), 7 ("formed by a mean value of the pixel values") and 8 (the other
pixel "is before the position of the respective pixel") also describe P2.

**Verdict, P2: Reads** (claim 1, when compressing). **Verdict, P1: Does not read** (no estimated value).
Prior art that predates 12 September 2018: the X-Trans decoder in LibRaw (May 2016), whose current source has steps
that depend on position; JP4892869B2 (2005), with different formulas for green and for red and blue; Chung and Chan
(2008), Zhang and Wu (2006) and US7656561 (2004). None was compared with the claim.

### Row 33, EP3624455B1: European member of row 32

Claim 1 is the only claim that stands alone. No claim covers decoding. The claims read were an English translation.
Claim 1 has the elements of row 32 and adds three limits:

- For the first pixel group, the pixel and its other pixel "belong to the same pixel alignment (14)" (row or column).
- For the second, the estimate depends "on a plurality of predetermined other pixels" in "at least one other pixel
  alignment".
- The alignments of the two groups are "defined alternatingly pairwise in the arrangement of pixels (12)".

P2b does not set out to alternate rows or columns: its table repeats every six rows, and one row can hold both kinds.
But the US claim (row 32) covers "at least some" pixels, and a reader could pick out a subset that alternates.

**Verdict, P2: Unclear** ("defined alternatingly pairwise"). **Verdict, P1: Does not read** (no estimated value).

### Row 40, US10798420B2: residuals split into two byte streams

Independent claims 1 (method), 7 (device) and 14 (stored program). Priority 28 February 2017.

| Claim 1 element | Planned design (P2 with P1) |
|---|---|
| "receiving a single-channel image comprised of a collection of pixel intensity values" | **Unclear.** A mosaic has one value per pixel but three colors. |
| prediction "based on at least one neighboring" pixel | P2b, P2c. Met. |
| error found "by determining a difference between the predicted pixel intensity value and the pixel intensity value" | P2d. Met. |
| "wherein the prediction error includes a sign bit and magnitude bits" | Zigzag keeps the sign in the lowest bit, so arguably met. Plain modulo 2^16 values have no separate sign and magnitude. |
| first byte stream: "(1) a first group of least significant bits of the magnitude bits, and (2) the sign bit" | Arguably met by the low bytes of zigzag values. Not met by plain modulo values, whose top bit goes to the high bytes. |
| second byte stream: "a second group of most significant bits of the magnitude bits" | High bytes. Met. Claim 14 has no separate step for this. |
| "compressing the first and second byte stream using a first and a second compressor, respectively" | **Not met.** P1 writes one stream, low bytes then high bytes, to one compressor. |
| "the first and second compressors separately and concurrently perform a same compression technique" | **Not met**, as above. All three independent claims have these words. |
| "combining the outputs to produce a compressed single-channel image" | Not met. There is one output. |

**Verdict, P2 with P1: Does not read** (missing: two compressors run "separately and concurrently"). This holds only
while the low and high bytes go through one compressor as one stream. Compressing the two halves at the same time on
two threads, with zigzag, would supply the missing element.
**Verdict, P1 alone: Does not read** (also has no prediction error). HDF5 shuffle (2002), OpenEXR ZIP (2003 to 2004) and
PNG (1996) predate the priority date.

### Row 66, US11323654B2: raw data rearranged before compression

Claim 1 needs "an image sensor module", which the design lacks. Claim 12 (method) does not:

| Claim 12 element | Planned design (P1) |
|---|---|
| "A method in which an electronic device processes an image, the method comprising:" | A computer. Met. |
| "obtaining raw image data corresponding to light reflected from a subject or light generated by the subject;" | Cahun reads the sensor values from a file. Met, unless "obtaining" means capturing. |
| "changing an array of at least one sub image data included in the raw image data from a first array to a second array" | **Unclear.** P1 reorders the bytes inside the values, not the pixels. The description, as reported, rearranges pixels. |
| "based on predetermined rearrangement information" | P1's order is fixed. Met. |
| "compressing the rearranged sub image data." | Met. |

**Verdict, P1: Unclear** ("an array of at least one sub image data"). **Verdict, P2 with P1: Unclear**, but weaker:
what P1 reorders there is differences, not data "included in the raw image data". HDF5 shuffle (2002) and OpenEXR ZIP
(2003 to 2004) predate 21 July 2017. Neither source is about raw sensor data.

### Other candidates

"Missing" names the element that every independent claim has and the design lacks.

| Row | Patent | Independent claims | Missing element | P1 | P2 |
|---|---|---|---|---|---|
| 14 | US9716866B2 | 1, 19, 24 | A device that itself has "one or more image sensors". Claims 1 and 19 also need "A portable electronic device capable of capturing digital images"; claim 24 is a decoding system that still lists the sensors. The green steps are as in row 13. | Does not read | Does not read |
| 18 | US10582168B2 | 1, 16, 21 | A device or system with "one or more image sensors". Also changes red and blue using "green picture elements". | Does not read | Does not read |
| 15 | US11503294B2 | 1, 18 | An image sensor step or part, "transform coefficients", and "quantize the transform coefficients". | Does not read | Does not read |
| 16, 17 | US11818351B2, US12301806B2 | 16: 1, 14. 17: 1, 15 | As row 15. Row 16 also "apply a lossy transform to the motion video image data". The method claims (14, 15) were partly paraphrased. | Does not read (both) | Does not read (both) |
| 1 | US7830967B1 | 1, 18 | "A video camera comprising:", at "at least about 23 frames per second", "substantially visually lossless". | Does not read | Does not read |
| 2 | US8174560B2 | 1, 6, 11, 12 | A video camera, or "recording a motion video with a camera" (claim 6), and "substantially visually lossless". | Does not read | Does not read |
| 3 | US8237830B2 | 1, 9, 18 | No camera in claims 1 and 18. All reduce noise and change two colors from the third: claim 1 "A method of reducing noise in an image", "an average of the third image data"; claim 18 "compresses the modified, denoised image data"; claim 9 is a camera. P2 removes no noise and mixes no colors. | Does not read | Does not read |
| 4 | US8358357B2 | 1, 25 | A video camera, and "a compression ratio of about 6:1". | Does not read | Does not read |
| 5 | US8878952B2 | 1, 12 | A pixel changed from pixels of another color: "the second color being different than the first color". Also image sensor pixels and a pre-emphasis step. | Does not read | Does not read |
| 6 | US9019393B2 | 1, 14, 27 | No camera needed; the claims cover decompressing and demosaicing. Missing: "compressed raw mosaiced motion video image data" (claims 14, 27: "compressed mosaiced motion video image data"). Cahun opens one still photo. | Does not read | Does not read |
| 7, 8 | US9230299B2, US9245314B2 | 7: 1, 15. 8: 1, 16 | A camera, "at a frame rate of at least about 23 frames per second". Row 8 also "a mathematically lossy compression technique". | Does not read (both) | Does not read (both) |
| 9 | US9436976B2 | 1, 21 | As row 5 ("the second color being different than the first color"), and "a motion video frame rate of at least 23 frames per second". | Does not read | Does not read |
| 10 | US9596385B2 | 1, 7, 14 | "mathematically lossy wavelet compression", and a video frame rate. Claims 7 and 14 need no sensor of their own. | Does not read | Does not read |
| 11, 12 | US9787878B2, US9792672B2 | 11: 1, 17. 12: 1, 14, 19 | An image sensor in a housing (row 11: two), "mathematically lossy compression", and a video frame rate. | Does not read (both) | Does not read (both) |
| 25 | US8065354B1 | 1, 10, 18 | "quantizing the four predictor values" and the error values, and exactly "four predictor values". The design has no quantizing. | Does not read | Does not read |
| 26 | US8023752B1 | 1, 10, 19 | Claims 1 and 10: "unquantizing the quantized predictor values" (claim 10: "an unquantization unit"). Claim 19: a format with four predictor fields and "a mean of sixteen 16 bit values". | Does not read | Does not read |
| 27 | US7599975B1 | 1, 7 | A first and second value from the file that go through "a sign extension unit", with "indices" that select each output. | Does not read | Does not read |
| 36 | US9264728B2 | 1, 15, 19 | "performing inter-plane prediction, in which prediction of a given color is based on neighboring pixels of different colors". Also quantizing (claims 1, 15) or "inverse quantization" (19). | Does not read | Does not read |
| 34 | EP3624456B1 | 1 (10, 12, 14 refer back) | Each difference is "completely encoded by a single second binary word (14) when the first length (L1) is smaller", and otherwise by several. The design always writes two bytes. | Does not read | Does not read |
| 63 | US10785493B2 | 1, 23 | Claim 1 as row 34 ("being completely encoded by a single second binary word (14)"). Claim 23: words "having at least one encoding information bit (18)". | Does not read | Does not read |
| 62 | US9113846B2 | 1 | "A method for transmitting in-vivo data", and "compressing each alternate plane of the image data". | Does not read | Does not read |
| 38 | US8428120B2 | 1, 9 | "applying a predetermined video compression algorithm to compress the Y, U and V components" (claim 1); an image sensor and "a video compression device" (claim 9). | Does not read | Does not read |
| 41 | US12087019B2 | 1, 12, 18 | "a saturation flag indicating a position of the saturated pixel". | Does not read | Does not read |
| 42 | CN110996105B | 1, 16, 17, 18 | Blocks per color channel, with run mode flags and run lengths inside the residuals (paraphrase of the Chinese text). | Does not read | Does not read |
| 43 | CN108200429B | 1, 6 | Rate control per macroblock that sets a quantization level for the residual (paraphrase of an English translation). | Does not read | Does not read |
| 44 | CN110049337B | 1, 4 | The missing colors are filled in to make an RGB image before compression (paraphrase of an English translation). | Does not read | Does not read |
| 46 | US8275207B2 | 1, 13, 24, 25 | "a quantization unit that quantizes the first value to be quantized and the second value to be quantized", or the inverse. | Does not read | Does not read |
| 47 | US9106250B2 | 1, 27, 33, 34 | A quantizing step, or its inverse: claim 27 decodes "a quantization value to pixel data" (others paraphrased). | Does not read | Does not read |
| 51 | US10212352B2 | 1, 8, 15 | "a preview image at a second resolution that is lower than the first resolution", and an edit made to it. | Does not read | Does not read |
| 52 | US11297337B2 | 1, 11, 22 | The Bayer image is split into a reduced-size plane per color ("the first fractional-resolution image data portion"). | Does not read | Does not read |
| 53 | US10848730B2 | 1, 11 | "processing image data in a camera" (claim 1) or "A camera including an image sensor" (claim 11). | Does not read | Does not read |
| 20 | CN101689357B | 1, 10 | Camera and video frame rate; red and blue changed by the average of a third color (paraphrase of a translation). | Does not read | Does not read |
| 21 | JP5231529B2 | 1 and a second one | A camera housing, lens and sensor with a video frame rate (paraphrase of the Japanese). The claims were cut off after the second independent claim. | Does not read | Does not read |
| 64 | US11212539B2 | 1, 9, 18 | "a pseudo color space expression compatible with a compression format of a second color space" (claim 9: a YUV format). P1 does split the value: "at least a least significant bit" goes to its own part. | Does not read | Does not read |
| 65 | US11871011B2 | 1, 9, 16 | Layers per color, arranged "into a pseudo color space expression". | Does not read | Does not read |
| 54 | US10819369B2 | 1, 8, 15 | A predictor of data types for a block and a choice by "a dominating data type among the predicted data types" (claims 1, 8); claim 15 counts "occurrences of the predicted data types of all segments". | Does not read | Does not read |
| 55 | US10062143B2 | 1, 11 | "a color space conversion that decorrelates each of the plurality of the color channels", and a block size set by similarity. | Does not read | Does not read |
| 56 | US8243086B1 | 1, 12, 17 | Claims 1, 12: input "stored in a frame buffer in a graphics memory". Claim 17: "a memory access aperture". | Does not read | Does not read |
| 57, 58 | US8254701B1, US8295621B1 | 57: 1, 11, 19, 21, 22, 24. 58: 1, 4, 11, 14 | A graphics chip's "geometry shader unit" does the work. | Does not read (both) | Does not read (both) |
| 59 | US9298730B2 | 1, 3, 6, 7 | "16-bit images within DICOM files", viewed in a browser. | Does not read | Does not read |
| 60 | US10602174B2 | 1, 12, 21 | "random access into the plurality of compressed cachelines is enabled by specifying at least one midpoint". | Does not read | Does not read |
| 61 | US12776071B2 | 1, 7, 9 | "a remote sensing image" with "images in a plurality of bands", and model parameters fitted by "a linear regression operation" and stored in the file. | Does not read | Does not read |
| 67 | US12373989B2 | 1, 11, 20 | "computing a median based prediction for the sample", and "encoding the computed error by using the selected model". P2 uses a mean and selects no model. | Does not read | Does not read |
| 68 | US10721470B2 | 1, 3, 6 to 9 | "map each pixel cell block of the Bayer pattern raw image" to color and brightness parts, or the reverse. | Does not read | Does not read |
| 69 | US12333673B2 | 1, 14 | A part of one color computed from other colors: "neighboring pixels of the second and third color (R, B) have an overall positive weighting factor". | Does not read | Does not read |
| 71 | US10497093B2 | 1, 7, 11 | A tone conversion: "a level of pixels in a dark portion in the second RAW image has been more raised". | Does not read | Does not read |
| 72 | US8031937B2 | 1, 15 | A choice between "a lossy compression operation or a lossless compression operation". | Does not read | Does not read |

## Search log

All on 2026-12-31. "GP" is the Google Patents query address
(`patents.google.com/xhr/query?url=`); "web" is a general web search, US only.

| Database | Query (shortened) | Date | Hits | Result |
|---|---|---|---|---|
| web | lossless Bayer CFA prediction same color, Zhang Wu 2006 | 12-31 | some | rows 28; papers |
| web | patent: average of same-color neighbors, byte split, deflate | 12-31 | some | US7656561, WO2016064583 |
| web | byte shuffle filter patent, split high and low bytes of 16-bit | 12-31 | some | SIMD instruction patents only |
| web | RED video camera continuation, mosaic compression (twice) | 12-31 | some | RED family |
| web | Fujifilm X-Trans raw compression patent (three, one in Japanese); the same with gradient, Golomb (two, one Japanese) | 12-31 | some | row 62; no Fujifilm raw compression patent |
| web | Apple raw Bayer prediction patent (twice) | 12-31 | some | row 40 |
| web | Sony, Nikon, Canon raw DPCM patent (three); Samsung, Panasonic, Olympus raw compression (twice) | 12-31 | some | rows 36, 38, 39, 46, 47 |
| web | Blackmagic, GoPro, Adobe raw compression; GoPro CineForm family 8538143, 8718390, 11297337 | 12-31 | some | rows 49 to 52 |
| web | Kodak color filter array lossless predictor; Hong Kong PolyU Bayer patent | 12-31 | some | older Kodak patents, visually lossless; no PolyU patent |
| web | upper and lower bytes, then Zstandard or deflate | 12-31 | some | row 61; US8065354 |
| web | byte plane transpose floating point, IBM SAP NVIDIA; column store; ISOBAR preconditioner | 12-31 | some | no byte-split claim seen |
| web | high/low byte plane of 16-bit image, deflate claim; Intel, NVIDIA, AMD byte shuffle before LZ | 12-31 | some | rows 26, 27, 59, 60 |
| web | ARRI compression of image data patent | 12-31 | some | rows 32, 33 |
| web | HP JPEG-LS patents 5680129, 5764374 | 12-31 | none | numbers not confirmed |
| web | Chinese patent: Bayer same-color mean, high/low bytes, zstd | 12-31 | some | row 29 only |
| web | prior art: HDF5, OpenEXR, TIFF, DNG, LOCO-I, CALIC, papers (about 15) | 12-31 | some | see Prior art |
| GP | X-Trans, compression, assignee Fujifilm; X-Trans, lossless | 12-31 | 90 (26 read); 19 | no raw compression title from a camera maker |
| GP | Fujifilm: color filter, lossless, same color, raw data; RAW, compression, same color, predicted value | 12-31 | 2; 0 | neither on compression by title |
| GP | mosaic or Bayer, lossless, mean of same color, prediction; granted | 12-31 | 6 | rows 31, 35, and ARRI |
| GP | mosaic, lossless, same color; claims same color, compress; granted | 12-31 | 25 | rows 3, 29, 32 to 34, 41, 43, 44, 48 |
| GP | claims: color filter, compression, difference, same color, average | 12-31 | 15 | row 53; rest off topic by title |
| GP | claims: raw image compression, same color, predicted, lossless | 12-31 | 2 | row 42; a 2025 VeriSilicon CN application |
| GP | byte shuffle, compression; shuffle filter, byte shuffling or transposition, compression | 12-31 | 23; 51 (33 read) | processor instructions; nothing kept |
| GP | byte plane(s), compression, deflate; upper bytes, lower bytes, lossless compression, image; the same in claims | 12-31 | 1; 5; 4 | CN122660641A, pending; rows 55 to 58 |
| GP | claims: most and least significant bytes, lossless compression | 12-31 | 2 | row 54 |
| web | "7,414,104" averaging prediction | 12-31 | none | see Open uncertainties |

Status fetches (`patents.google.com/patent/<number>/en`, 2026-12-31):

- Stage 1 loaded rows 1 to 17, 20 to 25, 28, 29, 48 and 53, then got HTTP 503. It also loaded US10531098B2 (in force;
  DCT video with rate control, so no row) and US11019347B2 (light field, unrelated).
- Stage 2 loaded all other rows, and the claims of every in-force row except 70 (JP6986868B2 showed none in two tries),
  from Google Patents. No 503 came back. A web search for the title of row 45 found rows 64 and 65.
- Failed in stage 1: two GP queries on Fujifilm (503); Justia and FreePatentsOnline (403); full text of Chung and Chan
  (403, 404); data.epo.org EP3624455A1 (404); USPTO PDF of 11146787 and a EUSIPCO 2007 paper (not readable).

## Open uncertainties

For a person to decide:

- **Row 32 (ARRI):** check claim 1 in full, and whether earlier work already chose neighbors by a pixel's position.
- **Row 13 (RED/Nikon):** can X-Trans green be "a first green color channel, a second green color channel"? Is a still
  camera that records video "a video camera"?
- **Row 66 (Samsung):** does reordering bytes change "an array of at least one sub image data"?
- **Row 33 (ARRI Europe):** what does "defined alternatingly pairwise" need? The page's claims are a translation.
- **All rows:** the claims were seen only as short quotations and paraphrase. Read the deciding ones in full.
- **Row 70:** no claims were found. **Rows 22 and 23:** the status is ambiguous, so their claims were not read.
  **Row 21:** the claims were cut off, and a report says key claims were held invalid.

Not searched or not read:

- **Citation lists were not walked,** so the list of candidates is a floor for both P1 and P2.
- **Holders were not searched by assignee,** except Fujifilm, where no patent on compressed RAF was found. Espacenet,
  USPTO full text, J-PlatPat and CNIPA were not searched. Foreign members of most rows were not listed, such as
  CN110896483B (row 34) and CN101233765B (row 46). The RED family may have more members, including pending ones.
- **The averaging patent cited by Pixspan** is most likely US7412104B2, Pixspan's own and past its term. Not opened:
  7,414,104 (the other number seen) and US5790705 (Apple, 1996, past 20 years by its date).
- **P2b with P2c exactly** (a plain mean of four earlier same-color X-Trans pixels) was not found in earlier work.
- **Prior art gaps:** zigzag mapping was not searched, and byte splitting before 2002 only briefly. The 2003 OpenEXR
  source, T.81 predictor table, TIFF 6.0 and DNG texts were not read.
