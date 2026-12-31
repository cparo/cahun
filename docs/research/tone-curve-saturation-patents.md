# Patent status of tying a tone curve's saturation to its slope

Research note, 2026-12-31. This is not legal advice and does not replace the judgment of legal
counsel. It was made by a demonstration workflow and records what public sources show, so a
reviewer can check it. Legal statuses come from Google Patents, whose status is Google's own
estimate and not a legal conclusion. **Google Patents refused every lookup by the agent**; a person
checked rows 8 and 9. Claims were compared for all 15 candidates, but the candidate search is **unfinished**: unread
leads remain (see Open uncertainties).

## Planned design

A manual, global edit in a desktop raw photo editor (`docs/architecture/editing.md` "Tone curve",
ADR-0048).

- **T1. The curve (context, exempt from research on its own).** A user-drawn curve of cubic Bezier
  segments maps Oklab lightness L to a new lightness, input and output both in stops relative to
  white (3 x log2 L). One curve for all pixels, no neighborhood, no image analysis.
- **T2. Saturation kept.** Hue and saturation (S = chroma / lightness) are otherwise kept, so chroma
  scales with the ratio of output to input lightness.
- **T3. Slope-dependent saturation.** Each pixel's saturation is multiplied by 1 + s x (slope - 1).
  s is one user setting from 0 to 1, default 0. The slope is the curve's derivative at that pixel's
  own input lightness, in stops per stop (log-log), limited to between -4 and 4.
- **T4. Opposite hue.** A negative multiplier gives the opposite hue (only where the curve falls and
  s is high enough).
- **T5. Fade near black.** Near black the edit fades gradually to changing lightness alone.

**The design chosen afterwards differs.** This note compares ADR-0048's design. ADR-0092 replaced T2 and T3: chroma is
multiplied by 1 + s x (slope - 1), with the slope taken on plain lightness, and s is 1 by default. At s = 1 the result is
the same as T2 and T3 together. At s = 0 chroma is unchanged, so T2 no longer applies. The multiplier comes from the slope, not
from the lightness ratio that EP 3 566 203 claim 5 recites, but where the slope in stops is 1 and s = 1 the two are equal. The
claims were not read again for it.

## Summary

| Technique | Verdict | Confidence |
|---|---|---|
| T2 | **Unclear** for one candidate, EP 3 566 203 claim 5. It turns on whether a user-drawn curve is an "optical-to-optical transfer function" and whether scaling Oklab is applying a common ratio to L, M and S. The other candidates read **do not read**. Keeping color ratios under tone mapping was published by 2009 | Low |
| T3 | **Does not read** on any candidate read. Two Dolby claims recite saturation from the tone curve's slope (US 9,224,363 claim 8; US 9,613,407 claim 19), but both also need display-adaptation elements the design lacks. The closest description is a Kodak patent filed 1998 whose 20-year term has passed | Medium on the documents read; low on completeness |
| T4 | **No claim found** that recites it. One nearby description (see Prior art) | Low: one query |
| T5 | **No claim found** that recites it. Three leads were read and screened out | Low: one query |

Only rows 8 and 9 have a checked status (in force). Each other verdict treats its patent as possibly in force. No verdict is
"Reads".

## Prior art

### T2

- R. Mantiuk, R. Mantiuk, A. Tomaszewska, W. Heidrich, "Color Correction for Tone Mapping",
  *Computer Graphics Forum* 28(2):193-202, 2009
  ([author's PDF](https://www.cl.cam.ac.uk/~rkm38/pdfs/mantiuk09cctm.pdf), DOI
  [10.1111/j.1467-8659.2009.01358.x](https://onlinelibrary.wiley.com/doi/abs/10.1111/j.1467-8659.2009.01358.x)).
  Eq. 1, C_out = (C_in / L_in) L_out, keeps color ratios. It points to Schlick, "Quantization
  techniques for the visualization of high dynamic range pictures", 1994, pp. 7-20 (**not read**).
- The background of US 6,438,264 (below) describes US 5,638,138 (Hickman) as multiplying color
  components by the ratio of modified to unmodified luminance (**Hickman not read**).
- The earliest description was not established.

### T3

- **Earliest found.** Gallagher and Gindele (Eastman Kodak), "Method for compensating image color
  when adjusting the contrast of a digital color image",
  [US 6,438,264 B1](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6438264),
  filed 1998-12-31, granted 2002-08-20 (read in full). For each pixel it takes the local slope f' of
  the tone scale function and scales the color difference signals by
  H = gamma (f' - f'0) + f'0, with f'0 = 1.0 and gamma "typically" from 0 to 1.0 (preferred 0.45).
  With f'0 = 1 this is the planned multiplier 1 + s (slope - 1). Its slope is on code values, not
  the log-log slope of the design. An optional weight varies the adjustment by color (skin).
- That patent cites Viggiano and Wang, "A Comparison Of Algorithms For Mapping Color Between Media
  Of Differing Luminance Ranges", TAGA Proceedings, 1992, pp. 959-974 (**not read**).
- Mantiuk et al. 2009 (above). Eq. 5, s(c) = (1 + k1) c^k2 / (1 + k1 c^k2), sets a color correction
  from the contrast factor c. Eq. 6 takes c as the slope of the global tone curve on a log-log plot
  at the pixel's own input luminance. So the slope is local to the tone level, not to a spatial
  neighborhood. The function is not linear in c and has no user setting. The paper also states that
  applying one curve to each of R, G and B equals its Eq. 2 with s = c when the curve is a power
  function, and is "very close" for other curves.
- T. Pouli et al., "Color Correction for Tone Reproduction"
  ([author's copy](https://user.ceng.metu.edu.tr/~akyuz/files/saturation.pdf); CIC 2013 going by
  the path of [another copy](https://vcgdata.isti.cnr.it/Publications/2013/PABASR13/cic_2013.pdf),
  which was not read) restates the same formula with c the log-log derivative, for global operators.
- Mantiuk et al. attribute a saturation exponent (their Eq. 2) to Tumblin and Turk, "LCIS", SIGGRAPH
  1999, pp. 83-90, and a saturation factor tied to local contrast compression to Pattanaik et al.,
  SIGGRAPH 2000 (**neither read**).

### T4 and T5

No full description of T4, or of T5's gradual fade, was read. Three patents describe something near:

- Near T4: US 9,699,482 (Philips, priority 2013-02-21), column 44: "one could treat the complementary
  hues as if they were of negative saturation". It is not tied to a curve's slope or claimed there.
- Near T5: US 9,036,205 (Canon, priority 2009-05-21), background, columns 1-2: changing only the luminance
  component of a dark pixel, with lower saturation as a result. That is T5's end state, not a fade.
- Near T5: US 11,158,032 (Dolby, priority 2017-03-20), column 13: saturation reduced at low luminance to
  "suppress chromatic noises at the low luminance levels". No claim recites it.

## Candidates

Patents that might cover an element of the design and might still be in force. Status is read
from Google Patents by the agent; a human fills in any row where that lookup failed. "Est. term
end" is 20 years from the earliest non-provisional filing plus any adjustment printed on the patent;
it ignores fees, disclaimers and other events. "Description only" means the claims read recite no
saturation or slope step, and the row is here because the description touches T3.

| # | Patent | Assignee | Priority / filing | Est. term end | Element it may touch | Link | Status | Checked |
|---|---|---|---|---|---|---|---|---|
| 1 | US 9,224,363 B2 | Dolby | 2011-03-15 / 2012-03-15 (PCT) | 2032-11-02 (232 days adj.) | T3 (claims 7, 8) | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9224363) |  | fetch refused |
| 2 | EP 2 687 005 B1 | Dolby | 2011-03-15 / 2012-03-15 | 2032-03-15 | T3 (re-saturation claims) | [EPO](https://data.epo.org/publication-server/rest/v1.2/patents/EP2687005NWB1/document.html) |  | fetch refused |
| 3 | US 8,593,480 B1 | Dolby | 2011-03-15 / 2012-03-15 (PCT), filed 2013-08-12 | 2032-03-15 | T3, description only | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8593480) |  | fetch refused |
| 4 | US 9,916,809 B2 | Dolby | 2011-03-15 / 2012-03-15 (PCT), filed 2015-11-17 | 2032-03-15 | T3, description only | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9916809) |  | fetch refused |
| 5 | US 10,255,879 B2 | Dolby | 2011-03-15 / 2012-03-15 (PCT), filed 2018-02-22 | 2032-03-15 | T3, description only | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10255879) |  | fetch refused |
| 6 | US 9,024,961 B2 | Dolby | 2011-12-19 / 2012-12-18 | 2033-07-08 (202 days adj.) | T3, description only | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9024961) |  | fetch refused |
| 7 | US 9,532,022 B2 | Dolby | continuation, filed 2015-03-19 | 2032-12-18 | T3, description only | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9532022) |  | fetch refused |
| 8 | US 11,158,032 B2 | Dolby | 2017-03-20 / 2018-03-19 (PCT) | 2038-06-30 (103 days adj.) | T2; T3 in description | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/11158032) | **In force** | Chris Paro, 2026-12-31 |
| 9 | EP 3 566 203 B1 | Dolby | 2017-03-20 / 2018-03-19 | 2038-03-19 | T2 (claims 3, 5); T3 in description | [EPO](https://data.epo.org/publication-server/rest/v1.2/patents/EP3566203NWB1/document.html) | **In force** | Chris Paro, 2026-12-31 |
| 10 | US 9,961,237 B2 | Dolby | 2015-01-19 / 2016-01-14 (PCT) | 2036-01-14 | T2 | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9961237) |  | fetch refused |
| 11 | US 11,024,017 B2 | InterDigital | 2017-11-30 / 2018-11-30 | 2038-11-30 | Saturation control with tone mapping; no slope claim | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/11024017) |  | fetch refused |
| 12 | US 11,989,855 B2 | InterDigital | 2017-11-30 / 2018-11-30 (PCT) | 2038-11-30 | Saturation control with tone mapping; no slope claim | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/11989855) |  | fetch refused |
| 13 | US 8,103,119 B2 | Nikon | 2005-06-20 / 2006-06-19 (PCT) | 2029-03-18 (1003 days adj.) | T2 (claim 9) | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8103119) |  | fetch refused |
| 14 | US 9,613,407 B2 | Dolby | 2014-07-03 / 2015-06-30 | 2035-07-24 (24 days adj.) | T3 (claim 19) | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9613407) |  | not looked up |
| 15 | US 10,540,920 B2 | Dolby | 2013-02-21 / 2014-02-13 (PCT) | 2036-05-24 (831 days adj.) | T2 (claims 17, 18) | [USPTO](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10540920) |  | not looked up |

Every Status is blank. For candidates 1 to 13, `patents.google.com` answered each fetch with a redirect
to Google's `sorry` (bot check) page, which was not followed. Candidates 14 and 15 were added later and
not looked up there.

Expired by term (filing date + 20 years, plus any printed term adjustment, is in the past), listed
for completeness and needing no check:

- US 6,438,264 B1, Eastman Kodak, filed 1998-12-31, adjustment 0 days, term ran to 2018-12-31. Its
  claim 1 recites T3 in substance: receive a tone scale function, calculate "a local slope of the
  tone scale function for each pixel", and adjust each pixel's color saturation signal "based on the
  calculated local slope".

## Claim analysis

**Every verdict below is "status not checked":** no legal status was obtained, so all candidates are
treated as possibly in force. A verdict compares claim text with "Planned design" and is not a legal
opinion. **Reads**: every element of some independent claim is met. **Does not read**: the named
element is missing. **Unclear**: the named element decides it. A dependent claim includes every
element of the claim it depends on.

USPTO quotes were read from page images. EPO quotes are short fragments returned by the fetch tool,
which will not reproduce whole claims, so a person should check them against the EPO page.

### 1. US 9,224,363 B2: Does not read (status not checked)

Source: USPTO page images, all 21 claims read. Independent claims: 1 (apparatus) and 16 (method).

| Element of claim 1 | Planned design |
|---|---|
| "an image data input device ... that receives image metadata for a color-timing display and image data comprising pixel values" | Pixel values: yes. Metadata for a color-timing display: **no such element** |
| "a parameterized transfer function characterized by a plurality of anchor points and a free parameter", with "a mid-range slope controlled by the free parameter" | T1 has user-placed curve points; no free parameter that leaves anchor points fixed is described |
| black level and white level anchor points "corresponding to a transformation from" the color-timing display's level to the target display's level | **No such element**: T1 is relative to white and knows no display |
| "the mid-tone anchor point affects a target brightness of the image data on the target display" | No such element |
| the color-timing display's black or white level "differs from" the target display's | **No such element** |
| at least one of those levels "is a value specified by the image metadata" | **No such element** |
| "an image data output device ... that outputs the transformed image data" | Yes |

Claim 16 recites the same elements as a method, with the same elements missing.

- Claim 7 (on claim 1): "re-saturate transformed image data pixels according to the amount of tonal
  compression of the transformed image data pixels". T3 resembles this step.
- Claim 8 (on claim 7): "re-saturate the transformed image data pixels based on the slope of the
  transfer function at the transformed pixel values". T3 resembles this step; it takes the slope at
  the pixel's input lightness. Claims 7 and 8 still need every element of claim 1.
- No method claim recites re-saturation.
- Prior art before the priority date (2011-03-15): US 6,438,264 (filed 1998, granted 2002) and
  Mantiuk et al. 2009. The front pages list US 6,438,264 as cited by the examiner. They list other
  papers by Mantiuk, not the 2009 color correction paper. The description's f(c) (equation 31) has
  the form of that paper's Eq. 5, with c the log-log slope.

### 2. EP 2 687 005 B1: Does not read (status not checked)

Source: EPO publication server, full English claims of the B1 text. Independent claims: 1 (apparatus) and 8 (method). Claims
13 and 15 refer back to claims 1-7 and 8-12.

| Element of claims 1 and 8 | Planned design |
|---|---|
| transform "according to a parameterized transfer function" with a free parameter for mid-range slope | As for US 9,224,363 |
| "the black level anchor point corresponding to a transformation from a black level of a color-timing display"; the same for white | **No such element** |
| "the black level of the color-timing display differs from the black level of the target display" (or white) | **No such element** |
| "configured to receive metadata associated with the image data" (about the color-timing display), from which anchor values are determined | **No such element** |

- Claim 7 (on claims 1-6): "configured to re-saturate transformed image data pixels according to the
  amount of tonal compression". Claim 12 (on claims 8-11) is the method form. Neither says "slope".
- Claim 13 adds "a user input configured to accept from a user a value for the free parameter", on
  top of the mapping unit of claims 1-7.
- Prior art before 2011-03-15: as for US 9,224,363.

### 8. US 11,158,032 B2: Does not read (in force)

Source: USPTO page images, all 19 claims read. Independent claims: 1 and 18 (methods); 16 and 17
are a system and a program product for claim 1.

| Element of claim 18 | Planned design |
|---|---|
| "converting a set of scene pixel values ... into a set of L, M and S scene pixel values represented in an LMS color space" | Oklab is computed through an LMS step |
| "deriving a scene light level I for the scene pixel ... as I=(L+M)/2" | **No such element**: Oklab lightness is a different weighted sum, of the cube roots of L, M and S |
| "mapping, based on an optical-to-optical transfer function (OOTF), the scene light level I to a mapped light level" | T1 maps lightness; whether a user's creative curve is an OOTF is open |
| "L'=L*OOTF(I)/I, M'=M*OOTF(I)/I, and S'=S*OOTF(I)/I" | T2 has the same kind of effect (see candidate 9), but not with this I |
| "generating a display image" from the mapped values | Yes |

Claim 1 needs "I, T and P scene pixel values represented in an ICtCp color space": **no such
element**, the design uses Oklab. Claims 3 and 4 (on claim 1) multiply T and P by "a saturation
adjustment factor" computed from I and the mapped I, as a difference or a ratio. No claim recites a
slope or a fade near black. The description does show the slope of the tone curve (FIG. 1C) and a
saturation factor that is reduced in low luminance (FIG. 1D), but does not compute the factor from
the slope.

### 9. EP 3 566 203 B1: Unclear for T2 (in force)

Source: EPO publication server, full English claims of the B1 text. Independent claims: 1 and 5 (methods); 14 and 15 are a
system and a program product for claims 1-13. Claim 1 needs "an ICtCp color space": **no such
element**. Claim 5 has no fixed formula for the light level, unlike US claim 18:

| Element of claim 5 | Planned design |
|---|---|
| convert scene pixel values to values "represented in an LMS color space for the scene pixel" | Oklab is computed through an LMS step |
| "deriving (414) a scene light level for the scene pixel" from L, M and S | Possibly: Oklab lightness is computed from L, M and S |
| "mapping (406, 416), based on an optical-to-optical transfer function" | **Decides it**: is a curve the user draws an "optical-to-optical transfer function"? |
| "applying (418) a common ratio to each of the L, M and S scene pixel values", computed "from the scene light level and the mapped light level" | **Also decides it**: T2 scales Oklab L, a and b by one ratio r. Arithmetically that equals scaling L, M and S by r cubed, but the design does not state that it performs that step |
| "generating a display image" from the mapped values | Yes |

- What bears on the first question: the description (US text, columns 5-6) says an OOTF converts
  "scene light levels" to "mapped light levels", for display devices, and may follow standards or
  "non-standard specifications". It does not describe a curve drawn by a user.
- The comparison is closest with s = 0 and away from black, where T3 and T5 do nothing. With T3
  active, chroma no longer follows the common ratio.
- Claim 3 (on claims 1 or 2) multiplies T and P by "a saturation adjustment factor". Claim 6 makes
  the light level an average of L and M. Claim 7 makes the ratio mapped over scene light level.
- Prior art before the priority date (2017-03-20): Mantiuk et al. 2009, Eq. 1, applies one ratio
  L_out / L_in to every color channel. It is written for color channels, not for LMS and an OOTF.

### 10. US 9,961,237 B2: Does not read (status not checked)

Source: USPTO page images, all 17 claims read. One independent claim, 1; claims 16 and 17 are an
apparatus and a storage medium for it.

| Element of claim 1 | Planned design |
|---|---|
| a first output image "in a perceptually-quantized IPT (IPT-PQ) color space" | **No such element** (Oklab) |
| "applying a non-linear mapping to the intensity pixel values" | T1 |
| "adjusting the chroma components pixel values of the first output image based on changes in intensity" | T2 |
| "a saturation metric (S) as the sum of squares of the chroma components", applied "to darken bright saturated colors and to desaturate highly saturated colors" | **No such element** |
| "applying a detail preservation function to the modified intensity pixel values" | **No such element** |

Claim 10 gives the saturation mapping as Im - Io + 1. No claim recites saturation from a slope.
Prior art before the priority date (2015-01-19): Mantiuk et al. 2009, which the patent cites.

### 13. US 8,103,119 B2: Does not read (status not checked)

Source: USPTO page images, all 27 claims read. Independent claims: 1 (device), 12 and 23 (methods).

| Element of claim 1 | Planned design |
|---|---|
| "obtains a plurality of values after gradation conversion respectively based on a plurality of different gradation conversion characteristics for a target pixel" | **No such element**: one curve |
| "the weighting unit obtains an average brightness of neighboring pixels of the target pixel" | **No such element**: no neighborhood |
| a gain coefficient "based on a value of the target pixel and the converted value" | T2's ratio resembles it |

Claim 23 needs "obtaining brightness of a vicinity of the target pixel" and "a weighted average of
the obtained plurality of values": **no such element**. Claims 9 and 20 (dependent) correct
"chrominance data of the target pixel according to the gain coefficient", which T2 resembles. No
claim recites a slope.

### 3. US 8,593,480 B1: Does not read (status not checked)

Source: USPTO page images, all 13 claims read. Independent claims: 1 and 7 (methods).

| Element of claim 1 | Planned design |
|---|---|
| "receiving first information data for a reference display", with its black, white and mid-point levels | **No such element** |
| "accessing second information data for a target display" | **No such element** |
| a transfer function that "comprises three anchor points", determined from both displays' levels | **No such element** |
| "mapping the input image signal to the output image signal using the determined transfer function" | T1 |

Claim 7 needs "three luminance levels" of each display, with the same elements missing. Claims 2, 12
and 13 concern the slope of the curve itself. No claim recites saturation.

### 4. US 9,916,809 B2: Does not read (status not checked)

Source: USPTO page images, all 20 claims read. Independent claims: 1 (apparatus), 13 (method) and 17
(medium), with the same substance.

| Element of claim 13 | Planned design |
|---|---|
| "accessing first information data for a reference display", with its black, white and mid-point levels | **No such element** |
| "accessing second information data for a target display" | **No such element** |
| three anchor points "that are fixed with" both displays' levels | **No such element** |
| "a free parameter that does not affect the three anchor points" | No such element |
| "outputting the generated output image signal" | Yes |

Claims 2, 11, 14 and 18 concern the slope of the curve itself. No claim recites saturation.

### 5. US 10,255,879 B2: Does not read (status not checked)

Source: USPTO page images, all 14 claims read. One independent claim, 1 (method); claims 13 and 14
are an apparatus and a medium for it.

| Element of claim 1 | Planned design |
|---|---|
| "receiving first information data for input video data", with minimum, maximum and average luminance | **No such element**: no image analysis or metadata |
| "accessing second information data for a target display" | **No such element** |
| three anchor points determined from both | **No such element** |
| "mapping the input video data to the output image data using the determined transfer function" | T1, for a photo |

No claim recites saturation.

### 6. US 9,024,961 B2: Does not read (status not checked)

Source: USPTO page images, all 31 claims read. Independent claims: 1 (method) and 17 (apparatus).

| Element of claim 1 | Planned design |
|---|---|
| "obtaining target display metadata indicative of a capability of the target display" | **No such element** |
| "obtaining input video data metadata indicative of image characteristics" | **No such element** |
| "automatically determining initial values for parameters of a parameterized sigmoidal transfer function" from that metadata | **No such element**: the user draws the curve |
| "mapping the input video data to color-graded video data" | T1, for a photo |

Claim 17 needs "an initial parameter generator" that does the same: **no such element**. No claim
recites saturation; the description has the re-saturation formula from the log-log slope.

### 7. US 9,532,022 B2: Does not read (status not checked)

Source: USPTO page images, all 33 claims read. Independent claims: 1 (method) and 18 (apparatus).

| Element of claim 1 | Planned design |
|---|---|
| "obtaining target display metadata indicative of a capability of the target display" | **No such element** |
| "obtaining input video data metadata indicative of image characteristics" | **No such element** |
| "automatically determining initial values for parameters of a parameterized transfer function" from that metadata | **No such element** |
| a transfer function that "comprises a non-linear region in log-log space" | A user's curve usually has one |
| a manual control that adjusts a first parameter and "a second parameter by an amount proportional" | No such element described |

Claim 18 needs "an initial parameter generator" that does the same: **no such element**. No claim
recites saturation; the description has the same re-saturation formula as US 9,024,961.

### 12. US 11,989,855 B2: Does not read (status not checked)

Source: USPTO page images, all 20 claims read. Independent claims: 1 (method) and 11 (video coding
device), with the same substance.

| Element of claim 1 | Planned design |
|---|---|
| "generating a tone mapping function to reduce dynamic range of a first image" | T1 is drawn by the user, for any purpose |
| "determining that one or more of the plurality of chroma components are saturated in the second image" | **No such element** |
| "generating an adaptive function based on the one or more saturated chroma components" | **No such element** |
| "dynamic metadata" that includes "one or more saturation gain parameters" | **No such element** |
| "transmitting a message that comprises the dynamic metadata" | **No such element** |

Here "saturated" means a chroma value past its coded range (claims 4 and 5 use thresholds). No claim
recites a slope. The patent cites Mantiuk et al. 2009.

### 11. US 11,024,017 B2: Does not read (status not checked)

Source: USPTO page images, all 21 claims and the certificate of correction read. Independent claims:
1 (method), 12 (system) and 21 (medium), with the same substance.

| Element of claim 1 | Planned design |
|---|---|
| "performing a first tone mapping function on a first image to produce a second image", with "different dynamic ranges" | T1 is one curve; a change of dynamic range is not a stated aim |
| "detecting saturated areas of the second image and responsively applying a second tone mapping function", which "desaturates the saturated areas" | **No such element** |
| "determining overall luminance of the second image and applying a fine tuning filter" if areas are too dark | **No such element** |

No claim recites a slope.

### 14. US 9,613,407 B2: Does not read (status not checked)

Found while screening leads. Source: USPTO page images, all 25 claims read. Independent claims: 1 and
21 (methods); 24 and 25 are an apparatus and a medium for claim 21.

| Element of claim 1 | Planned design |
|---|---|
| "a first output image (112) in a perceptually-quantized (PQ) color space" | **No such element** (Oklab uses a cube root) |
| "in response to characteristics of a target display, applying a non-linear tone-mapping function" | T1 is a tone curve, but knows no display: **no such element** |
| "applying a detail preservation function" | **No such element** |
| "generating an intensity adjustment factor (CM) in response to a saturation metric (S)" | **No such element**: lightness does not depend on saturation |
| "generating a saturation adjustment factor (SM) in response to a function of the intensity component" | T3 resembles it |
| an output image that "has a different dynamic range than the input image" | Not a stated aim |

- Claim 21 has the same elements, without the detail preservation step.
- **Claim 19** (on claim 16, on claim 1) gives SM = (1 - dIm/dIo) x Wg, where dIm/dIo is "the slope"
  of the tone-mapping curve and Wg "a saturation gain factor". T3 resembles this step: both use the
  slope at the pixel's input level and a gain. The formulas differ. T3 is 1 + s (slope - 1), which
  grows with the slope and is 1 at slope 1; the claimed factor falls as the slope grows and is 0 at
  slope 1. Claim 19 also needs every element of claims 1 and 16.
- No claim recites a fade near black.
- Prior art before the priority date (2014-07-03): US 6,438,264 and Mantiuk et al. 2009. The front
  pages cite the 2009 paper and US 9,224,363, not US 6,438,264.

### 15. US 10,540,920 B2: Does not read (status not checked)

This is the grant of US 2016/0005349. Source: USPTO page images, all 21 claims read. One independent
claim, 1 (method); claims 20 and 21 are an apparatus and a medium for it.

| Element of claim 1 | Planned design |
|---|---|
| a first output image in "a perceptually-corrected IPT color space (IPT-PQ)" | **No such element** (Oklab) |
| a tone-mapped image "with a second dynamic range of a target display device" | **No such element** |
| "performing a detail preservation operation", with a filter | **No such element** |
| "a saturation adjustment operation on color (P, T) components", from the intensities before and after | T2 resembles it |
| "performing a color gamut mapping operation" | Not part of this edit |

Claims 17 and 18 scale the color components by a constant from those intensities, which T2 resembles.
No claim recites saturation from a slope. The patent cites Mantiuk et al. 2009, which predates its
priority date (2013-02-21).

### Leads screened out

Claims read in full from USPTO page images. None recites chroma or saturation scaled by a tone
curve's slope, or a saturation change faded out near black.

- **US 8,120,570 B2** (Sharp). Its one independent claim selects among tone curves for display
  backlight levels by image analysis. No saturation or chroma.
- **US 9,036,205 B2** (Canon, priority 2009-05-21). Claims 1 and 8 correct a lookup table's lattice
  points, with a "saturation emphasis" that "becomes smaller as the luminance corrected by" the
  curve "becomes larger", based on the corrected "color space boundary". The design has no such
  boundary, and the emphasis is strongest in the darks, not faded out there. Its parent,
  US 8,675,249, was not read.
- **US 8,842,913 B2** (Pixar, priority 2007-03-09). Claims 1, 5 and 9 need "an unilluminated color
  component of an illuminated entity" of a scene and a "power function of the saturation component".
  The design has neither. Its parent, US 8,396,290, was not read.
- **US 7,864,250 B2** (Canon, priority 2006-09-12). Claims 1 and 3 set one chroma gain per image from
  a "two-dimensional histogram" of luminance and chroma. The design analyzes no image.
- **US 10,313,687 B2** (Philips, priority 2014-10-10; published as US 2017/0223367, which this note
  first listed as Dolby's). Claims 1 to 4 (all independent) take a saturation gain from "a highest one
  of the linear color differences" of the pixel, and need two images whose dynamic ranges differ by
  at least a factor of two. The gain does not come from a tone curve.
- **US 10,937,135 B2** (Philips, priority 2016-03-14). Claims 1, 3, 6 and 7 are the same idea with
  "non-linear" color differences, with the set of gains sent as metadata.
- **US 9,699,482 B2** (Philips, priority 2013-02-21; both certificates of correction read). Claims 1
  and 6 are an encoder and a decoder for paired high and low dynamic range images. No claim recites
  saturation, though the description has a saturation multiplier that depends on luminance.
- **US 11,301,972 B2** (Dolby, priority 2017-03-03; found while screening). Claim 1 adjusts
  saturation by hue, from metadata with "saturation control values corresponding to respective
  different hues". No tone curve or slope.
- **US 9,584,786 B2** (Dolby; read while tracing US 2016/0005349, and a different application).
  Claim 1 blends graphics into video. No saturation.
- **US 6,972,793 B1** (Sony). Filed 1999-12-24 (PCT), adjustment 0 days, so its 20-year term ran to
  2019-12-24. Its claims compress brightness "without changing hue and saturation" and then change
  saturation to stay under a reference level; no slope.
- **US 8,958,658 B1** and its continuation **US 9,369,684 B2** (Apple, filed 2013-09-10). Every
  independent claim computes tone adjustments per image block from luminance distributions of the
  block and its neighbors. Slope appears only as a limit on the curve. No saturation.

## Search log

All on 2026-12-31. "Web" is a web search tool; it reports no total hit count.

| Database | Query | Date | Hits | Result |
|---|---|---|---|---|
| Web | Mantiuk Tomaszewska Heidrich 2009 "Color correction for tone mapping" saturation factor contrast compression formula | 12-31 | - | Paper |
| Web | patent saturation adjustment based on slope of tone curve chroma gain derivative of tone mapping curve | 12-31 | - | 7,327,404; 8,120,570; 9,532,022; SMPTE ST 2094-10 |
| Web | US7327404 color saturation adjusted based on local slope of tone scale function Eastman Kodak patent | 12-31 | - | 6,438,264 |
| Web | patent HDR to SDR conversion chroma adjustment factor derived from slope of tone mapping curve derivative saturation gain | 12-31 | - | 11,989,855; 11,024,017; EP 3121787; 12,354,249; ITU-R BT.2446 |
| Web | patent color saturation correction coefficient based on gradient of gamma correction curve luminance camera television chroma gain | 12-31 | - | 5,296,920; 4,831,434; 7,123,308; WO2020007166 |
| Web | patent tone curve applied to image adjust chroma according to local contrast "slope of the tone curve" saturation Apple OR Adobe OR Dolby | 12-31 | - | 11,158,032; 9,369,684; 7,715,050 |
| Web | "Perceptually preserving scene-referred contrasts and chromaticities" patent Apple saturation adjustment local contrast derivative tone curve | 12-31 | - | EP 3566203 (Dolby) |
| Web | US9532022 color grading apparatus Dolby "slope" tone curve saturation "log-log" resaturate claim | 12-31 | - | Dolby family |
| Web | EP patent "chroma" "derivative of the tone mapping" OR "slope of the tone mapping curve" colour correction claim Technicolor Philips HDR | 12-31 | - | Leads below |
| Web | patent image processing chroma gain according to inclination of gradation conversion curve saturation correction Nikon OR Canon OR Fujifilm OR Olympus | 12-31 | - | Leads below |
| Web | Samsung OR LG patent saturation compensation gain determined from slope of tone mapping curve at each gray level display apparatus color | 12-31 | - | Leads below |
| Web | Adobe Camera Raw tone curve "Refine Saturation" slider how it works patent | 12-31 | - | Product feature; no patent found |
| Web | Apple patent local tone mapping color saturation adjustment based on slope of tone curve chroma boost gain | 12-31 | - | Leads below |
| Web | video camera knee circuit color saturation correction according to slope of knee characteristic chroma gain patent Sony | 12-31 | - | Leads below |
| Web | patent "tone curve" "saturation" "derivative" color adjustment user-defined curve editing application preserve saturation Adobe inventor Chan | 12-31 | - | No new candidate read |
| Web | patent saturation enhancement factor proportional to contrast gain "slope of the luminance mapping function" colour image contrast enhancement chrominance | 12-31 | - | Leads below |
| Web | Dolby continuation patent "re-saturating" pixels "log-log slope" tone curve color grading claim saturation derivative Longhurst Atkins | 12-31 | - | Dolby family |
| Web | EP2686837 OR EP2686838 Dolby "method and apparatus for image data transformation" re-saturate pixels slope of the transfer function claims EP B1 | 12-31 | - | EP 2687005 |
| Web | US11989855 saturation control high dynamic range reconstruction InterDigital claims colour correction derivative of tone mapping curve | 12-31 | - | US 2021/0183028 |
| Web | Philips patent HDR luminance mapping saturation processing multiplicative factor depending on slope of luma mapping function chroma | 12-31 | - | Philips leads below |
| Web | patent tone curve with negative slope saturation inverts hue solarization chroma multiplied by derivative negative gain color image | 12-31 | - | 6,438,264; 7,830,548 (from its snippet, color toning; not read) |
| Web | patent saturation correction gradually reduced in dark areas near black when applying tone curve blend luminance-only correction low luminance chroma gain fade | 12-31 | - | 9,036,205; 8,842,913; 7,864,250 (snippets only) |
| USPTO PDF | Claims of the US candidates 1-13, first pass | 12-31 | - | Read, except 11,158,032 (request aborted three times) |
| USPTO PDF | Same, second pass, page images of every claim | 12-31 | 11 | All read, 11,158,032 included (after two more aborted requests) |
| USPTO PDF | Leads 8,120,570; 9,036,205; 8,842,913; 7,864,250; 10,313,687; 10,937,135; 6,972,793; 8,958,658; 9,369,684 | 12-31 | 9 | All claims read; screened out |
| Web | US 2017/0223367 and US 2013/0322753 granted numbers | 12-31 | - | None found; 10,313,687's front page shows it is the first one |
| Web | Atkins "Display management for high dynamic range video" US 2016/0005349 granted number | 12-31 | - | 9,613,407; 10,540,920 |
| USPTO PDF | 9,613,407; 10,540,920; 9,584,786; 11,301,972 | 12-31 | 4 | All claims read; the first two added as candidates 14 and 15 |
| USPTO PDF | 10,863,201 | 12-31 | 0 | Aborted on every request |
| USPTO PDF | 9,699,482 | 12-31 | 1 | First request aborted, then all claims read; screened out |
| USPTO PDF | 7,327,404 (MediaTek) | 12-31 | 1 | Claims concern phase-based hue and saturation tables, not tone curves; not a candidate |
| EPO publication server | EP 2687005 A1 and B1; EP 3566203 B1 | 12-31 | - | First through the fetch tool, in fragments; then the full English claims of both B1 texts, downloaded, which match the quotes used here |
| Google Patents (status) | US 7,327,404 (twice), 8,120,570, 9,532,022 (twice), 11,158,032 | 12-31 | 0 | Refused: redirect to `google.com/sorry` |
| Google Patents (status) | One fetch for each of candidates 1-13 | 12-31 | 0 | Refused: redirect to `google.com/sorry` |

Refused or failed: Google Patents (every fetch); Justia (403); freepatentsonline (403, every page
tried); uspto.report (403, three pages); USPTO PDF for 10,863,201 (aborted).

## Open uncertainties

- **Statuses.** Rows 8 and 9 were checked by a person on 2026-12-31; for row 9, not country by country. Before that: All 15 candidates need a person to check legal status, and for the EP patents, the
  countries where they are in force.
- **EP 3 566 203 claim 5 (T2) needs a person's judgment.** Is a curve the user draws an
  "optical-to-optical transfer function"? Is scaling Oklab L, a and b by one ratio the same step as
  applying a common ratio to L, M and S? Its status decides whether the questions matter.
- **EP claim wording.** Settled: the full English claims of both EP patents were read.
- **US 9,613,407 claim 19 (T3)** has a slope-based saturation factor. The verdict rests on the missing
  display, color space and intensity adjustment elements, not on the formula alone.
- **The search is not finished for any element.** Queries were still returning unread leads when it
  stopped. Citation lists (cited-by especially, for US 6,438,264) could not be opened, Espacenet was
  not searched directly, and Japanese, Korean and Chinese publications were not searched.
- **Unread leads**, seen only in search results, so whether they touch the design is unknown:
  - Tone curve and color (T3): US 10,863,201 (Philips, requests aborted); US 2013/0322753 (Apple
    application; no granted number found); US 12,354,249; US 11,182,882 / EP 3121787;
    US 2019/0132546; US 10,755,392; US 9,916,638; US 9,076,224; US 8,718,360; US 8,989,510;
    US 7,965,324; US 7,193,659; US 7,126,632; US 7,123,308; US 7,715,050; WO2004025966;
    WO2020007166; JP7515714B2.
  - Older camera and video processing, not dated here: US 4,831,434; US 4,812,902; DE3629403C2;
    US 5,296,920; US 5,357,279; US 5,729,299; US 5,982,926 / EP0723364B1; US 6,111,607;
    US 6,393,148; US 6,580,825; US 6,868,179.
  - Shadows and dark areas (T5): US 8,675,249 (Canon) and US 8,396,290 (Pixar), the parents of two
    screened-out leads, whose claims may be broader.
- **Families and applications.** Later Dolby continuations, other national counterparts and pending
  applications were not searched; a continuation could claim the slope step that the description
  shares. Family searches for the other candidates were not done either.
- **T4.** Negative multipliers and hue inversion got one query. The arithmetic of the Kodak formula
  can go negative, but no passage saying so was noted.
- **T5.** Fading a saturation adjustment out near black got one query.
- **Assignees.** Adobe, Apple, Samsung, Sony, Canon, Fujifilm, LG and Microsoft were covered only by
  the combined queries above.
- **SMPTE ST 2094-10** is said in a search result to note that tone mapping slope affects saturation
  ([standard](https://pub.smpte.org/latest/st2094-10/st2094-10-2021.pdf), **not read**); any patent
  declarations on it were not checked.
