# Wavelet sharpening designs

Research note, 2026-12-28, for [issue 27](https://github.com/cparo/cahun/issues/27). It describes each
candidate closely enough to prototype it. It decides nothing, and it does not cover patents
([issue 28](https://github.com/cparo/cahun/issues/28)). Methods are described from papers; no
implementation was read or copied.

How to read the claims:

- **[Name, place]** cites a source in [Sources](#sources).
- **[Measured]** is my own result from throwaway scripts on synthetic images. See
  [How the measurements were made](#how-the-measurements-were-made).
- **[Derived]** follows by arithmetic from the cited formulas.
- **[Unverified]** could not be checked. All of these are listed again under [Not verified](#not-verified).

## Short answer

| | À trous | Dyadic | Hexagonal, as published | Hexagonal, undecimated |
|---|---|---|---|---|
| Unchanged coefficients return the image | Yes, by construction | Yes, to rounding | No: 0.05% filter error, plus resampling loss | No: 0.05% filter error |
| Artifacts when coefficients change | Halos only | Halos only | Halos, plus patterns that move with the image | Halos only |
| Directions | None (isotropic) | Horizontal and vertical | Three, 60 degrees apart | Three, 60 degrees apart |
| Works directly on square pixels | Yes | Yes | No | No |
| Filter taps per pixel per scale | 10 | 46 | about 74 at the first scale | 296 |
| Numbers stored per pixel, 5 scales | 6, or 3 when streamed | 11 | about 1 | 16 |

1. **The published hexagonal transform is critically sampled**, and that makes it a poor fit for editing.
   Use it only without subsampling, at about 30 times the filtering cost of à trous.
2. **Being a wavelet method does not remove halos.** With a constant gain, à trous and dyadic sharpening
   are linear filters, and at equal sharpness their halos match those of an unsharp mask of similar reach
   [Measured]. Control of halos comes from the gain function.
3. **The paper's "adaptive gain" is not a photographic sharpener as published.** It removes fine texture
   below its threshold and scales itself to the largest coefficient in the image.
4. **Suggested prototype:** à trous, 5 scales, applied to Oklab, with a noise-scaled threshold and a limit
   on the detail added. Compare it with dyadic, which kept noise down best in one small test.

## The starting paper

Laine and others compare three transforms: dyadic, "φ-transform" (isotropic) and hexagonal [Laine, pp.
727-728]. Tests use mammograms cropped to 512 x 512 [Laine, pp. 730-731], with artificial features blended
into one of them.

Contrast improvement (processed contrast divided by original) with edge-based gain [Laine, Table II]:

| Feature | Unsharp mask | Dyadic | φ | Hexagonal |
|---|---|---|---|---|
| Minute microcalcification cluster | 1.805 | 2.951 | 3.823 | 2.773 |
| Microcalcification cluster | 1.463 | 4.499 | 3.123 | 4.445 |
| Spicular lesion | 1.565 | 3.531 | 3.186 | 3.548 |
| Circular calcification | 1.613 | 3.693 | 3.353 | 2.992 |
| Well-circumscribed mass | 1.051 | 1.950 | 1.386 | 2.349 |

No transform wins throughout. The score rewards contrast alone: it does not measure halos or noise, and the
strengths were not matched, so it does not show better sharpening at equal strength. The adaptive gain
results (Table IV) are compared with histogram equalization, not with unsharp mask. The authors report that
radiologists found no significant artifacts from edge-based gain [Laine, p. 731], and also call for artifacts
to be studied further [Laine, p. 733].

The φ-transform is defined by ideal frequency-domain formulas [Laine, p. 728]. À trous is the practical
isotropic counterpart, so the φ-transform is not a separate candidate here.

## Transform A: à trous

### Origin

"À trous" ("with holes") comes from Holschneider, Kronland-Martinet, Morlet and Tchamitchian [Holschneider]
and Dutilleux [Dutilleux]. I confirmed only their bibliographic records, not their text [Unverified].
Shensa's paper, which I read, defines the algorithm and says the original version was not decimated
[Shensa, p. 2465 and Definition 2.1]. Strictly, Shensa's definition needs a filter that leaves even samples
unchanged. The spline kernel below does not meet it [Derived]; the name is used loosely for any filter
spread out with zeros. The version used for images, with a spline kernel, is the "isotropic undecimated
wavelet transform" [Starck, section II-B].

### Version 1: differences of blurs

- Kernel `h = [1, 4, 6, 4, 1] / 16`, applied to rows, then columns [Starck, eq. 6].
- At scale `j = 0, 1, ...`, put `2^j - 1` zeros between taps: sample offsets are `0, ±2^j, ±2·2^j`.
- Analysis: `c[0] = image`; `c[j+1] = h_j * c[j]`; `w[j+1] = c[j] - c[j+1]` [Starck, eq. 9].
- Synthesis: `image = c[J] + sum of w[j]` [Starck, eq. 10].

Reconstruction is exact for any kernel and any border rule, since each `w` is a difference that is added
back [Derived].

### Version 2: smoother synthesis

Same `h`, but the detail is taken after blurring twice [Starck, eqs. 20-22]:

- Analysis: `c[j+1] = h_j * c[j]`; `w[j+1] = c[j] - h_j * c[j+1]`.
- Synthesis: `c[j] = h_j * c[j+1] + w[j+1]`.
- The equivalent one-dimensional detail filter is `[-1, -8, -28, -56, 186, -56, -28, -8, -1] / 256`.

Synthesis uses only positive filters. Starck and others report much less ringing than classical filters, in
tests of *thresholding* with *iterative* reconstruction [Starck, sections III-C and V]. For *sharpening* I
measured slightly larger halos than version 1 (table below), so that advantage should not be assumed here.

### Scales, borders and cost

- **Scales:** 5 is a reasonable start: detail sizes of roughly 1, 2, 4, 8 and 16 pixels. Sharpening uses
  the first three; the others serve local contrast and noise reduction. This is my suggestion, not a source's.
- **Reach:** an output pixel depends on input up to `2(2^J - 1)` pixels away for version 1 (62 at J = 5),
  and twice that for version 2 [Derived]. Tiles need that much overlap.
- **Borders:** mirror the image. Any rule reconstructs exactly; mirroring avoids a false edge.
- **Cost:** 2 passes of 5 taps per scale for version 1, 6 passes for version 2 [Derived].
- **Speed [Measured]:** version 1, 5 scales, soft-threshold gain, one channel of 6000 x 4000 pixels in 32-bit
  floats: 62 to 77 ms on one thread and 23 ms on eight (Apple M4 Pro, plain Rust, no hand-written SIMD). Three
  channels would be about 70 ms plus color conversion [Derived], so the 100 ms limit in
  `docs/architecture/constraints.md` is within reach on that machine, but not proven on slower ones.
- **Memory:** 96 MB per channel-plane at 24 megapixels. Version 1 can be streamed: hold the current blur, the
  next one and the output, plus a scratch plane. Version 2 must keep every `w`, because synthesis runs from
  coarse to fine [Derived].

## Transform B: dyadic (Mallat and Zhong)

### Filters

Taps from [Mallat, Table I]:

| n | H | G | K | L |
|---|---|---|---|---|
| -3 | | | 0.0078125 | 0.0078125 |
| -2 | | | 0.0546875 | 0.046875 |
| -1 | 0.125 | | 0.171875 | 0.1171875 |
| 0 | 0.375 | -2 | -0.171875 | 0.65625 |
| 1 | 0.375 | 2 | -0.0546875 | 0.1171875 |
| 2 | 0.125 | | -0.0078125 | 0.046875 |
| 3 | | | | 0.0078125 |

**Correction:** the paper prints K's second and fifth taps as ±0.054685. The defining equation
`|H|² + G·K = 1` [Mallat, eq. 96] gives 7/128 = 0.0546875. With that value it holds to rounding (6e-16); with
the printed one the error is 2e-5 [Measured].

### Algorithm

Spread the taps with `2^j - 1` zeros, as for à trous. `(A, B)` means filter rows with A and columns with B;
`H~` is H reversed; D is the identity [Mallat, Appendix D]:

- Analysis: `w1 = c * (G_j, D)`, `w2 = c * (D, G_j)`, `c' = c * (H_j, H_j)`.
- Synthesis: `c = w1 * (K_j, L_j) + w2 * (L_j, K_j) + c' * (H~_j, H~_j)`.

`w1` and `w2` are horizontal and vertical gradients of a blurred image. The paper divides them by a
per-scale factor (1.50, 1.12, 1.03, 1.01, 1.00) so that a step edge has equal height at each scale, and
multiplies it back in synthesis [Mallat, Table II]. This matters only when one threshold is shared by scales.

The transform is not subsampled, so it does not vary with image position. Laine and others use this
transform [Laine, p. 727]; their Figure 2 peaks at 4, which matches this G [Derived].

### Scales, borders and cost

- **Reconstruction:** error 1e-15 in 64-bit arithmetic over 5 scales [Measured].
- **Borders need care.** H and G have even lengths and are centered between pixels. Mallat and Zhong mirror
  the image once and treat it as periodic with twice the size [Mallat, section III-B and Appendix D]. That
  reconstructs exactly. Mirroring afresh in every pass does not: errors reached 0.46 on random data in 0 to 1,
  near the borders only [Measured]. For a prototype, pad once by the full reach (up to about 124 pixels at
  J = 5 [Derived]) and crop at the end.
- **Cost:** 12 taps per pixel per scale for analysis and 34 for synthesis [Derived], roughly 100 ms per
  channel on eight threads if scaled from the à trous timing (an estimate, not a measurement).
- **Memory:** two detail planes per scale, 11 planes at J = 5 [Derived].

## Transform C: hexagonal (Simoncelli and Adelson)

### Filters

The 1990 journal paper that Laine and others cite was not available. The same authors' book chapter from the
same period gives the same system and its filters [Simoncelli, sections 4.4-4.6 and appendix]. An earlier
kernel is in [Adelson, Table 3].

One low-pass filter F on a hexagonal lattice, with twelve-fold symmetry. Letters mark equal taps. Rows are
0.866 apart and columns 1 apart; the lower half mirrors the upper [Simoncelli, Table 4.2]:

```text
row 3:            f   e   ... (offsets ±0.5: f, ±1.5: e)
row 2:              d   c   f        (offsets 0: d, ±1: c, ±2: f)
row 1:            b   d   f          (offsets ±0.5: b, ±1.5: d, ±2.5: f)
row 0:          a   b   c   e        (offsets 0: a, ±1: b, ±2: c, ±3: e)
```

| Tap | 3-ring | 4-ring | 5-ring |
|---|---|---|---|
| a | 0.59290695 | 0.6066799 | 0.60879886 |
| b | 0.32242984 | 0.3162482 | 0.31689283 |
| c | -0.016686682 | -0.028019974 | -0.027267352 |
| d | -0.061579883 | -0.0016289932 | -0.012790751 |
| e | -0.0020203826 | -0.02741341 | -0.03874194 |
| f | -0.0038235565 | -0.038143888 | -0.02383056 |
| g | | -0.005958891 | 0.0008673751 |
| h | | 0.019682134 | 0.015554102 |
| i | | 0.016045252 | 0.0080001475 |
| j | | | -0.0009099232 |
| k | | | 0.0022140248 |
| l | | | -0.0010486352 |

Outer rings [Simoncelli, Table 4.2]: row 0 adds ±4: g, ±5: j; row 1 adds ±3.5: h, ±4.5: k; row 2 adds ±3: i,
±4: l; row 3 adds ±2.5: h, ±3.5: l; row 4 is 0: i, ±1: h, ±2: g, ±3: k; row 5 is ±0.5: l, ±1.5: k, ±2.5: j.

**Building the bank.** Index the lattice by integers `(u, v)`, at position `x = u + v/2`, `y = 0.866 v`. The
taps above are at `u = offset - v/2`. The three high-pass filters are F with alternating signs, shifted by one
sample [Simoncelli, eq. 4.20]. In these indices the pairs that cancel aliasing are [Measured]:

| Sign pattern | Shift (u, v) |
|---|---|
| `(-1)^u` | (-1, 1) |
| `(-1)^v` | (0, 1) |
| `(-1)^(u+v)` | (1, 0) |

Reversing all three shifts works equally well [Simoncelli, p. 174]. The 1987 kernel uses the same layout with
other letters: its c and d, and its e and f, are swapped, and its taps sum to 1 [Adelson, Table 3].

Synthesis filters are the analysis filters reversed. The taps sum to 2; keep one sample in four (even u and
v) per band, and repeat on the low-pass band.

### It is critically sampled

- The subsampling matrix is twice the identity, giving four sublattices and four bands [Simoncelli, pp.
  173-174]. Each band keeps a quarter of the samples: 4 x 1/4 = 1, so there are as many coefficients as
  lattice points [Derived]. The authors say the same of their orthogonal pyramids [Adelson, p. 57].
- Laine and others call their representations "overcomplete" and "redundant" [Laine, abstract and p. 726].
  Their Figure 1 shows subsampling by a matrix K for the general bank, without giving K. That is true of the
  dyadic transform only if K is the identity there. Their threshold formula sums over the full N x N image in
  every band [Laine, eq. 5], which suggests that they may have skipped subsampling. **The paper does not settle
  which was done for the hexagonal transform.** The transform it cites is critically sampled.
- They used filters with "small regions of support" and approximate reconstruction [Laine, p. 728], without
  naming the size. Their Figure 4 fits the 4-ring or 5-ring filters better than the 3-ring one [Measured, by
  comparing the plotted response].

**What that means.** In a critically sampled bank, subsampling mixes frequencies, and the mixing cancels
only if all bands return unchanged [Simoncelli, p. 174]. A gain breaks the cancellation. Losing translation
invariance is a known cause of artifacts when coefficients are modified [Starck, p. 297; Coifman, abstract],
and coarse decimated wavelets fail visibly in local contrast work [Hanika, Figure 3]. The inventors saw
"hexagonal artifacts" in compressed images [Adelson, p. 57].

Results with gain 1.8 on the first three scales [Measured]:

| Filter | Pattern on a flat field of 0.8, peak to peak, as published | Same, undecimated |
|---|---|---|
| 3-ring | 0.046 | 0 |
| 4-ring | 0.007 | 0 |
| 5-ring | 0.010 | 0 |
| 1987 kernel [Adelson, Table 3] | 0.006 | 0 |

A flat sky would therefore gain a faint regular texture. Moving the image by one pixel also changed the
sharpened result by up to 32% of the edge's height at an edge
(3-ring), against 0 for every undecimated transform.

### On square pixels

The published route: stretch the image vertically by 7/4 with sinc interpolation, zero every other pixel in a
checkerboard, transform, fill in the zeros by interpolation, and shrink by 4/7 [Simoncelli, p. 182].

- The result has 7/8 as many samples as the image [Derived], so it cannot hold everything. Diagonal detail
  above roughly three quarters of the finest frequency is lost: about 15% of the frequency plane. With ideal
  filters and *no* sharpening, a synthetic image with a natural-looking spectrum came back at 34 dB, with
  errors up to 0.10 of its range [Measured].
- The abstract of the 1990 paper says the filters may be applied to rectangularly sampled images [TR-119].
  Using `(u, v)` as pixel rows and columns avoids resampling, but skews the three directions and treats one
  diagonal as nearer than the other [Derived].
- Stretching both axes until the lattice is dense enough avoids the loss, at a higher cost [Derived].

### Undecimated hexagonal

Skip subsampling, spread the taps by `2^j` as in à trous, and halve every filter in analysis and synthesis.
Aliasing disappears, leaving only the small error of the filters themselves. This is my adaptation; I found no
source for it.

- **Filter error:** the bank's response is 0.9995 to 1.0003 (3-ring), 0.989 to 1.014 (4-ring), 0.987 to 1.004
  (5-ring) and 0.9987 to 1.0014 (1987) [Measured]. Reconstruction error over 5 scales with the 3-ring filter
  was 4e-4, about 30 steps of a 16-bit file.
- **Cost:** 8 filters of 37 taps (3-ring) that cannot be split into row and column passes: 296 taps per pixel
  per scale, less with symmetry, plus resampling both ways [Derived].
- **Borders:** none of the sources gives a border rule for the hexagonal lattice. Pad once and crop.

## Making "no change" exact

Any of these linear transforms can be run in residual form [Derived]:

`output = input + synthesis(f(w) - w)`, with zero for the low-pass band.

With all amounts at zero the output is bit-for-bit the input. With small amounts, filter error and resampling
loss affect only the *added* detail. For à trous version 1 this is just `input + sum of (f(w[j]) - w[j])`. It
suits Cahun's rule that processing keeps full precision, and it makes the hexagonal reconstruction error
unimportant, though not its aliasing.

## Gain functions

`y` is a coefficient, `f(y)` the changed one, `σ` a band's standard deviation, `s` the noise level in the band.

### Constant

`f(y) = g·y`. Linear, so sharpening equals a sum of unsharp masks with fixed blurs [Derived]. It amplifies
noise as much as texture.

Halos at equal sharpness: a disc of 0.8 on 0.2, softened by 0.8 pixels, with g set to steepen the edge 1.5
times [Measured]. Overshoot is a percentage of the edge's height; reach is how far changes above 1% extend.

| Method | Scale 1 only: overshoot, reach | Scales 1-3: overshoot, reach |
|---|---|---|
| À trous, version 1 | 11%, 3 px | 21%, 10 px |
| À trous, version 2 | 13%, 4 px | 23%, 14 px |
| Dyadic | 12%, 3 px | 22%, 12 px |
| Hexagonal, undecimated | 5%, 4 px | 18%, 11 px |
| Hexagonal, as published | 21%, whole image | 36%, whole image |
| Unsharp mask, radius 1 / 4 | 11%, 3 px (radius 1) | 20%, 9 px (radius 4) |

The hexagonal rows are favored: the disc was drawn directly on a lattice 15% denser than square pixels, with no
resampling. Farbman and others state the general point: multi-scale decompositions built on linear filters
"are known to produce halo artifacts near edges" [Farbman, p. 1].

### Edge-based

`f(y) = g·y` at multi-scale edges stronger than T, else `y`. T is half of σ, and g for a scale is the largest
T among scales divided by its own [Laine, p. 729]. Edges are local maxima:

- dyadic: the gradient's magnitude `sqrt(w1² + w2²)` is a maximum along its own direction, rounded to one of
  eight neighbors;
- isotropic: `|y|` is a maximum along any of four directions;
- hexagonal: a maximum along the band's own direction [Laine, pp. 729-730].

Findings: `f` jumps between neighboring pixels, since only the maxima are multiplied. At g = 3 overshoot rose
to 50-60%. Noise has maxima too, and half of σ is a low bar: flat noise grew 1.3 to 1.4 times at g = 1.6
[Measured]. The authors note that one threshold per band assumes that noise does not depend on brightness,
and that noise should be equalized first [Laine, p. 729]. Not recommended for photographs without a smoother mask.

### Adaptive gain

```text
f(y) = a·m·[ S(c(y/m - b)) - S(-c(y/m + b)) ]      S(t) = 1 / (1 + e^-t)
a    = 1 / [ S(c(1 - b)) - S(-c(1 + b)) ]          0 < b < 1,  m = largest |y| in the band
```

b sets the threshold and c the steepness; the paper plots b = 0.25, c = 40 [Laine, p. 730 and Figure 11].

- **Halos:** `f(m) = m`, so the strongest edges are not boosted, which limits halos at them. Edges of middle
  strength get the most: up to 2.96 times at 0.31 m for the plotted values [Measured].
- **Noise and texture:** for the plotted values everything below 0.22 m shrinks, and the slope at 0 is 0.004.
  Weak texture beside a strong edge fell to 6% of its strength [Measured]. That suits calcifications, not skin,
  fabric or foliage.
- **Small b does the reverse.** With b = 0.05, c = 40, the slope at 0 is 8.4: noise grew 9 times [Measured].
  A dead zone needs roughly `b·c` well above 2.
- **It depends on the whole image.** One bright speck changes `m`, and so the look everywhere. A preview,
  crop or tile gives another `m` than the export. A fixed or noise-based `m` avoids this.
- **No neutral setting.** No b and c give `f(y) = y`. Blend instead: `y + amount·(f(y) - y)`.

### Suggested: noise threshold with a limit

My own combination of soft thresholding with a limiter, not taken from a source:

```text
d    = sign(y)·max(|y| - k·s, 0)
f(y) = y + (g - 1)·d / (1 + |d| / limit)
```

Below `k·s` nothing changes; medium detail is boosted by up to g; the addition never exceeds `(g - 1)·limit`.
It is continuous, neutral at g = 1, and depends only on local values and settings. Hanika and others also
combine a soft threshold and a boost in one step, without the limit [Hanika, eqs. 9-10].

À trous version 1 on the disc with weak texture (amplitude 0.02) and noise (0.005) [Measured]:

| Gain function | Edge steepness | Overshoot, bright / dark | Texture | Flat noise |
|---|---|---|---|---|
| Constant, g = 1.6 | x1.49 | 21% / 18% | x1.60 | x1.60 |
| Edge-based, g = 1.6 | x1.16 | 17% / 15% | x1.48 | x1.42 |
| Adaptive, b = 0.25, c = 40 | x1.49 | 11% / 14% | x0.06 | x0.12 |
| Threshold 3 s, g = 1.6 | x1.44 | 19% / 16% | x1.22 | x1.00 |
| Threshold 3 s, g = 2.5, limit | x1.31 | 6.5% / 6.3% | x1.34 | x1.01 |

The limit trades some edge steepness for much smaller halos. With dyadic, the same function gave x1.15 and 6%.

### If halos are still too strong

Edge-avoiding à trous weights each blur tap by `exp(-difference²/σr)`, so blurs do not cross strong edges
[Hanika, eqs. 3-4]. It reduces halos, but a fixed σr risks reversed gradients at edges; the paper picks σr per
pixel to avoid both [Hanika, section 3.1 and Figure 4]. It costs more and cannot be split into row and column
passes exactly. **It is not among the designs in issue 28** and would need its own patent check.

## Luminance and color

The split is made once, the transform runs on each of three channels, and lightness and the two color channels
get separate settings.

| | CIELAB | Oklab | Linear luminance Y |
|---|---|---|---|
| Hue when only lightness changes | Blues drift to purple as chroma falls [CSS4, 9.1; Ottosson] | More even than CIELAB [Ottosson; CSS4, 9.2] | Chromaticity unchanged if RGB is multiplied by Y'/Y |
| Values below 0 | Defined: straight line near and below 0 | Defined: signed cube root, but infinite slope at 0 | Ratio fails at Y ≤ 0 |
| Values above 1 | Work | Work | Work |
| Change exposure, then sharpen, against the reverse | Differs in shadows | Identical | Identical |

- **CIELAB:** `f(t) = cbrt(t)` above 216/24389, else `(24389/27·t + 16)/116`; L = 116 f(Y) - 16,
  a = 500 (f(X) - f(Y)), b = 200 (f(Y) - f(Z)), relative to white [CSS4, sample code]. It is usually defined for
  a D50 white in that code, so linear sRGB needs a conversion from D65.
- **Oklab:** two matrices around a cube root, straight from linear sRGB with a D65 white. The author gives the
  matrices and code in the public domain, or under MIT [Ottosson]. Use the values from that page. The cube root
  must keep the sign. Invert the matrices in 64-bit: the published rounded inverse is off by 1e-6 [Measured].
- **Round trip** for linear values from -0.2 to 4: about 1e-14 in 64-bit for both, and 1e-5 for Oklab in
  32-bit [Measured]. The residual form avoids even that where no detail is added, if pixels whose lightness and
  color changes are zero are copied.
- **Hue shift:** lowering luminance by half with CIELAB's L moved hue by 0.9 degrees on average and 3.4 for
  blues, as judged by Oklab. CIELAB in turn sees 0.8 degrees in Oklab's result [Measured]. Neither is a neutral
  judge; the case for Oklab rests on its author's tests against independent hue data (error 0.49 against 0.69)
  [Ottosson].
- **Adding a luminance change equally to R, G and B** shifts color most: halving Y pushed 51% of random
  colors below 0, against 17-19% for the Lab-like spaces and none for the ratio [Measured].
- **Dark halos:** in linear light, sharpening an edge from 0.02 to 0.8 at g = 1.6 undershot to -0.13. Through a
  cube root it stayed positive (0.004), but the bright side reached 1.14 instead of 0.95 [Measured]. So limits
  belong in the cube-root space.
- **Color sharpening** can push saturated colors out of range and magnifies color noise. Default it to zero,
  and use the same limit.

**Suggestion:** Oklab. Alternative for lightness only: sharpen `cbrt(Y)` and multiply RGB by `(new/old)³`,
fading to an equal addition where Y is near or below 0. Do not limit the result to 0 to 1; the constraint
keeps such values until export.

## Noise reduction with the same decomposition

Shrink coefficients before boosting them, in the same pass:

- **Soft:** `sign(y)·max(|y| - T, 0)`. **Hard:** keep `y` where `|y| > T`, else 0.
- **Threshold per scale:** `T = k·s`, k about 2 to 3; or BayesShrink, `T = s² / sqrt(max(σ² - s², 0))`, which
  sets the band to zero when the root is zero [Chang, eq. 3.6 and following; Hanika, eq. 8].
- **Noise level:** `median(|y|) / 0.6745` in the finest band [Chang, eq. 3.6].

Standard deviation per scale of unit white noise, to carry `s` from one scale to the next [Measured]:

| Scale | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| À trous, version 1 | 0.892 | 0.200 | 0.086 | 0.040 | 0.020 |
| À trous, version 2 | 0.944 | 0.230 | 0.101 | 0.048 | 0.024 |
| Dyadic, each direction | 2.83 | 0.739 | 0.319 | 0.151 | 0.076 |
| Hexagonal, undecimated | 0.50 | 0.25 | 0.125 | 0.063 | 0.030 |

- **These assume independent noise in each pixel.** Demosaicing blends neighbors, so noise in Cahun's edit chain
  is correlated: measure each scale, or calibrate on noise passed through the real demosaicing.
- **Noise depends on brightness.** Sensor noise is well modeled by variance `a·x + b` for signal x [Foi,
  eq. 3]. After a cube root it changes again. Carry it through as `|slope| · sqrt(a·x + b)` and read x from
  the low-pass band [Derived]. A single threshold will over-smooth highlights or leave shadows noisy.
- **Which transform:** on the test disc with noise 0.03 (30.5 dB), the best results were 40.1 dB for dyadic
  (hard, k = 3), 38.4 dB for à trous version 1 and 37.7 dB for version 2 [Measured]. One synthetic image does not
  settle it.
- **Artifacts:** thresholding causes ringing at edges in any of these, less when not decimated [Coifman,
  abstract; Starck, section V-B]. Version 2 with plain synthesis did poorly on a photograph; it needed an
  iterative reconstruction, which repeats the transform many times [Starck, sections IV and V-A].
- **Color:** use a higher k and more scales for the two color channels, where noise shows as blotches. This is
  common practice, not something I sourced [Unverified].

## What to prototype

1. À trous version 1 in residual form, 5 scales, Oklab, noise threshold with limit. This is the baseline.
2. The same with dyadic. It costs about 4 times more; look for better diagonal lines and less noise.
3. Undecimated hexagonal only if direction proves to matter, given resampling and about 30 times the filtering.
4. Edge-avoiding à trous only if halos remain objectionable, and after a patent check.

Judge at equal edge steepness, on real X-E3 photos at 100%, including a sky, foliage, saturated blue against
white, and a high-ISO shadow. A preview at half size lacks scale 1, and its scale 1 is the photo's scale 2, so
settings must be tied to full-size pixels.

## Not verified

- The text of [Holschneider] and [Dutilleux]; only their records or citations were seen.
- The 1990 journal paper by Simoncelli and Adelson. The chapter and abstract were read instead, so whether its
  coefficients are identical is unknown.
- Whether Laine and others subsampled the hexagonal bands, and which filter size they used.
- Later work by Laine's group that may answer the questions on noise and artifacts ("Wavelets for contrast
  enhancement of digital mammography", 1995): the copies found refused automated access.
- The paper on edge-avoiding wavelets by Fattal (2009), known here only through [Hanika].
- How much color noise reduction is usual, and all speeds on hardware other than the one named.
- Everything marked [Measured] on real photographs: only synthetic images were used.

## How the measurements were made

Python with NumPy in 64-bit, on 256 x 256 periodic images, filters applied through the Fourier transform; one
Rust program for timing. Main scene: a disc of radius 40 pixels, 0.8 on 0.2, edge softened by a Gaussian of 0.8
pixels. Texture: a sine wave with a 6-pixel period. The limit was 0.05 times the band's noise factor above.
Edge steepness is the 99.9th percentile of the difference between neighboring pixels. Color tests used 100,000
random linear sRGB colors, with CIELAB computed relative to D65. The scripts were not kept.

## Sources

- **[Laine]** A. Laine, S. Schuler, J. Fan, W. Huda, "Mammographic Feature Enhancement by Multiscale Analysis",
  IEEE Transactions on Medical Imaging 13(4), December 1994, from p. 725.
- **[Mallat]** S. Mallat, S. Zhong, "Characterization of Signals from Multiscale Edges", IEEE Transactions on
  Pattern Analysis and Machine Intelligence 14(7), 1992, pp. 710-732.
  <https://www.di.ens.fr/~mallat/papiers/MallatEdgeCharact92.pdf>
- **[Simoncelli]** E. Simoncelli, E. Adelson, "Subband Transforms", chapter 4 of J. Woods (ed.), *Subband Image
  Coding*, 1990. <https://www.cns.nyu.edu/pub/eero/simoncelli90.pdf>
- **[TR-119]** Abstract of E. Simoncelli, E. Adelson, "Non-separable Extensions of Quadrature Mirror Filters to
  Multiple Dimensions", Proceedings of the IEEE 78(4), 1990, pp. 652-664.
  <https://vismod.media.mit.edu/tech-reports/TR-119-ABSTRACT.html>
- **[Adelson]** E. Adelson, E. Simoncelli, R. Hingorani, "Orthogonal Pyramid Transforms for Image Coding", SPIE
  845, 1987, pp. 50-58. <https://www.cns.nyu.edu/pub/eero/adelson87.pdf>
- **[Holschneider]** M. Holschneider, R. Kronland-Martinet, J. Morlet, P. Tchamitchian, "A Real-Time Algorithm for
  Signal Analysis with the Help of the Wavelet Transform", 1989, pp. 286-297.
  <https://doi.org/10.1007/978-3-642-97177-8_28>
- **[Dutilleux]** P. Dutilleux, "An Implementation of the 'algorithme à trous' to Compute the Wavelet Transform",
  same volume, from p. 298.
- **[Shensa]** M. Shensa, "The Discrete Wavelet Transform: Wedding the À Trous and Mallat Algorithms", IEEE
  Transactions on Signal Processing 40(10), 1992, pp. 2464-2482. <https://zenodo.org/record/1262688>
- **[Starck]** J.-L. Starck, J. Fadili, F. Murtagh, "The Undecimated Wavelet Decomposition and its
  Reconstruction", IEEE Transactions on Image Processing 16(2), 2007, pp. 297-309.
  <https://fadili.users.greyc.fr/Pub/bibtex/manuscript/manuscrit335.pdf>
- **[Coifman]** R. Coifman, D. Donoho, "Translation-Invariant De-Noising", 1995.
  <https://web.stanford.edu/dept/statistics/cgi-bin/donoho/wp-content/uploads/2018/08/TIDeNoise.pdf>
- **[Chang]** S. G. Chang, UC Berkeley memorandum M99/57, 1999, chapter 3; the later journal version is Chang, Yu
  and Vetterli, IEEE Transactions on Image Processing 9(9), 2000.
  <https://www2.eecs.berkeley.edu/Pubs/TechRpts/1999/ERL-99-57.pdf>
- **[Farbman]** Z. Farbman, R. Fattal, D. Lischinski, R. Szeliski, "Edge-Preserving Decompositions for Multi-Scale
  Tone and Detail Manipulation", 2008. <https://www.cs.huji.ac.il/~danix/epd/epd.pdf>
- **[Hanika]** J. Hanika, H. Dammertz, H. Lensch, "Edge-Optimized À-Trous Wavelets for Local Contrast Enhancement
  with Robust Denoising", Computer Graphics Forum 30(7), 2011. Only the paper was used.
  <https://www.darktable.org/2011/11/darktable-and-research/hdl11_paper.pdf>
- **[Foi]** A. Foi, M. Trimeche, V. Katkovnik, K. Egiazarian, "Practical Poissonian-Gaussian Noise Modeling and
  Fitting for Single-Image Raw-Data", IEEE Transactions on Image Processing, 2007 final manuscript.
  <https://webpages.tuni.fi/foi/papers/Foi-PoissonianGaussianClippedRaw-2007-IEEE_TIP.pdf>
- **[Ottosson]** B. Ottosson, "A perceptual color space for image processing", 2020.
  <https://bottosson.github.io/posts/oklab/>
- **[CSS4]** W3C, CSS Color Module Level 4. <https://www.w3.org/TR/css-color-4/>
