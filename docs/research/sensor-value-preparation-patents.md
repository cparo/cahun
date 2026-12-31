# Patent status of sensor value preparation before compression

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion.

This note is for GitHub issue #45. **The candidate search is unfinished.** Google Patents began
refusing fetches (HTTP 503) part way through. See "Open uncertainties".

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

Stage 1 gathers evidence only. No claim was compared with the design.

| Technique | Verdict | Confidence |
|---|---|---|
| P1, byte splitting alone | Not assessed | Search unfinished |
| P2, same-color mean prediction, then P1 | Not assessed | Search unfinished |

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
  It is adaptive, unlike P2c.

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

No publication of exactly P2b with P2c (a plain mean of four causal same-color pixels in X-Trans) was
found in the searches logged below.

## Candidates

Patents that might cover an element of the design and might still be in force. Status is read
from Google Patents by the agent; a human fills in any row where that lookup failed.

"Elements" says what the title, abstract or claims appear to touch, from what was read. Claims were
mostly past the part of each page that could be read. Term end is Google's "anticipated
expiration"; "not read" means the page was not loaded. "OK" in Checked means
"agent (Google Patents), 2026-12-31". "503" means the fetch was refused with HTTP 503, and
"not fetched" means no status lookup was tried after the refusals began, or before the note closed.
Both need a human. Links are `https://patents.google.com/patent/<number>/en`.

### RED family ("Video camera" and green-data processing; now listed as Nikon)

These are camera or video claims on compressing mosaic data, some with prediction from green
neighbors. Important to status-check, as the brief asks.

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
| 13 | US9521384B2 | Nikon | 2013-02-14 / 2014-02-13 | 2034-02-13 | P2b, P2c, P2d, P2f (mean of green neighbors subtracted; page summary suggests method and decoding claims) | [link](https://patents.google.com/patent/US9521384B2/en) | In force | OK |
| 14 | US9716866B2 | Nikon | 2013-02-14 / 2016-06-03 | 2034-02-13 | P2b, P2c, P2d (green average subtraction) | [link](https://patents.google.com/patent/US9716866B2/en) | In force | OK |
| 15 | US11503294B2 | Nikon | 2017-07-05 / 2021-02-03 | 2038-07-03 | P2 (mosaic compression in electronic devices) | [link](https://patents.google.com/patent/US11503294B2/en) | In force | OK |
| 16 | US11818351B2 | Nikon | 2017-07-05 / 2022-10-21 | 2038-07-03 | P2 (same family as 15) | [link](https://patents.google.com/patent/US11818351B2/en) | In force | OK |
| 17 | US12301806B2 | Nikon | 2017-07-05 / 2023-10-09 | 2038-08-10 | P2 (same family as 15) | [link](https://patents.google.com/patent/US12301806B2/en) | In force | OK |
| 18 | US10582168B2 | not read | not read | not read | P2 (green image data processing) | [link](https://patents.google.com/patent/US10582168B2/en) | | 503 |
| 19 | US8872933B2 | not read | not read | not read | P2 (video camera) | [link](https://patents.google.com/patent/US8872933B2/en) | | not fetched |
| 20 | CN101689357B | Nikon | 2007-04-11 / 2008-04-11 | not read | P2 (camera) | [link](https://patents.google.com/patent/CN101689357B/en) | In force | OK |
| 21 | JP5231529B2 | RED | 2007-04-11 / 2008-04-11 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/JP5231529B2/en) | In force | OK; but see note below |
| 22 | EP2145330B1 | RED | 2007-04 / 2008-04 | 2028-04-11 | P2 (camera) | [link](https://patents.google.com/patent/EP2145330B1/en) | | status ambiguous: page shows "Revoked" |
| 23 | EP2419879B1 | RED | 2009-04-13 / 2010-03-26 | 2030-03-26 | P2 (camera) | [link](https://patents.google.com/patent/EP2419879B1/en) | | status ambiguous: page shows "Not in force" |
| 24 | JP5773984B2 | RED | 2009-04-13 / 2010-03-26 | not read | P2 (camera) | [link](https://patents.google.com/patent/JP5773984B2/en) | Lapsed (fees) | OK |

Note on row 21: a trade article says Japan's Intellectual Property High Court upheld invalidation of
key claims on 30 June 2026
([Y.M.Cinema](https://ymcinema.com/2026/08/08/what-killed-red-compressed-raw-patent-japan/), search
extract). Google's status and this report disagree. A human should check J-PlatPat.

Also in this family: application US20200005434A1 shows
[Abandoned](https://patents.google.com/patent/US20200005434A1/en) (checked 2026-12-31).

### Raw, mosaic and 16-bit prediction, other holders

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 25 | US8065354B1 | NVIDIA | 2005-03-04 / 2005-04-27 | 2030-09-22 | P2c, P2d, zigzag (16-bit values to predictors and errors, made nonnegative; claims also quantize) | [link](https://patents.google.com/patent/US8065354B1/en) | In force | OK |
| 26 | US8023752B1 | NVIDIA (per search) | not read | not read | P2f (decompression side of 25) | [link](https://patents.google.com/patent/US8023752B1/en) | | not fetched |
| 27 | US7599975 | NVIDIA (per search) | not read | not read | P2f (decompression of 16-bit data) | [link](https://patents.google.com/patent/US7599975/en) | | not fetched |
| 28 | US9516197B2 (WO2016064583A1) | Pixspan | 2014-10-21 / 2014-10-21 | 2034-10-21 | P2 (lossless mosaic compression; claims also cluster blocks) | [link](https://patents.google.com/patent/US9516197B2/en) | Lapsed (fees) | OK |
| 29 | CN101902650B | IME, Chinese Academy of Sciences | 2009-05-27 / 2009-05-27 | 2029-05-27 | P2b (lossless Bayer; same-color neighbors) | [link](https://patents.google.com/patent/CN101902650B/en) | Lapsed (fees) | OK |
| 30 | US7480417B2 | Microsoft (per JP member) | 2004-10-19 (JP member) | not read | P2 (lossless mosaic; uses a color transform) | [link](https://patents.google.com/patent/US7480417B2/en) | | 503 |
| 31 | JP4884734B2 | Microsoft | 2004-10-19 | not read | P2 (same family as 30) | [link](https://patents.google.com/patent/JP4884734B2/en) | | not fetched |
| 32 | US11146787B2 | ARRI | 2018-09-12 | not read | P2 (compressing image data: prediction and entropy coding) | [link](https://patents.google.com/patent/US11146787B2/en) | | 503 |
| 33 | EP3624455B1 | ARRI | 2018-09-12 | not read | P2 (same group as 32) | [link](https://patents.google.com/patent/EP3624455B1/en) | | 503 |
| 34 | EP3624456B1 | ARRI | 2018-09-12 | not read | P2 (same group as 32) | [link](https://patents.google.com/patent/EP3624456B1/en) | | 503 |
| 35 | JP4892869B2 | Nikon | 2005-05-25 | not read | P2 (mosaic image compression) | [link](https://patents.google.com/patent/JP4892869B2/en) | | 503 |
| 36 | US20150201200A1 | not read | not read | not read | P2b, P2c (difference from mean of same-color neighbors) | [link](https://patents.google.com/patent/US20150201200A1/en) | | 503 |
| 37 | US9716889B2 | not read | not read | not read | P2b (intra and inter-color prediction for Bayer) | [link](https://patents.google.com/patent/US9716889B2/en) | | not fetched |
| 38 | US8428120B2 | not read | not read | not read | P2 (direct Bayer video compression) | [link](https://patents.google.com/patent/US8428120B2/en) | | 503 |
| 39 | US8406314B2 | not read | not read | not read | P2 (two-dimensional DPCM with PCM escape) | [link](https://patents.google.com/patent/US8406314B2/en) | | 503 |
| 40 | US10798420B2 | Apple | filed 2017-08-22 (per search) | not read | P2c, P2d, P2e (predict single-channel image, then general compressor) | [link](https://patents.google.com/patent/US10798420B2/en) | | 503 |
| 41 | US12087019B2 | Samsung | 2020-07-16 | not read | P2 (compression using saturated pixel) | [link](https://patents.google.com/patent/US12087019B2/en) | | not fetched |
| 42 | CN110996105A | Samsung | 2018-10-02 | not read | P2 (variable-rate raw compression) | [link](https://patents.google.com/patent/CN110996105A/en) | | not fetched |
| 43 | CN108200429B | Shanghai Tongtu Semiconductor | 2017-12-28 | not read | P2 (Bayer compression) | [link](https://patents.google.com/patent/CN108200429B/en) | | 503 |
| 44 | CN110049337B | Ankon (capsule endoscope) | 2019-05-24 | not read | P2 (Bayer compression) | [link](https://patents.google.com/patent/CN110049337B/en) | | not fetched |
| 45 | WO2019023709A1 | not read | not read | not read | P2 (lossless compression of captured raw) | [link](https://patents.google.com/patent/WO2019023709A1/en) | | not fetched |
| 46 | WO2007013335A1 | not read | not read | not read | P2b (predicts from same-color neighbors; quantizes) | [link](https://patents.google.com/patent/WO2007013335A1/en) | | not fetched |
| 47 | WO2011061885A1 | not read | not read | not read | P2b (left same-color neighbor; quantizes) | [link](https://patents.google.com/patent/WO2011061885A1/en) | | not fetched |
| 62 | US9113846B2 | not read (in-vivo imaging) | not read | not read | P2b (compresses mosaic data using nearest same-color neighbors) | [link](https://patents.google.com/patent/US9113846B2/en) | | 503 |

### Broad mosaic compression that changes color planes (outside the design, listed to be safe)

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 48 | US8345969B2 | GoPro | 2006-03-22 / 2011-08-02 | 2027-03-22 | Mosaic compression with plane differences | [link](https://patents.google.com/patent/US8345969B2/en) | Lapsed (fees) | OK |
| 49 | US8538143B2 | GoPro family | not read | not read | Same family as 48 | [link](https://patents.google.com/patent/US8538143B2/en) | | not fetched |
| 50 | US9736384B2 | GoPro family | not read | not read | Same family as 48 | [link](https://patents.google.com/patent/US9736384B2/en) | | not fetched |
| 51 | US10212352B2 | GoPro family | not read | not read | Same family as 48 | [link](https://patents.google.com/patent/US10212352B2/en) | | not fetched |
| 52 | US11297337B2 | GoPro family | not read | not read | Same family as 48 | [link](https://patents.google.com/patent/US11297337B2/en) | | not fetched |
| 53 | US10848730B2 | Blackmagic | 2017-06-15 / 2018-06-13 | 2038-06-13 | Raw mosaic turned into luma and chroma, then compressed | [link](https://patents.google.com/patent/US10848730B2/en) | In force | OK |

### P1, byte splitting

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 54 | US10819369B2 | ZeroPoint Technologies | 2015-05-21 | not read | P1 (claims mention most and least significant bytes) | [link](https://patents.google.com/patent/US10819369B2/en) | | not fetched |
| 55 | US10062143B2 | AMD | 2016-09-12 | not read | P1 (upper and lower bytes; random-access data) | [link](https://patents.google.com/patent/US10062143B2/en) | | not fetched |
| 56 | US8243086B1 | NVIDIA | 2007-12-13 | not read | P1 (GPU variable-length compression; upper/lower bytes hit) | [link](https://patents.google.com/patent/US8243086B1/en) | | not fetched |
| 57 | US8254701B1 | NVIDIA | 2007-12-13 | not read | P1 (same group as 56) | [link](https://patents.google.com/patent/US8254701B1/en) | | not fetched |
| 58 | US8295621B1 | NVIDIA | 2007-12-13 | not read | P1 (decompression side of 56) | [link](https://patents.google.com/patent/US8295621B1/en) | | not fetched |
| 59 | US9298730B2 (WO2014006465A1) | not read | not read | not read | P1 (16-bit image split into two 8-bit channels, then PNG) | [link](https://patents.google.com/patent/US9298730B2/en) | | not fetched |
| 60 | US20180041766A1 | not read | not read | not read | P1 (16-bit value in upper and lower halves, predicted) | [link](https://patents.google.com/patent/US20180041766A1/en) | | not fetched |
| 61 | US20250014227A1 (US12776071B2) | Huawei | 2022-03-23 | not read | P1, P2 (residuals split into high and low bytes; learned regression, entropy code) | [link](https://patents.google.com/patent/US20250014227A1/en) | | status not clear: application page says active, grant page not fetched |

Expired by term (filing date + 20 years, plus any printed term adjustment, is in the past), listed
for completeness and needing no check:

- US7656561B2, Phase One, filed 2004-06-14, adjusted expiration 2026-04-30, Google shows "Expired -
  Lifetime" ([link](https://patents.google.com/patent/US7656561B2/en)). Same-color raw prediction.
- US6744929B1, Nikon, filed 1999-12-20, expiration 2019-12-20, "Expired - Lifetime"
  ([link](https://patents.google.com/patent/US6744929B1/en)). Raw image data compression.

## Claim analysis

Not done. This is stage 1. Rows marked **In force** and the rows with a blank Status go to stage 2
after the blanks are filled.

## Search log

All on 2026-12-31. "GP" is the Google Patents query address
(`patents.google.com/xhr/query?url=`); "web" is a general web search, US only.

| Database | Query (shortened) | Date | Hits | Result |
|---|---|---|---|---|
| web | lossless Bayer CFA prediction same color, Zhang Wu 2006 | 12-31 | some | rows 28; papers |
| web | patent: average of same-color neighbors, byte split, deflate | 12-31 | some | US7656561, WO2016064583 |
| web | byte shuffle filter patent, split high and low bytes of 16-bit | 12-31 | some | SIMD instruction patents only |
| web | RED video camera continuation, mosaic compression (twice) | 12-31 | some | RED family |
| web | Fujifilm X-Trans raw compression patent (three, one in Japanese) | 12-31 | some | no Fujifilm raw compression patent |
| web | Apple raw Bayer prediction patent (twice) | 12-31 | some | row 40 |
| web | Sony, Nikon, Canon raw DPCM patent (three) | 12-31 | some | rows 39, 46, 47 |
| web | Samsung, Panasonic, Olympus raw compression (twice) | 12-31 | some | rows 36, 38 |
| web | Blackmagic, GoPro, Adobe raw compression | 12-31 | some | no patent numbers |
| web | Kodak color filter array lossless predictor | 12-31 | some | older Kodak CFA patents, visually lossless |
| web | upper and lower bytes, then Zstandard or deflate | 12-31 | some | row 61; US8065354 |
| web | byte plane transpose floating point, IBM SAP NVIDIA; column store | 12-31 | some | no byte-split claim seen |
| web | high/low byte plane of 16-bit image, deflate claim | 12-31 | some | row 59 |
| web | Intel, NVIDIA, AMD byte shuffle before LZ | 12-31 | some | rows 26, 27, 60 |
| web | ISOBAR byte-significance preconditioner patent | 12-31 | papers | no patent seen |
| web | ARRI compression of image data patent | 12-31 | some | rows 32, 33 |
| web | GoPro CineForm family 8538143, 8718390, 11297337 | 12-31 | some | rows 49 to 52 |
| web | Hong Kong PolyU Bayer patent | 12-31 | papers | no PolyU patent seen |
| web | HP JPEG-LS patents 5680129, 5764374 | 12-31 | none | numbers not confirmed |
| web | Chinese patent: Bayer same-color mean, high/low bytes, zstd | 12-31 | some | row 29 only |
| web | prior art: HDF5, OpenEXR, TIFF, DNG, LOCO-I, CALIC, papers (about 15) | 12-31 | some | see Prior art |
| GP | X-Trans, compression, assignee Fujifilm | 12-31 | 90 (26 read) | titles read are cameras and displays |
| GP | color filter, lossless, same color, raw data; Fujifilm | 12-31 | 2 | neither on compression by title |
| GP | RAW, compression, same color, predicted value; Fujifilm | 12-31 | 0 | none |
| GP | X-Trans, lossless | 12-31 | 19 | no raw compression title from a camera maker |
| GP | mosaic or Bayer, lossless, mean of same color, prediction; granted | 12-31 | 6 | rows 31, 35, and ARRI |
| GP | mosaic, lossless, same color; claims same color, compress; granted | 12-31 | 25 | rows 3, 29, 32 to 34, 41, 43, 44, 48 |
| GP | claims: color filter, compression, difference, same color, average | 12-31 | 15 | row 53; rest off topic by title |
| GP | claims: raw image compression, same color, predicted, lossless | 12-31 | 2 | row 42; a 2025 VeriSilicon CN application |
| GP | byte shuffle, compression | 12-31 | 23 | processor instructions; nothing kept |
| GP | shuffle filter, byte shuffling or transposition, compression | 12-31 | 51 (33 read) | nothing kept by title |
| GP | byte plane(s), compression, deflate | 12-31 | 1 | CN122660641A, filed 2026, not triaged |
| GP | upper bytes, lower bytes, lossless compression, image | 12-31 | 5 | rows 55 to 58 |
| GP | claims: upper byte, lower byte, compression, image | 12-31 | 4 | nothing kept |
| GP | claims: most and least significant bytes, lossless compression | 12-31 | 2 | row 54 |
| web | "7,414,104" averaging prediction | 12-31 | none | see Open uncertainties |
| web | Fujifilm raw compression, gradient, Golomb (two more, one Japanese) | 12-31 | some | row 62; no Fujifilm patent |

Status fetches (`patents.google.com/patent/<number>/en`, 2026-12-31):

- Loaded: rows 1 to 17, 20 to 25, 28, 29, 48, 53, US7656561, US6744929, US20200005434A1.
  US10531098B2 also loaded (In force; DCT video with rate control, which the design excludes, so no
  row). US11019347B2 loaded (light field, unrelated). US20250014227A1 loaded.
- Refused with 503: US11146787 (three tries over the session), EP3624455B1 (twice), EP3624456B1,
  US7480417 (twice), US10798420 (once), CN108200429B, US20150201200A1, US8428120, US8406314,
  JP4892869B2, US9113846B2, WO2016064583A1, US10582168B2.
- Refused or failed: GP queries "Fujifilm claims gradient quantization same color" and "Fujifilm
  RAW lossless Golomb" (503); Justia and FreePatentsOnline pages for 7414104 and 8065354 (403);
  core.ac.uk and PolyU full text of Chung and Chan (403, 404); data.epo.org EP3624455A1 (404).
- USPTO PDF of 11146787 and the EUSIPCO 2007 paper loaded as data that could not be read here.

## Open uncertainties

- **Citation lists were not walked.** Few could be read, then Google refused pages. Neither P1 nor
  P2 is covered: new queries and citations may still find candidates. Rows 1 to 62 are a floor.
- **Claims were not read** for most rows. Element matches come from titles, abstracts, summaries or
  search extracts, some produced by a summarizing model. Stage 2 must read the claims.
- **Fujifilm:** no patent on compressed RAF was identified. LibRaw shows the format exists; its
  patents, if any, are unfound. Searches in Japanese on J-PlatPat were not run.
- **Holders not searched by assignee:** Sony, Canon, Panasonic, Olympus, Kodak, Samsung, Adobe,
  Apple, Microsoft, HP, IBM, Intel, SAP, Oracle, NetApp (only general queries named them).
- **Espacenet, USPTO full-text search, J-PlatPat and CNIPA** were not searched directly. EP, JP and
  CN members of rows 1 to 19 and 25 to 62 were not all listed.
- **RED family** may have more members, including pending continuations of US12301806B2 and US
  members not in rows 1 to 19. Check USPTO Patent Center continuity data.
- **Averaging-predictor patent cited by Pixspan:** search extracts of US9516197B2 give the number
  once as US 7,414,104 and once as US 7,412,104. The text could not be read to settle it. Holder, date
  and claims are unknown. Check it.
- **Also seen in search results and not triaged:** JP6986868B2, US 10,721,470, US 10,304,420,
  US 7,593,148, US 8,311,107, US 10,497,093.
- **Seen and not triaged:** US12333673B2 (intoPIX, "Image processor"), US11323654B2 (Samsung,
  compressing image data), US20210337218A1 and US12373989B2 (Apple, lossless compression),
  CN120547343A (VeriSilicon, RAW compression), CN122660641A (block compression), US5790705 (Apple,
  1996, past 20 years by its date), US7184603B2 and US8031937B2 (neighbor prediction).
- **P2b with P2c exactly** (four causal same-color pixels of X-Trans, plain mean): no earlier
  publication found. Prior art above covers the parts separately.
- **Zigzag mapping** prior art was not searched.
- **Byte splitting before 2002** was searched only briefly. No earlier source was confirmed.
- **Earliest 2003 OpenEXR source, T.81 predictor table, TIFF 6.0 and DNG texts** were not read.
