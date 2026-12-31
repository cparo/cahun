# Patent status of the chosen sharpening design

Research note, 2026-12-31, for [issue 48](https://github.com/cparo/cahun/issues/48). This is not legal
advice and does not replace the judgment of legal counsel. It was made by a demonstration workflow and
records what public sources show, so a reviewer can check it. Legal statuses come from Google Patents,
whose status is Google's own estimate and not a legal conclusion.

It narrows the [earlier comparison](wavelet-sharpening-patents.md) ("the earlier note"; its rows are
"earlier row S2" and so on) to the one design chosen in ADR-0038 and ADR-0045.

## Planned design

Software on a desktop computer sharpens one still photo, as one edit in a chain the user controls. It runs
on the processor, in 32-bit floating point. Image in, image of the same size out.

- **E1. Input.** The image is already stored as Oklab: lightness L and two color numbers a and b. It was
  converted from linear RGB by the standard Oklab formulas (two fixed matrices around a cube root) before the
  chain began. Only L is analyzed; a and b are never filtered.
- **E2. Split into scales.** c(0) = L. For j = 0 to 4, c(j+1) = c(j) smoothed with the separable kernel
  (1, 4, 6, 4, 1)/16, its taps 2^j pixels apart. Nothing is downsampled. The detail is
  w(j) = c(j) - c(j+1): each smoothed image minus the next, **not** the input minus a blur, except at j = 0.
  Edges of the image are mirrored.
- **E3. Weight of each scale.** g(j) = amount x exp(-(j - size)^2 / (2 x 0.8^2)). "Amount" and "detail size"
  are user settings; size moves the peak of this bell curve over the five scales. One g(j) for the whole photo.
- **E4. Threshold and limit.** T(j) = threshold x f(j) and M(j) = limit x f(j). "Noise threshold" and "detail
  limit" are user settings. f(j) is a fixed table (1, 0.22, 0.10, 0.045, 0.022), the same for every photo: how
  white noise shrinks from scale to scale. **No noise is measured or modeled**, and T and M do not depend on
  brightness, position, camera or ISO.
- **E5. Added detail.** At each pixel, d = max(|w(j)| - T(j), 0) and
  u(j) = g(j) x sign(w(j)) x d / (1 + d / M(j)). So detail up to T(j) adds nothing, and the addition rises
  steadily with |w(j)| but never exceeds g(j) M(j). It is a formula, evaluated at each pixel. The limit does not
  look at neighboring pixels.
- **E6. Add back.** L' = L + u(0) + ... + u(4). The detail itself is never reduced. With amount 0, L' = L.
- **E7. Color.** The output is (L, a, b) x L'/L, which equals scaling linear red, green and blue by
  (L'/L)^3. Where L is close to 0 or below, this changes gradually to replacing L alone.
- **E8. Quick preview.** While a control moves, the same steps run on a reduced copy of the image, leaving out
  scales finer than it can hold. The copy only replaces the full image; the two are never compared or combined.
- **E9. Around it.** Elsewhere in the program, as separate steps: noise reduction of the raw sensor values by a
  same-color weighted average before demosaicing; white balance, exposure and a tone curve; conversion to sRGB
  for the screen, JPEG and TIFF.

Not in the design: noise reduction in this step; a noise estimate or noise model; edge, texture, face or subject
detection; masks; values taken from neighboring scales or channels; an automatic choice of any setting; clamping to
neighboring pixels; edge-avoiding, dyadic or downsampled transforms; several exposures; learned models; camera
hardware.

## Summary

**No patent read here plainly reads on the design. Five are unclear:** three granted in the United States, one
granted in Japan whose claims could not be obtained, and one pending application. The other 58 of the 62 in force do not
read. The candidate search is unfinished, so this clears nothing.

| Unclear patent | Term | What decides it | Leaning |
|---|---|---|---|
| S10, US 9,299,130 (Tufts), claim 1 | 2034-05 | is a detail layer a "grayscale representation", and is adding "fusing" | none; no small change avoids it |
| S2, US 9,031,319 (Apple), claim 1 | 2033-03 | is a formula a "lookup table"; is blur minus blur a difference from "the luma component" | none; the words point away, the description toward |
| S12, US 8,712,151 (Intuitive Surgical), claim 1 | 2032-04 | are the standard Oklab conversion and the later edit one "first transformation" | does not read |
| T5, US 2024/0212148 (Stryker), claims 1 and 12 | pending | is the photo "a medical image"; is "brightness" the lightness sharpened or linear light | does not read |
| T9, JP 5599520 (JST) | 2033-05 | claims not obtained; is a filter with orientations required | does not read |

**Changed since the earlier note:** S13 (Apple) and N7 (Nikon) went from Unclear to Does not read, after their full claims
and descriptions were read. The one claim that read on an option of the earlier design (N1, Nikon) is about noise
reduction by scales, which this design does not have.

| Element | Verdict on the rows read | Confidence |
|---|---|---|
| E1, Oklab lightness only | Does not read by itself; **Unclear** in combination (S12, S2) | medium |
| E2, five à trous scales | Does not read by itself; **Unclear** in combination (S10, S2) | medium |
| E3, bell curve over scales | Does not read. A 2008 GIMP plug-in has nearly the same | medium |
| E4 and E5, threshold and limit | **Unclear:** S2, S10, T5 | medium |
| E6, adding only the change | Does not read by itself; **Unclear** in combination (S10, S2) | medium |
| E7, scaling all three numbers | Does not read by itself; it matters to T5 claim 12 | low: thin search |
| E8, quick preview | Does not read | low: thin search |
| E9, the steps around it | Does not read in combination with sharpening | low: not searched |

**To keep these verdicts, the design must stay as written.** Above all: compute E5 as a formula, never through a stored
table, even for speed (S2); keep the noise threshold a user setting, not one taken from a noise measurement (N8); and
never compare or combine the reduced preview with the full image (S13). The full list ends the claims part of
[Open uncertainties](#open-uncertainties).

## Prior art

Only what the earlier note lacks is here. E1 and E2 are covered by its D1a and D2a entries, and the ratio
in E7 by D1c. "Earliest found" is not "earliest that exists". Unless an entry says otherwise, a source was
read through a tool that summarizes web pages, so check quotes against the source.

**The closest whole design found: GIMP "Wavelet sharpen", M. Rossini, 2008.**
[`wavelet.c`](https://raw.githubusercontent.com/vzzbx/wavelet-sharpen/master/src/wavelet.c), read in full
from a later GitHub copy of the plug-in ("with compile fixes"). The file says "Copyright 2008 by Marco
Rossini", GPL version 2 or later. The plug-in was
[posted 2008-09-29](https://dodoledev.github.io/registry.gimp.org_revived/node/9836); the posted archive
(0.1.2) was not opened or compared with this copy. The file has:

- five levels, without downsampling, taps 2^level apart, mirrored edges (E2, but with the kernel
  (1, 2, 1)/4, not (1, 4, 6, 4, 1)/16), each detail being one smoothed image minus the next;
- gain per level `amount * exp(-(lev - radius) * (lev - radius) / 1.5) + 1`, `radius` set by the user (E3;
  the design's denominator is 2 x 0.8^2 = 1.28);
- the amplified details summed with the last smoothed image, the same arithmetic as E6 with no threshold
  or limit.

A luminance-only option on YCbCr is described on the
[page of a GIMP 3 port](https://sandbranch.github.io/gimp-wavelet-sharpen/), not in the file read. The
plug-in has no threshold (E4), no limit (E5) and no ratio color step (E7).

- **E3. User-set peak of a bell curve over scales.** Earliest found: GIMP Wavelet sharpen, above. Later:
  darktable "diffuse or sharpen",
  [`diffuse.c` at release 3.8.0](https://raw.githubusercontent.com/darktable-org/darktable/release-3.8.0/src/iop/diffuse.c),
  [released 2021-12-24](https://api.github.com/repos/darktable-org/darktable/releases/tags/release-3.8.0):
  each à trous B-spline scale is weighted by `exp(-(real_radius - radius_center)^2 / radius^2)`, with user
  settings "central radius" and
  ["radius span"](https://docs.darktable.org/usermanual/3.8/en/module-reference/processing-modules/diffuse/).
  It weights a diffusion step, not a plain gain.
- **E4 with E5. Threshold and limit together.** Earliest found, on one signal: H. Lewis and A. Acampora, RCA,
  [US 4,422,094](https://patents.google.com/patent/US4422094A/en), filed 1981-11-06, granted 1983-12-20:
  small amplitudes "coring", moderate ones "peaking", large ones "paring" (reduced). Threshold on several
  bands: C. Carlson, E. Adelson, C. Anderson, RCA,
  [US 4,523,230](https://patents.google.com/patent/US4523230A/en), priority 1983-11-01, granted
  1985-06-11: octave bands, each cored, then recombined (no limit seen). Per-level soft threshold then boost
  on an à trous transform: darktable 0.8
  [`atrous.c`](https://raw.githubusercontent.com/darktable-org/darktable/release-0.8/src/iop/atrous.c),
  2011-02-15 (date as in the earlier note): `coarse + boost * sign(d) * max(|d| - threshold, 0)`, no limit.
  Per-band nonlinear cap: US 7,139,036 below, whose scaler was reported as `min(x, C ln x)`. **No source
  was found for the exact formula of E5, or for a per-level threshold and limit that both follow a fixed
  table.**
- **E6. Residual form over several bands.** X. Wang and Y.-T. Kim, Samsung,
  [US 7,139,036](https://patents.google.com/patent/US7139036B2/en), filed 2003-01-31, published
  2003-06-19 (US20030112374A1): detail signals from a bank of high-pass or band-pass filters are scaled,
  nonlinearly, and added back to the input. A filter bank, not a wavelet split.
- **E7. Ratio color step.** Nothing earlier than the earlier note's US 5,038,388 (filed 1989) was found.
  Also: H.-J. Chien, BenQ, [US 7,333,671](https://patents.google.com/patent/US7333671B2/en), filed
  2003-09-30: sharpen Y of CIE XYZ, then scale X and Z to keep X:Y:Z. No source was found for scaling
  Oklab's (L, a, b) by L'/L, or for naming Oklab in sharpening.

## Candidates

New rows only. The earlier note's rows keep their numbers and are compared again under Claim analysis.

**Status** is Google Patents' "Legal status" ("Active" as **In force**, "Expired - Fee Related" as
**Lapsed (fees)**); "agent" in **Checked** means "agent (Google Patents), 2026-12-31". Term ends are those
Google Patents shows, except T5's. The descriptions here come from the search stage; Claim analysis has the claims.

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| T1 | JP5359646B2, edge components from band-limited images of falling resolution, combined, attenuated against a noise width, then enhancement (Japanese counterpart of N7) | Nikon | 2008-08-01 / 2009-07-24 | 2029-07-24 | E2, E5, E6 | [link](https://patents.google.com/patent/JP5359646B2/en) | **In force** | agent |
| T2 | JP5343743B2, residual noise removed from the edge component before enhancement (counterpart of N8) | Nikon | 2008-08-01 / 2009-07-24 | 2029-07-24 | E5, E6 | [link](https://patents.google.com/patent/JP5343743B2/en) | **In force** | agent |
| T3 | JP5482007B2, multiresolution edge components, band weights that change with the user's enhancement rate, added to the original | Nikon | 2008-10-08 / 2009-08-06 | 2029-08-06 | E2, E3, E6 | [link](https://patents.google.com/patent/JP5482007B2/en) | **Lapsed (fees)** | agent |
| T4 | US10572981B2, band-limited signals converted by preset frequency-response tables, rebuilt, scaled and added to the input; a preset uses a feature of the image | Konica Minolta | 2017-03-30 / 2018-03-23 | 2038-05-19 | E2, E3, E6 | [link](https://patents.google.com/patent/US10572981B2/en) | **In force** | agent |
| T5 | US20240212148A1 (application), three sharpening functions for low, middle and high local contrast: suppress, sharpen, attenuate. Also WO2024137395A1 | Stryker | 2022-12-23 / 2023-12-15 | not granted; filing + 20 years is 2043-12-15 | E4, E5 | [link](https://patents.google.com/patent/US20240212148A1/en) | | Google Patents, 2026-12-31: status "Pending" |
| T6 | EP4172929B1, image sharpening (European counterpart of S14) | Samsung | 2020-12-31 / 2021-12-31 | 2041-12-31 | E2, E4 | [link](https://patents.google.com/patent/EP4172929B1/en) | **In force** | agent |
| T7 | US8508667B2, sharpening: DC-free filtered signal, nonlinear processor rising near zero, added to the input | Sharp | 2009-03-31 / 2009-10-14 | 2029-11-04 | E5, E6 | [link](https://patents.google.com/patent/US8508667B2/en) | **Lapsed (fees)** | agent |
| T8 | US8885208B2, low-resolution proxy of an edit shown while a second processor computes the full result | Adobe | 2006-07-21 | 2032-12-04 | E8 | [link](https://patents.google.com/patent/US8885208B2/en) | **Lapsed (fees)** | agent |
| T9 | JP5599520B2, multiresolution split into orientation-selective (pinwheel framelet) subbands, attenuated or amplified, rebuilt (from the description; claims not seen) | Japan Science and Technology Agency | 2012-05-14 / 2013-05-13 | 2033-05-13 | E2 | [link](https://patents.google.com/patent/JP5599520B2/en) | **In force** | agent |

**Expired by term** (needing no check), met in this pass: US4422094 and US4437123 (RCA), US4523230 (RCA),
US5907642 (Fujifilm, filed 1996), US7139036 (Samsung, adjusted end 2024-12-09), US7333671 (BenQ, filed
2003-09-30, also shown lapsed 2020), US7176983 and EP1480449 (STMicroelectronics, video coring), US6647252
(General Instrument), US6847738 (Philips), US7268916 (Nik Software), US7228004 (Kodak), US7248745 (Adobe),
JP4822773 (Canon).

### Screened and left out

Pruned on title, abstract, description or a claim summary; not a statement that no claim could apply.

**The earlier note's "numbers only" list**, all 31 now loaded:

| Numbers | Why left out |
|---|---|
| JP6121013B2 (Canon, lapsed) | radiographs; band gains corrected by edge detection |
| US10292672B2 | radiograph scatter removal |
| EP2740101A1, US9087382B2 | tone mapping; high-pass part added back unchanged, or zone exposures |
| US8982950B1, US8103120B2 | structure tensors; shading against a profile signal (both lapsed) |
| US10210599B2 | claims demosaicing of a sensor mosaic with local contrast |
| CN112365431A | application rejected (Google "Ceased") |
| US20090285480A1, US20140219578A1, US8639027B2, JP4822773B2, JP6525700B2 | color noise or raw noise only |
| US20160253787A1, US20140280417A1, US8165420B2, US10181181B2, US9123103B2, CN110246089A, EP1982305B1 | noise reduction only (patches, filter design, 3D transform, hyperspectral) |
| US6647252B2, US7176983B2, EP1480449B1 | term ended |
| US7333671B2 | term ended; see Prior art |
| US8629913B2 | overflow handling in an image signal processor |
| US8693798B2 (lapsed) | blends two single-scale sharpeners |
| US11587209B2 | sharpens raw data against chromatic aberration |
| US20110090370A1 | publication of earlier row S29 |
| US20110286666A1 | abandoned |
| US20140184916A1 (US9412155) | video; compresses a base layer, then per-channel gain map |
| US20180367775A1 | raw video, lower-resolution chroma |

**Found in this pass** (number, then reason):

- Requires an element the design lacks: US9412152B2 (Huawei; edge-preserving split and edge detection),
  US12541826B2 (Samsung; edge masks and morphology), US12555209B2 (Samsung; histograms and lookup tables
  for contrast), US11010870B2 (Apple; two-stage hardware with downscaling), US7643698B2 (Apple; blur by
  repeated averaging of adjacent neighbors), US9142009B2 (Adobe; patch search), US7724980B1 (Adobe; sharpens
  a ranked part of the pixels), US8582890B2 (FotoNation; classifies surroundings), US9300857B2 (IBM; focus
  points), US8718395B2 (Sharp, lapsed; clips to local extremes; counterparts EP2541895B1, CN102771112B),
  US8064718B2 (B&O; video stream), US11816811B2 (Intuitive; demosaicing), US8873883B2 and
  US8411938B2 (SRI; several cameras), US8989516B2 (two exposures), US9092240B2 (Apple; zoom preview without
  sharpening), US8285076B2 (Tufts; split by visual-threshold intensities), US8111943B2 (haze classification).
- Other subject, or lapsed and single-scale: US8165415B2, US8855416B2, US8331711B2, US8379975B2,
  US9842410B2, US8477247B2, US8238687B1, US8620073B2, US8064676B2, US8300936B2, US8472712B2, US7620263B2,
  US7454081B2, US8687912B2, WO2011105365A1 (family of US8718395B2), WO2007116543A1 (family of N1),
  WO2007036853A2 (family of S17), EP2622867A1 (Google "Ceased"), US7248745B1.

## Claim analysis

All 57 in-force rows of the earlier note, judged against E1 to E9: **0 Reads, 3 Unclear (S2, S10, S12), 54 Do not
read**. Row numbers are the earlier note's. A verdict compares text; it is not a legal opinion on infringement or
validity, and an equivalent step could be argued to meet words the design does not literally meet.

New rows, from Candidates above: **T1, T2, T4 and T6 Do not read; T5 (pending) Unclear as
published; T9 Unclear for lack of text.**

How each quote was obtained:

- **Grant**: read on 2026-12-31 from page images of the granted patent (S2, S10, S12, S13, N7, T4) or published
  application (T5), so transcribed by an agent. Treat as OCR and check it against the patent before relying on it.
- **Earlier note**: copied from `docs/research/wavelet-sharpening-patents.md`, whose agent read the patents on
  2026-12-28 (mostly page images or OCR). Not fetched again.
- **Page tool**: seen only through a tool that summarizes web pages. The weakest kind.

### S2. US 9,031,319 (Apple), to 2033-03: Unclear, no clear lean

Source: grant, read on 2026-12-31 by text recognition on the full PDF (claims: columns 249 to 252; description:
PDF pages 277 to 279). Treat quotes as OCR. Independent claims: 1, 14, 20.

| Element (claim 1) | Design |
|---|---|
| "a YCC processing pipeline ... a luma component and two chroma components" in "an image signal processing system" | E1, if Oklab counts as YCC and desktop software as such a system |
| "a multi-scale unsharp mask filter configured to obtain a plurality of unsharp signals by filtering the luma component" | E2: c(1) to c(5) |
| "a plurality of sharp signals representing differences between the one or more unsharp signals and the luma component" | **First question.** Only w(0) is luma minus a blur; w(1) to w(4) are one blur minus the next |
| "a plurality of sharp lookup tables configured to vary the sharp signals so as to suppress the sharp signals when the sharp signals are beneath a coring threshold to reduce sharpening of noise" | **Deciding.** E5 suppresses detail up to T(j), but by a formula at each pixel. f(j) is a table of five constants, not one that varies the signal |
| "output logic ... combining one or more of the sharp signals with the luma component or one of the unsharp signals" | E6 |

- Claim 14 needs "an imaging device configured to obtain image data": missing. Claim 20 needs "an image signal
  processor" and a coring threshold "determined using a lookup table indexed to the luma component or one of the
  unsharp signals": missing, as T(j) does not depend on brightness (E4).
- **Toward, on the first question.** The description calls a difference of two blurs a sharp signal too: subtracting the
  5x5 blur (Unsharp2) from the 3x3 blur (Unsharp3) "produces a Sharp1 signal", which "is essentially
  the difference between two low pass filters" and may be called "a 'mid band' mask" (pages 277 and 278). That is
  how w(1) to w(4) are made. Against: its Sharp2 and Sharp3 are each the input minus a blur, and claim 1's words
  describe those.
- **Toward, on the deciding question.** The tables do what E5 does: they may "include another form of coring threshold"
  and "a maximum sharpening amount ... which may reduce ringing artifacts", with any function between (page 279).
- **Away.** The claim says "lookup tables", and the description presents them as an alternative to "fixed values", each
  with a number of stored entries read by index. E5 stores and looks up nothing. Whether a formula with the same
  effect counts as equivalent is a legal question.
- **Design change.** None is needed for the literal wording, as long as E5 stays a formula. Computing it through a
  stored table, even only for speed, would supply the deciding element.
- **Earlier art** (filed 2012-05-31): Laine and others 1994; Ricoh US 7,599,570; darktable 0.8 (2011-02-15); Hanika
  and others 2011.

### S10. US 9,299,130 (Tufts), to 2034-05: Unclear, no clear lean

Source: grant, columns 20 and 21. Claim 1 is the only independent claim.

| Element (claim 1) | Design |
|---|---|
| "receiving a first input image (I)" | E1 |
| "generating, using a computer processor, N secondary outputs (I_n, n=1, 2, ... N-1, N) using N combinations of secondary image processes and/or parameter sets derived from the first input image (I)" | **Deciding.** u(0) to u(4), each made with its own g(j), T(j) and M(j), if one scale's added detail is a "secondary output" |
| "fusing the intermediate outputs to yield a processed output (I')" | **Deciding.** E6, if adding is "fusing" |
| "including decomposing the first input image into different grayscale representations" | E2: w(0) to w(4), if a detail layer is a "grayscale representation" |
| "separately processing the different grayscale representation to provide outputs" | E5: each scale on its own |
| "and fusing the outputs to yield the processed output (I')" | E6, as above |

- **To read**: a detail layer must be a "grayscale representation" and a sum must be "fusing". Neither is a stretch of
  the bare words.
- **Toward.** Column 6: "the input image is decomposed into N grayscale representations by bi-dimensional empirical
  mode decomposition, for example", and each "is separately processed and fused to yield the output image, as shown in
  FIG. 5". That method also splits an image into layers of detail. In FIG. 8 (column 9) a color image goes to a
  space such as CIELAB and only its luminance is processed, as in E1.
- **Away.** Column 5: the secondary outputs "emulate the multiple source images which are assumed to be available in
  multi-sensor data fusion applications", so whole images enhanced in different ways. Also column 5: "when all the
  secondary outputs are equivalent, e.g., I0=I1=...=IN, then I'=I0". That holds for averaging or selecting, not
  for a plain sum like E6.
- **Design change.** No small one: treating each scale separately and adding the results is the design itself. Applying
  one threshold and one limit to a single combined detail signal would weaken "separately processing", but is a
  different and probably worse sharpener.
- **Earlier art** (priority 2013-03-15), the most relevant point for a human here: Laine and others 1994; Starck and
  others 2003; darktable 2009 to 2011. All split an image into scales, process each and recombine. The patent's own
  Table 3 (column 14) lists "Multi-scale Unsharp-Masking" and "Laine's Algorithm" among existing methods.

### S12. US 8,712,151 (Intuitive Surgical), to 2032-04: Unclear, leaning Does not read

Source: grant, columns 23 to 26. Independent claims: 1, 21.

| Element (claim 1) | Design |
|---|---|
| "transforming, by the processor, a first plurality of the color components of the first color space into a modified brightness component using a first transformation" | **Deciding.** RGB to L (E1) and then L to L' (E2 to E6), only if both together are one "first transformation" |
| "wherein the first transformation is different from a second standards transformation that transforms all color components of the first color space into a brightness component of the second color space" | **Deciding.** E1 alone is exactly the standard Oklab conversion: not met. E1 with sharpening differs from it |
| "transforming, by the processor, all the color components of the first color space into the chromatic components of the second color space" | E1: a and b |
| "transforming ... the modified brightness component and the chromatic components of the second color space into a plurality of new color components of a second visual color image, the plurality of new color components being in the first color space" | Conversion back to RGB (E9). E7 first multiplies a and b by L'/L, so the chromatic components used are changed too |
| "wherein the second visual color image has enhanced contrast in comparison to the first visual color image" | Sharpening, if that is contrast |
| "transmitting, by the processor, the plurality of new color components to a device" | Output to the screen |

- Claim 21 needs "a camera, wherein the camera captures light and thereby creates a first visual color image": missing.
- **To read**: a standard conversion, stored before the edit chain, and a later separate edit of L must together count
  as one "first transformation".
- **Toward.** Column 9: "The intermediate brightness component is further processed to generate a modified brightness
  component in the second color space". One embodiment (FIG. 7, column 21) scales the levels of a Laplacian pyramid
  by 1.5, 1.4 and 1.3 within that step. Dependent claim 10 adds "less than all the color components", which suggests
  that claim 1 also covers using all of them.
- **Away.** Every embodiment changes *how brightness is formed*: "discarding some or all of one color component of an
  original color image when determining a new brightness" (column 1); one definition "is not a standards transformation
  because the value of coefficient t11 is set to zero" (column 11). Sharpening is a different module there: "image
  enhancement module 135 may include a sharpness enhancement module, such as the widely used unsharp mask" (column 6).
- **Design change.** Applying L'/L straight to linear RGB, with a and b never computed for this edit, would remove the
  chromatic components. Not small, as the working image is stored as Oklab.
- **Earlier art** (filed 2011-02-14): Toet 1992; Starck and others 2003; GIMP "Wavelet sharpen" 2008; darktable 2009.

### S13. US 10,762,604 (Apple), to 2038-11: Does not read

Source: grant, columns 20 to 22. Independent claims: 1, 13, 17. Claims 1 and 17 need to "determine one or more tones
within the image and apply first changes" based on them: missing. Claim 13:

| Element (claim 13) | Design |
|---|---|
| "receiving, via enhancement circuitry, a high resolution luma channel and a low resolution luma channel each corresponding to an image" | L is the first. **Missing: the low resolution luma channel.** Every c(j) has as many pixels as L (E2) |
| "comparing ... the high resolution luma channel and the low resolution luma channel to generate differences" | w(0) is L minus a blur, but not minus a low resolution channel |
| "generating ... a first change to the high resolution luma channel based at least in part on the differences" | would be u(0) |
| "a second change ... based at least in part on: a boost to a range of frequencies of the high resolution luma channel; and a correction minimizing undershoot or overshoot of the boost at edges of the image" | Boost: another u(j). Correction: E5's limit lowers overshoot everywhere but finds no edges. A second doubtful element |
| "enhancing ... based at least in part on a blend of the first change and the second change" | E6, if a sum is a "blend" |
| "outputting the enhanced luma channel" | E6 |

- **To read**, a blurred image of full size must count as "low resolution". The description treats resolution as pixel
  count: "resolution (e.g., dimensions of pixels to be used)" (column 1); the low resolution input may be "a sample
  (e.g., 1 out of 4 pixels)" (column 17); and a blurred version has its own name, "filtered low resolution input"
  (column 18). The text leans clearly away. This is still a judgment about a word: see Open uncertainties.
- **Design change.** Already in place: nothing is downsampled. A pyramid, or comparing the E8 preview copy with the
  full image, would supply the element.
- **Earlier art** (filed 2018-08-02): Laine and others 1994; Starck and Murtagh; darktable.

### N7. US 8,120,679 (Nikon), to 2030-08: Does not read

Source: grant, columns 73 and 74. This replaces the earlier note's page-tool text. Independent claims: 1, 5, 6; claims
3, 4 and 7 put claim 1 in an apparatus, a camera and a medium.

| Element (claim 1) | Design |
|---|---|
| "extracting edge components based upon the original image" | E2: w(j) |
| "correcting the extracted edge components by attenuating the individual edge components" | E5: d / (1 + d/M) is smaller than the detail it came from |
| "so that a frequency distribution related to intensity of the edge components approximates a Gaussian distribution with a specific width" | **Missing.** E5 has no target distribution. It sets everything up to T(j) to 0 and rises steadily to a cap |
| "executing edge enhancement for the original image based upon the corrected edge components" | E6 |
| "wherein the specific width used with the Gaussian distribution matches a width of a noise fluctuation index value set for the original image" | **Missing.** No noise value is measured or modeled (E4) |

- Claims 5 and 6 have the same Gaussian element, and also need "correcting the synthesized edge components", that is,
  after the bands are combined. E6 only adds: also missing.
- **To read**, the output of E5 would have to "approximate" a Gaussian by accident, and a user's threshold or limit
  setting would have to be a "noise fluctuation index value" equal to its width.
- **Description, clearly away.** It sets itself apart from related art "whereby the output edge intensity monotonously
  increases relative to the input edge intensity" (columns 29 and 30), which is what E5 does. Its own function will
  "completely eliminate edge component with amplitudes thereof matching or greater than a specific value", in the form
  e' = e exp(-e^2/sigma^2): it keeps weak detail and drops strong detail, the opposite of E5.
- **Design change.** None needed. Closer would be a limit curve that falls back toward 0 for strong detail, or a limit
  tied to a noise value.
- **Earlier art** (priority 2008-08-01): US 6,754,398 and JP 2005-353102, both named in its background; Donoho 1995;
  Laine and others 1994.

### N8. US 8,339,484 (Nikon), to 2029-07: Does not read

Source: earlier note (page images). Independent claims: 1, 12, 14, 16. Claim 12 comes closest, with E9's raw noise
reduction followed by this sharpening:

| Element (claim 12) | Design |
|---|---|
| "separating the original image into a noise component and a noise-free image" | E9 makes a cleaner image. It never outputs the removed part |
| "extracting a true edge component of the original image based upon the noise-free image" | E2, on an image that had the raw noise reduction |
| "extracting a true edge component by eliminating a residual noise component contained in the edge component from the edge component based upon a level of the noise component" | **Missing.** E5 subtracts T(j), but T(j) is a user setting times a fixed table. It takes nothing from the noise E9 removed or from its noise level |
| "executing edge enhancement for the original image based upon the true edge component" | E6 |

- Claims 1 and 16 need a ratio that is larger "if an absolute value of the extracted noise component is greater", and
  claim 14 "excluding a residual edge component contained in the noise component": both missing.
- **To read**, a user's "noise threshold" slider would have to be "a level of the noise component". The claim ties that
  level to the component separated from this image; the name of the slider does not.
- **Design change.** None needed. If T(j) were ever set, or preset, from the raw noise reduction's noise level or
  result, the missing element would be in question and the verdict would become Unclear.
- **Earlier art** (priority 2008-08-01): Donoho 1995; US 6,754,398, by the patent's own background.

### T1. JP 5359646 B2 (Nikon), to 2029-07: Does not read

Source: claims in the original Japanese, quoted by the page tool from Google Patents. The quotes of claims 3 and 7 skip
some fragments. The English glosses are this agent's own, not an official translation. Independent claims: 1, 3, 5, 7.

| Element (claim 1) | Design |
|---|---|
| "所定のノイズゆらぎ指標値で表されるノイズ成分を含む原画像" (an original image whose noise is expressed by a given noise fluctuation index value) | **Missing.** No noise value is measured or modeled (E4) |
| "逐次的に低い解像度を持つ複数の帯域制限画像を生成し" (making band-limited images of successively lower resolution) | E2, only if "resolution" means fineness of detail; the pixel count never falls |
| "各帯域制限画像のエッジ成分を抽出し", then "統合して" (extracting each one's edge component, then combining them) | w(j), and the sum in E6 |
| "前記統合されたエッジ成分に対して、該エッジ成分の大きさを前記ノイズゆらぎ指標値と比較することによって" (comparing the size of the **combined** edge component with the noise index) | **Missing.** E5 works on each scale before the sum; nothing is compared or changed after it |
| "ノイズゆらぎ幅よりも大きなエッジ成分を減衰する補正をし" (a correction attenuating edge components **larger** than the noise fluctuation width) | E5 does weaken strong detail, but per scale, against a user setting |
| "前記補正された統合エッジ成分に基づき、前記原画像に対してエッジ強調を行う" (enhancing the original from the corrected combined component) | E6 adds u(j) with no such correction |

- Claim 5 corrects the combined component in the same way. Claims 3 and 7 correct each band **and then again**
  ("再度") the combined component. So the step after combining is missing from all four.
- **Different from N7**: the quoted text does not mention a Gaussian distribution. It only needs strong edges attenuated
  relative to a noise width, which is closer to E5's limit than N7 is. This also answers the direction question in the
  search notes: it is the *larger* components that are attenuated.
- **Design change.** None needed. Applying a limit to the summed detail, with that limit tied to a noise value, would
  supply the missing elements. A limit on the sum alone would supply part of them.
- **Earlier art** (priority 2008-08-01): as N7.

### T2. JP 5343743 B2 (Nikon), to 2029-07: Does not read

Source: as T1. Independent claims: 1, 3, 5, 6 (7 to 9 are a program, an apparatus and a camera using them). For claims
5 and 6 the tool quoted only the last element in full and described the others as matching claims 1 and 3.

| Element (claim 1) | Design |
|---|---|
| "原画像に基づきノイズ成分とエッジ成分を抽出し" (extracting a noise component and an edge component) | E2 gives detail only. **Missing: an extracted noise component**; E9 outputs none either |
| "前記抽出したノイズ成分の絶対値が大きければ大きいほど、前記エッジ成分に含まれる残存ノイズ成分の割合が大きいと推定し" (estimating a larger share of residual noise where the extracted noise is larger) | **Missing.** |
| "前記エッジ成分から前記推定した残存ノイズ成分を除外することにより実エッジ成分を抽出し" (removing that residual noise from the edge component) | E5 subtracts T(j), which is a user setting, not an estimate |
| "前記抽出した実エッジ成分に基づき、前記原画像のエッジ強調を行う" (enhancing from the result) | E6 |
| "ノイズゆらぎ指標値を、前記抽出した各画素位置におけるノイズ成分の絶対値と比較する" (abridged: comparing a noise index with the noise found at each pixel) | **Missing.** |

- Claim 3 is the same on combined band-limited images. Claims 5 and 6 replace the comparison with a Gaussian function
  of the extracted noise's absolute value. All need the extracted noise component.
- **Compared with N8**: no claim here is as broad as N8's claim 12, so T2 is further from the design than N8.
- **Design change.** None needed. **Earlier art**: as N8.

### T4. US 10,572,981 B2 (Konica Minolta), to 2038-05: Does not read

Source: grant, columns 8 and 9 (USPTO page images). Claim 1 is the only independent claim; claim 8 is a radiation
imaging system containing it.

| Element (claim 1) | Design |
|---|---|
| "a hardware processor which decomposes a signal value of input image data into band-limited signals having different frequency bands from each other" | E2 |
| "a storage which stores pieces of preset data, each of the pieces of preset data comprises tables to associate frequency with a response and to prescribe different response properties from each other" | f(j) is one fixed table of thresholds, and g(j) a formula: at most a weak match |
| "at least one of the pieces of preset data includes multiple tables in combination, which are different from each other and used according to a feature value calculated from the input image data" | **Missing.** Nothing is calculated from the image to choose a setting (E3, E4) |
| "select a piece of preset data from the pieces of preset data stored in the storage", then "convert the decomposed band-limited signals on a basis of tables in the selected piece of preset data" | Only if the program stored sharpening presets as such tables |
| "reconstruct the converted band-limited signals into enhanced image data", then "addition of the enhanced image data which is multiplied by a predetermined enhancement coefficient to the input image data" | E6, with amount as the coefficient |

- The description makes the feature value a pixel's density or a statistic such as a standard deviation (column 4), and
  switches tables pixel by pixel on it (column 5).
- **Design change.** None needed. Saved presets alone would not supply the missing element; a scale weighting that
  changes with brightness or local variance would.
- **Earlier art** (priority 2017-03-30): its own background says JP H10-75395 (1998) already converted bands,
  integrated them, multiplied by a coefficient and added the result to the original.

### T5. US 2024/0212148 A1 (Stryker), **pending application**: Unclear as published, leaning Does not read

Source: published application, pages 10 and 11 (USPTO page images). **These are not granted claims.** They can be
narrowed, broadened or refused, so this verdict is only for the text of 2024-06-27. Independent claims: 1 and 12
(methods), 20 and 29 (the same as systems). Every one is "for sharpening a medical image".

| Element (claim 12; 29 is alike) | Design |
|---|---|
| "receiving the medical image" | **Deciding, first.** An ordinary photo is not one. The program does not know what a photo shows, and the description includes a stored single image and an "open-field image" (paragraph 65), so a clinical photo might be |
| "computing a sharpening value for the respective pixel based on a local contrast associated with the respective pixel and at least one sharpening function" | E5: u(j) from w(j) |
| "in accordance with the local contrast being positive, using the sharpening value for the respective pixel to increase a brightness value for the respective pixel by a first amount" | E6 |
| "in accordance with the local contrast being negative, using the sharpening value for the respective pixel to decrease the brightness value for the respective pixel by a second amount that is less than the first amount would have been had the local contrast been positive" | **Deciding, second.** Measured in L: **not met**, as E5 adds and subtracts equal amounts. Measured in linear light: met, because E7 scales by (L'/L)^3, and an equal step in L is smaller downward than upward |

| Element (claim 1; 20 is alike) | Design |
|---|---|
| "receiving the medical image" | as above |
| "a first sharpening function for at least some areas of local contrast magnitude in the medical image that are below a first local contrast magnitude threshold for suppressing sharpening of noise-based contrast" | E5 up to T(j), if adding nothing is a "sharpening function" |
| "a second sharpening function ... between the first local contrast magnitude threshold and a second local contrast magnitude threshold" | **Missing, read literally.** Above T(j) E5 is one formula with no second threshold; M(j) is a limit approached gradually, not a point where the function changes |
| "a third sharpening function ... above the second local contrast magnitude threshold for attenuating sharpening relative to the second sharpening function" | **Missing, read literally**, although E5's effect is similar: the stronger the detail, the smaller the share added |

- **To read** (claim 12), the photo must be a medical image and "brightness value" must mean linear light, not the value
  being sharpened. **To read** (claim 1), the photo must be a medical image and one smooth formula must count as two
  functions split at some point.
- **Leaning.** The description calls the luminance image "the set of brightness values for the pixels of the medical
  image" (paragraph 49) and gets the unequal amounts from a *different function* for dark sides (equation 3), working on
  the channel it sharpens. Here that channel is L, where the amounts are equal. That points away from linear light.
- **Design change.** For claim 1, keep the single smooth formula: a curve in three pieces with a second threshold would
  supply the missing elements. For claim 12, no small change: the effect comes from sharpening a perceptual lightness
  at all. Adding a deliberately smaller amount on dark sides would meet that element in any units.
- **Earlier art** (priority 2022-12-23): US 4,422,094 (RCA, 1981: small amplitudes cored, middle ones peaked, large
  ones pared, as described under Prior art) is close to claim 1. Whether sharpening in a cube-root lightness, which
  has the claim 12 effect in linear light, was published earlier was not searched here.

### T6. EP 4172929 B1 (Samsung), to 2041-12: Does not read

Source: English claims of the grant on the EPO publication server, quoted by the page tool. Independent claims: 1 and
8; 15 is a medium for the method of claim 1. These differ from S14's claims 1 and 8.

| Element (claim 1; 8 is alike, on a device) | Design |
|---|---|
| "obtaining (1402) multiple image frames of a scene using at least one under-display camera, UDC, of an electronic device", "captured using different exposures" | **Missing.** One photo, no camera |
| "combining (1404) the first image frame and the second image frame to generate a blended image of the scene and a map" | **Missing.** |
| "identifying (1406) a correction signal based on a comparison of the blended image and an output of a point spread function inversion, PSFI, process" | **Missing.** The design inverts no blur |
| "modifying (1408) the correction signal based on the map" | **Missing.** No map or mask |
| "generating (1410) an image of the scene based on the modified correction signal and the blended image of the scene" | E6 resembles it, without those inputs |

**Design change.** None needed.

### T9. JP 5599520 B2 (Japan Science and Technology Agency), to 2033-05: Unclear for lack of text, leaning Does not read

Source: **no full claim was obtained.** What follows comes from summaries of search results that pointed at the owner's
own copy of the grant (`jst.go.jp/chizai/pdf/JP0005599520B2.pdf`), which answered 404. Except for the opening phrase,
nothing here is a quote, and the other independent claims (a method and a program are mentioned) were not seen.

| Element (claim 1, as summarized by the tool) | Design |
|---|---|
| "記憶部と制御部を少なくとも備えた画像処理装置" (an apparatus with storage and a control unit; quoted in the result's title) | a computer |
| Stored filters of a "広義かざぐるまフレームレット" (broad-sense pinwheel framelet), excluding the simple pinwheel framelet | **Appears to be missing.** E2 has one smoothing kernel and one detail band per scale |
| Multiresolution decomposition of the image with that framelet into subband signals | E2 decomposes, but not with that framelet |
| Attenuating or amplifying subbands chosen by the frequency characteristic **or** the orientation of their filters, then rebuilding | E3 weights by scale, which is a frequency characteristic. This part would be met |

- **Leaning.** Per a tool summary of the owner's related JP 5456929, such a framelet has one approximation filter with no
  orientation and several detail filters, one per orientation. E2 has none with an orientation.
- **What decides it**: the definition of the broad-sense pinwheel framelet, and whether every independent claim needs it.
- **Design change.** Probably none needed. Orientation-selective filters would bring it closer.

### All other rows: Do not read

Quotes are from the earlier note. "(tool)" marks rows whose claims were only ever seen through the page tool. An
asterisk marks rows the earlier note had as Reads or Unclear with some option; that option is not in this design.

| Row | Patent | Missing element |
|---|---|---|
| S1* | US 9,123,126 (Qualcomm) | thresholds "based on a brightness of the image": T(j) and M(j) are not (E4) |
| S3 | US 9,641,820 (Apple) | "blue-chroma metric value" and "texture metric value" |
| S4* | US 8,290,292 (Agfa) | "translation difference images": E2 subtracts a blur, never a shifted copy |
| S5 | US 8,081,832 (Agfa) | "amplification image ... as the ratio of two images" made of translation differences. E7's ratio L'/L acts on color, not on detail |
| S6* | US 8,050,513 (Agfa) | "translation difference images", as S4 |
| S7 | EP 1933273 (Agfa) (tool) | amplification image "as the ratio of 2 images", as S5 |
| S8 | US 9,002,134 (Riverain) | "histogram matching"; "resizing the image and adjusting the image bit depth" |
| S9 | US 10,290,108 (United Imaging) | "a second decomposition algorithm being different from the first" |
| S11 | US 9,836,433 (Rockwell Collins) | "image registration ... in conjunction with two or more images" |
| S14 | US 11,727,540 (Samsung) | claim 1: edge map and halo masks; claim 8: "non-local filtering for noise reduction"; 10, 16, 22: several frames |
| S15 | US 8,805,114 (TI) | "Luminance Transient Improvement", "Chrominance Transient Improvement", masks |
| S16 | US 8,761,537 (ViXS) | "transient-adjusted pixel value"; 24, 27: "first adjusted chrominance value" (E7 multiplies a and b once by L'/L and has no such intermediate value). All: "a video signal" |
| S17* | US 8,131,103 (Philips) | "luminance mask": nothing depends on brightness (E4) |
| S18 | US 8,228,560 (ACD Systems) | claim 37: "applying the response curve to the filtered image". E9's tone curve is a separate step and gives no local multipliers |
| S19 | US 9,349,161 (Canon) | any condition on saturation |
| S20 | US 9,466,008 (Samsung Display) | gradient and Laplacian line gain; claim 12: "blend coefficient" |
| S36 | US 9,697,588 (Intuitive Surgical) (tool) | sharpness information moved to the "same transformation level representation" of another color component. a and b have no levels here; E7 scales them by one ratio |
| S38 | US 11,551,336 (Apple) (tool) | identifying "one or more tones" |
| S39* | EP 1933272 (Agfa) (tool) | "translation difference images", as S6 |
| N1* | US 8,244,034 (Nikon) | noise signals for luminance and for chrominance from band-limited images: no such step here, and E9 does not split into bands |
| N2* | US 8,238,683 (Nikon) | claim 1: two noise removals per band; sharpening claims 17, 18: "applying a band pass filter to each low-frequency image and ... to each high-frequency image" |
| N3 | US 8,369,640 (Nikon) | "fine edge component ... contained in the temporary noise component" |
| N4 | US 8,059,910 (Nikon) | second high-pass filter, "weighted Gaussian coefficient" |
| N5 | US 8,265,412 (Nikon) | testing the extracted noise "again" |
| N6* | US 8,249,341 (Nikon) | the "ratio between a differential of the gradation characteristics" of two color spaces |
| N9* | US 7,983,511 (Adobe) | "flat noise space"; "identifying detail pixels and non-detail pixels" |
| N10 | US 8,374,457 (Adobe) | "structure-preserving filter" on the "initial noise layer" |
| N11 | US 7,983,503 (Zoran, now Qualcomm) | "downscaling" and "serially connected non-linear filter units" |
| N12 | US 9,135,681 (ST) | dynamic ranges of luminance and chrominance |
| N13 | US 9,142,012 (Apple) | averaging of differences to neighbors within "a noise threshold": E2 uses every tap |
| N14* | US 9,710,896 (Apple) | noise filtering of a chrominance component "using a sparse filter": a and b are never filtered (E1) |
| N16 | US 8,532,373 (TI) | "Bayer domain" channels changed "jointly" as wavelet coefficients: this step comes after demosaicing, and E9 has no such coefficients |
| N17 | US 7,778,484 (138 East LCD) | "normalized inter-scale energy": no scale looks at another |
| N18 | US 12,254,603 (Google) | "identifying a flat region of the subband" and a threshold from its variances |
| N19 | US 10,223,772 (Algolux, now Qualcomm) | "pixel patches" compared in the raw image |
| N20 | US 9,479,744 (Samsung) | "a flatness of the Bayer image signal" and a choice between "a strong low pass filter and a weak low pass filter". The nearest to E9; see Open uncertainties |
| N21 | US 12,288,313 (AMD) | downscaling, then "upscaling the downscaled image" and "fusing". E8's reduced copy is never scaled up or combined |
| N22 | US 12,254,601 (Samsung) | red and blue filtered from "the denoised green color channel" |
| N23 | US 8,599,289 (Nikon) | "base layer from the captured image and the de-noised image" |
| N24 | US 9,171,355 (Qualcomm) | near-infrared image |
| N25 | US 8,149,336 (Honeywell) | "a previous noise-reduced video frame" |
| N26 | US 11,164,295 (Stewart) | levels of different "sampling resolution"; "auto throttle" |
| N27 | US 11,967,046 (Stewart) | "dynamic headroom management", "lower resolutions": E5's limit is a setting, not headroom |
| N29 | US 8,310,567 (Samsung) | models of dark-current, shot and fixed-pattern noise together |
| N30 | US 11,423,514 (Contrast) (tool) | several sensors or HDR video; a DCT |
| N31 | US 11,888,506 (Aeronix) (tool) | "an object detection block" in a time and frequency array |
| N33 | EP 2824638 (Canon) (tool) | "reconstruction processing on projected images" (tomography) |
| C1 | US 7,809,208 (Microsoft) | clamping to the largest and smallest value in a window: E5 looks at no neighbors |
| C3 | US 10,846,829 (Ambarella) | detecting an edge and sampling perpendicular to it |
| C5 | US 10,600,167 (Nvidia) (tool) | the prior frame |
| C6 | US 11,600,036 (Nvidia) (tool) | "temporal ray-traced samples" |

## Search log

"Web" is a US-only web search tool that returns about ten links with no total; "Web/GP" is the same,
restricted to patents.google.com. "Page" is a fetch of `patents.google.com/patent/<number>/en` through a
page-summarizing tool.

| Database | Query | Date | Hits | Result |
|---|---|---|---|---|
| Page | the 31 numbers of the earlier note's unscreened list | 2026-12-31 | 31 loaded | all screened, table above |
| Page, citation tables | US9299130B2, US8712151B2, US10762604B2, US8120679B2 | 2026-12-31 | read | leads; US8285076 |
| Page, citation tables | US9031319B2 (also without `/en`), US20130321700A1 | 2026-12-31 | tables not in the text returned | **not followed** |
| Page, family | US20120209287A1, US20140341481A1, US20200043138A1, JP5482007B2, JP5482006B2, JP5359646B2, JP5343743B2 | 2026-12-31 | read | Tufts, Intuitive, Apple US10762604: no foreign family member shown; Nikon JP rows T1 to T3 |
| Page | US8285076B2, US20240212148A1, US8165415B2, US8855416B2, US8331711B2 | 2026-12-31 | loaded | T5 |
| Page, citation tables | US9407890B2, US10572981B2, US8417050B2, US11727540B2, US20240212148A1 | 2026-12-31 | read | leads, T6 |
| Web | "US9031319" luma sharpening cited by; Apple luma sharpening counterpart (2 queries) | 2026-12-31 | about 10 each | US11010870; no counterpart seen |
| Web/GP | detail-size slider, Gaussian center over frequency bands | 2026-12-31 | about 10 | US7268916, US7333671 |
| Web | user-selected frequency range, bell-shaped gain over levels | 2026-12-31 | about 10 | none added |
| Web/GP | soft threshold then soft limit, per level | 2026-12-31 | about 10 | none added |
| Web/GP | Adobe sharpening detail, radius, masking | 2026-12-31 | about 10 | US7724980 |
| Web/GP | texture or clarity, Adobe, DxO, Skylum, Phase One | 2026-12-31 | about 10 | none added |
| Web/GP | lightness ratio applied to R, G, B | 2026-12-31 | about 10 | none added |
| Web/GP | Oklab sharpening 2023 to 2025 | 2026-12-31 | about 10 | no patent naming Oklab seen |
| Web/GP | reduced-resolution preview of sharpening (3 queries) | 2026-12-31 | about 10 each | T8, US9092240 |
| Web | medical multi-frequency enhancement added to the original | 2026-12-31 | about 10 | T4 |
| Web | DxO, Skylum, Corel, Topaz, FotoNation multi-scale detail | 2026-12-31 | about 10 | US7139036, US8582890 |
| Web/GP | Google multi-scale sharpening, coring, luminance ratio | 2026-12-31 | about 10 | US8873883 |
| Web/GP | sum of band differences added to original, coring, clipping | 2026-12-31 | about 10 | US8805114 (row S15) |
| Web/GP | Nikon, Canon, Olympus, Fujifilm, Sony fineness of detail | 2026-12-31 | about 10 | US5907642 |
| Web | 多重解像度 シャープネス ユーザ指定 周波数帯域 重み 正規分布 (Japanese) | 2026-12-31 | about 10 | T9 |
| Web/GP | Apple detail gain, coring, soft knee per band (2 queries) | 2026-12-31 | about 10 each | US20240404009, US11010870 |
| Web/GP | Samsung, Huawei, Xiaomi, OPPO per-layer threshold and limit | 2026-12-31 | about 10 | none added |
| Web/GP | 图像锐化 多尺度高斯差分 阈值 限幅 (Chinese); 细节尺寸 滑块 多尺度锐化 (Chinese) | 2026-12-31 | about 10 each | none added |
| Web/GP | perceptual lightness space, multi-scale, RGB ratio; cube-root LMS spaces | 2026-12-31 | about 10 each | none added |
| Web | multi-scale coring and clipping paper; Fattal 2007, Greenspan 2000 | 2026-12-31 | about 10 each | full texts not obtained |
| Web/GP | RCA coring and paring | 2026-12-31 | about 10 | US4422094 |
| Web/GP | endoscope, ultrasound, CT band gain by structure size | 2026-12-31 | about 10 | none added |
| Web/GP | Olympus, Pentax, Casio, Epson per-band threshold and maximum | 2026-12-31 | about 10 | none added |
| Web/GP | Intel, Nvidia, Qualcomm, AMD, MediaTek per-band coring and limit | 2026-12-31 | about 10 | none added |
| Web | Capture One, Phase One, ACDSee, Corel, Picasa halo limit | 2026-12-31 | about 10 | none added |
| Web/GP | "detail size" or "texture size" per-band gain peak, Sony, Panasonic | 2026-12-31 | about 10 | none added |
| Web/GP | Sony, Panasonic, Toshiba bands with coring and limiter | 2026-12-31 | about 10 | Sharp family, T7 |
| Web/GP | European multiscale sharpening with soft limiter | 2026-12-31 | about 10 | none added |
| Web | prior art: GIMP wavelet sharpen (2), darktable and RawTherapee (2) | 2026-12-31 | about 10 each | see Prior art |
| Web pages | `wavelet.c`, GIMP registry and port pages, darktable `diffuse.c`, `atrous.c`, manual, GitHub release | 2026-12-31 | loaded | see Prior art |
| Web pages | Debian `wavelet.c` (404); Fattal PDF at gfx.cs.princeton.edu and arXiv 1606.07396 (too large to fetch) | 2026-12-31 | failed | not read |
| Page | candidates and screened numbers named above | 2026-12-31 | loaded, number matching | statuses in the table |
| Page | AU2011312756B2 | 2026-12-31 | refused: redirect to google.com/sorry, not followed | not screened |
| Page | US20120308154A1, US20100002952A1, EP2059902B1, US20180114296A1, US8264615B2, US8615142B2 (sent together, last of the pass) | 2026-12-31 | all refused, same robot check, not followed or retried | not screened; fetching stopped |

### Claims

All on 2026-12-31. No page that opened showed prosecution history or an examiner's reasons, so none are used.

| Source | What | Result |
|---|---|---|
| USPTO grant PDF | US 9,299,130 (S10) | loaded; claims and description read from page images |
| USPTO grant PDF | US 8,712,151 (S12) | loaded; same |
| USPTO grant PDF | US 10,762,604 (S13) | loaded; same |
| USPTO grant PDF | US 8,120,679 (N7) | download aborted, 4 tries |
| Google-hosted grant PDF | US 8,120,679 (N7), `patentimages.storage.googleapis.com/23/a7/70/66716f1edfaf84/US8120679.pdf` | loaded; claims and description read from page images |
| USPTO grant PDF | US 9,031,319 (S2) | not obtained: aborted twice, then over the fetch tool's 10 MB limit |
| Google-hosted grant PDF | US 9,031,319 (S2), `https://patentimages.storage.googleapis.com/ab/72/f5/d3e664f5c7bb49/US9031319.pdf` | over the fetch tool's 10 MB limit, then loaded in full with a download tool (301 pages); claims and sharpening description read by text recognition |
| Google-hosted application PDF | US 2013/0321700 (S2's application), `https://patentimages.storage.googleapis.com/43/81/7e/a4de1209dba823/US20130321700A1.pdf` | not obtained: over the 10 MB limit |
| Google Patents pages | US9031319B2, US20130321700A1, US9332239B2, US9014504B2, US11089247B2 | about 44,000 characters each, without the sharpening description |
| Google Patents pages | S10, S12, S13 | description summarized by the tool, no claims shown; the PDFs were used instead |
| freepatentsonline, RPX | US 9,031,319 | refused (403) |
| Web (extended) | "Unsharp1" "Unsharp2" "Unsharp3" "Sharp1" "Sharp2" "Sharp3" YSH logic luma "difference between" "sharp LUT" US9031319 ... | S2's abstract; "Sharp1" defined only in a related publication |
| Web (extended) | US9031319B2 claims "a plurality of sharp signals representing differences ..." prosecution examiner reasons allowance | no examiner's reasons |
| Web | other queries that day on Apple luma sharpening (wording not kept) | related Apple patents only: US 8,643,770, 9,344,613, 9,014,504 |
| Earlier note | `docs/research/wavelet-sharpening-patents.md`, Claim analysis | quotes for S2, N8 and the table of other rows; no claims fetched again for these |
| Google Patents page | JP5359646B2 (T1), first 100,000 characters | loaded; claims in Japanese |
| Google Patents page | JP5343743B2 (T2), three windows | loaded; claims in Japanese in the last one |
| Google Patents page | JP5343743B2, `/ja` | refused: robot check, not followed. It was sent together with the request above, against the instruction to fetch one at a time. No Google Patents request was made after it |
| USPTO grant PDF | US 10,572,981 (T4) | loaded; read in full from page images |
| USPTO publication PDF | US 2024/0212148 (T5) | loaded; read in full from page images |
| EPO publication server | EP4172929 B1 (T6), two windows | loaded; English claims in the second |
| Web (extended), without Google Patents | 特許5599520 かざぐるまフレームレット 請求項1 ...; "JP0005599520B2" OR "特許第5599520号" ... | T9: partial claim summary, link to the owner's PDF |
| Owner's site | `jst.go.jp/chizai/pdf/JP0005599520B2.pdf` (T9) | 404 |
| J-PlatPat | `c1801/PU/JP-5599520/15/ja` (T9) | only a "Loading..." page |
| INPIT license database | L2022001473 | entry deleted |
| Web (extended), without Google Patents | pinwheel framelet image processing device Arai ...; US 9292910 ... | US 9,292,910, possible US counterpart of T9 |
| USPTO grant PDF; Justia | US 9,292,910 | aborted, 3 tries; refused (403) |

Status: Google Patents still showed S2 (to 2033-03-20) and N7 (to 2030-08-19) as active, as on 2026-12-28, and T1 and
T2 as active (to 2029-07-24).

## Open uncertainties

### Claims

For a human to decide:

1. **S10, "fusing" and "grayscale representations".** The one Unclear row with no clear lean and no small design change
   that avoids it. Whether the 1994 to 2011 art limits what the claim can cover is a legal question.
2. **S12, "first transformation".** Is a standard conversion, stored first and followed by a separate sharpening edit,
   one transformation that differs from the standard one?
3. **S2, "lookup tables".** Does a formula that has the same effect as the patent's tables count as one? The
   description already treats a difference of two blurs as a "sharp signal", which weakens the other missing element.
4. **S13, "low resolution luma channel".** The verdict rests on resolution meaning pixel count. If a blurred full-size
   image counted, claim 13 would be Unclear, not Does not read.

Weak evidence:

5. S7, S36, S38, S39, N30, N31, N33, C5 and C6 rest on page-tool quotes, some partly paraphrased. S39's national status
   was never checked. S18 has formulas that were not legible.
6. Apart from S2, S10, S12, S13 and N7, the earlier rows' claims were not fetched again, so an error in the earlier
   note's quotes carries over.
7. E9 was judged only as described here. The raw noise reduction has its own details (its noise level follows each
   pixel's own value); N20 comes nearest to it, and this note does not clear it.
8. N7's description (columns 15, 41 and 42; not its granted claims) shifts the weights over the scales as enhancement
   strength changes. E3's "detail size" is a separate setting, but other members of that family were not checked.

From the new rows:

9. **T5 is pending.** Its claims should be read again if it is granted, above all if "medical" is dropped. A human can
   check its state in USPTO Patent Center. Then two questions decide it: does "brightness value" in claim 12 mean the
   sharpened channel or linear light, and can one smooth formula be the second and third functions of claim 1? WO
   2024/137395, in the same family, was not read.
10. **T9's claims need a human** to open J-PlatPat (number 5599520) in a browser.
11. **US 9,292,910 was not read**, and is not in the table. Search results give the same inventors' family of framelet
    patents and say it covers sharpening. USPTO downloads broke off and Google Patents refused, so its status, claims
    and family link to T9 are unknown. The developer chose to skip it.
12. T1 and T2 rest on a tool's quotes of the Japanese and on this agent's own glosses. A Japanese reader should check
    T1's claims 3 and 7, whose quotes have gaps.

Design changes that would need a new reading:

- a limit on the summed detail (T1), a scale weighting that follows the image (T4), a curve in three pieces or a smaller
  amount on dark sides (T5), or orientation-selective filters (T9);
- taking every scale's detail from the input, or running E5 through a stored table (S2);
- downsampling, or comparing or combining the preview copy with the full image (S13, N11, N21, N26);
- a threshold or limit that follows brightness (S1, S17, S2 claim 20), or a measured noise level or the raw noise
  reduction (N7, N8);
- a limit curve that falls again for strong detail (N7), looks at neighboring pixels (C1) or finds edges (C3, S13, S14);
- filtering a or b, or adding lightness detail to them scale by scale (N1, N14, S36);
- a shifted-difference (dyadic) or edge-avoiding transform (S4, S6, S39).

### Candidate search

- **The search is unfinished.** New numbers that could matter were still appearing near the end (T7 and the
  Sharp family came from one of the last queries). Then Google Patents refused six fetches with a robot check.
- **Best leads, not screened**: the six refused numbers above; AU2011312756B2 and other foreign counterparts
  of Apple's 2009 and 2010 sharpening filings (earlier rows S29, C8, C9); CN102640499B (Apple, multi-scale
  unsharp mask with thresholds in the description); US20040075755A1, US20110267484A1, US8098953,
  US9743057B2, US20140185952A1.
- **Seen in search results or citation lists only, not screened**: US8223272, US10313565, US7894686,
  KR101311817, CN101981911B, US6614944, US9105102, US12762661 and the Apple directional scaling family,
  US20150078677A1, US20120274817A1, US8957999, US7227669, US7227670, US8340415, US6438270, US8391625,
  US20100195906A1, EP2166509A1, US20120078044A1, WO2014130343A2, US9842385, US7492962, US20110194757A1,
  US20080205785A1, US8594444, US20240404009A1, CN103514583A, CN101809988A, CN102789636A, CN105825472A,
  CN116894793A, WO2025011255A1, US8958638, US20150304524A1, US20150146995A1.
- **US9031319's citations, "Cited by" and similar documents were not followed**: the page text returned held
  drawings but no tables. No foreign counterpart was found by web search, which does not show there is none.
- **Not searched**: Espacenet, USPTO full text, J-PlatPat, CNIPA, and any classification (CPC) search.
  Pending applications were not looked for systematically.
- **Elements.** E8 (preview): three queries, thinly covered; no prior art was looked for. E9 (raw noise
  reduction before demosaicing, and the steps around the tool): no candidate search or prior art in this pass;
  the earlier note's noise rows touch parts of it, and CN110246089A (non-local means on a Bayer image, shown
  active to 2038) was left out as this step's sharpening does not use it. It needs its own look. E1, E7:
  searched by web only.
- **Prior art not read**: the Starck, Murtagh and Bijaoui books; RawTherapee, G'MIC, RegiStax and Siril
  sources; Fattal and others 2007 and Greenspan and others 2000 (full texts).
- **Claims.** T1 to T3 and T5 rest on a tool's summary (T1 to T3 translated from Japanese); T1's direction
  of attenuation (which side of the noise width) needs the original text. The claims of T6 and T9 were not
  seen.
- **Status.** T5 is pending and has no Status; a human should check it in USPTO Patent Center. T6 covers only
  the states where it was validated, which was not checked. Google's status is an estimate.
- **For the caller, not a patent matter**: E2, E3 and E6 closely match the GPL plug-in described in Prior
  art. Whether any code was or will be taken from it is for the developer to confirm.

