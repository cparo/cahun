# How dcraw demosaics X-Trans files

Research note, 2027-01-01. It describes Frank Markesteijn's algorithm as published in dcraw, in words and
arithmetic. An agent read the source and wrote it, and Cahun's code was written from it by another agent that did not read the
source ([ADR-0114](../adrs/0114-markesteijn-s-algorithm-matches-dcraw-except-for.md)). It completes E4 to E8 of the
[patent research](x-trans-demosaicing-patents.md).

One slip in the reader's text is corrected here: on the cross line, the pixels at 3 have the opposite color, not that of the
center. Section 3 and the sensor's pattern both show it.

## What was read

- Main source: dcraw 9.28, file revision 1.478 (1 June 2018), from dechifro.org over verified HTTPS
  (the `www` name has a certificate mismatch, so the bare domain was used).
  SHA-256 d18d9e43a096eea04eee2148e53068f8fa45ce95395d97128b1aa37b477eab43.
- History: every revision from 1.455, which first had the algorithm, to 1.478, rebuilt from the official
  RCS archive. The algorithm's text is identical from 1.472 to 1.478.
- **The "zipper" change is revision 1.468 (30 January 2015, version 9.23), not 1.477.** 1.477 contains it
  but did not alter the algorithm.
- Cross-check: LibRaw master, last change to its X-Trans file 4d9bd21a (4 November 2026). Same method,
  apart from the differences given under 5 and 12.
- "Read" means read directly. "Inferred" means worked out from what was read. Nothing was run. The
  positions below were checked by tabulating offsets over a standard 6x6 X-Trans layout.

## Terms used here

- *Solitary green*: a green pixel not in a 2x2 green block. They lie on a grid of spacing 3 in rows and
  columns. Every red or blue pixel touches exactly one, at distance 1 along a row or a column.
- For a red or blue pixel, its *solitary line* is the row or column through that solitary green, and its
  *cross line* is the perpendicular one.
  - On the solitary line: green at 1 on the solitary side, the same color as the center at 2 on that side;
    on the other side, the opposite color (blue for red, red for blue) at 1, green at 2.
  - On the cross line: green at 1 and at 2 on both sides, the opposite color at 3 on both sides.
- *Candidate*: one direction's full-color image. There are four: row, column, main diagonal, other
  diagonal. G, R, B are values in the candidate under discussion; measured values are never changed.

## 1. First green estimate at red and blue pixels (read; same in both modes)

Weights are in 256ths and each estimate's weights sum to 256.

- **Cross line** (greens on both sides): greens at distance 1, 174 each; greens at distance 2, minus 46
  each. That is 348 - 92 = 256. No red or blue sample is used.
- **Solitary line** (green close on one side only): green at 1 on the solitary side, 223; green at 2 on the
  other side, 33; plus 92 times (center sample minus the same-color sample at 2 on the solitary side, just
  beyond the solitary green).
- **Each diagonal**: green one diagonal step away on the side *away from* the solitary green, 164; green
  two diagonal steps away on the opposite side, 92; plus 33 times (twice the center sample, minus the
  same-color samples three diagonal steps away at both ends).

Which of row and column is the cross line depends on the pixel: red and blue pixels in a row that holds
solitary greens have the row as solitary line; the others have the column. Each result goes to the
candidate of its real direction.

The diagonals are true diagonals (equal row and column steps). The hexagon matters only for the limit in 2.

## 2. Limit on green

**Range (read).** The smallest and largest of six *measured* greens, which form a hexagon:
- two at distance 1 on the cross line,
- one at 1 on the solitary line (the solitary green) and one at 2 on its other side,
- the two diagonal neighbors (one step) on the side away from the solitary green.

Adjacent red/blue pairs (one red, one blue) have the same six greens, so the same range (checked by
tabulation).

**When (read).** It is applied to every green estimate: all four directions of the first estimate, and each
recalculation in later passes. The range always comes from the measured greens and is never recomputed.

**The 2015 change (read, by comparing revisions).** It did not touch the green limit. It altered only the
step "red at blue, blue at red" (question 3):
- Before, every candidate used the solitary line. After, one of the four may use the cross line at
  distance 3 instead, by the comparison in 3.
- The margin left undone at each tile's edge in that step went from 1 pixel to 3, to make room.

Revision 1.472 (February 2015) was separate: border averaging moved from before the method to after it, and
its width went from 6 to 8.

## 3. Red at blue, blue at red (read; same in every pass and both modes)

Always a color-difference interpolation along one line, through two pixels at equal distance: the missing
color is the center's G, plus half the sum over the two ends of (missing color minus G).

Two lines are possible, never a diagonal:
- **Solitary line, distance 1**: one end is the solitary green, whose red and blue were just interpolated
  (question 4); the other measured the missing color.
- **Cross line, distance 3**: both ends measured the missing color.

By candidate:
- Both diagonal candidates: always the solitary line.
- The row or column candidate that runs *along* the solitary line: always the solitary line.
- The row or column candidate that runs *along the cross line*: a choice. Take the sum of absolute
  differences between the center's G and the G of the two ends, once for each line, in that candidate. The
  solitary line is used if its sum is strictly less than twice the cross line's sum; otherwise, ties
  included, the cross line is used.

## 4. Red and blue at solitary greens (read; same in every pass and both modes)

Around a solitary green, the two row neighbors at distance 1 share one color and the two at distance 2 are
both the other color. The column is the reverse: the other color at 1, the first at 2. So each of the two
lines gives both red and blue.

For one line, each missing color is the center's measured green plus half the sum, over the two ends, of
(measured color minus the candidate's G there), at distance 1 for one color and 2 for the other.

- **Row candidate**: row line only. **Column candidate**: column line only. No comparison.
- **Each diagonal candidate**: the diagonal neighbors are green, so no diagonal is used. Both the row and the
  column line are evaluated with that diagonal candidate's greens, and the smoother one is kept for red and
  blue together. A line's roughness is the sum, over its two distances, of two squares:
  - the difference between the two ends of (G minus the measured color);
  - the second difference of green, twice the center minus the two ends.

  The smaller roughness wins; on an exact tie the column line is used.

## 5. Red and blue at greens in 2x2 blocks (read; positions checked by tabulation)

Both colors are interpolated as differences from G, from the same two pixels, which by now have all three
colors (measured or interpolated in that candidate).

- **Row and column candidates**: on that line there is a red or blue pixel at 1 on one side (outside the
  block), the other block green at 1 on the other, and beyond it a red or blue pixel at 2. The pixels at 1
  and 2 are used, with weights 2/3 and 1/3.
- **Diagonal candidates**: depends on the pixel's place in the block.
  - On the diagonal that runs through the block: both ends are solitary greens, one at 1 diagonal step
    outside the block, one at 2 steps on the other side, past the block's opposite corner. Weights 2/3, 1/3.
  - On the other diagonal: the two pixels one diagonal step away are red or blue (one each). Weights 1/2,
    1/2.

**Mode difference (read).** In dcraw's *one-pass* mode, this step covers only the row and column
candidates. The diagonal candidates keep their unfilled red and blue at block greens, which is zero
(inferred from how the image is set up). Since that gives them very large derivatives there, they would
rarely be selected near blocks (inferred). Every dcraw revision does this; it looks like an oversight.
LibRaw does all four candidates in both modes. In three-pass mode both programs do all four in every pass.

## 6. Later passes (read)

- One-pass mode: first green estimate, then steps 4, 3, 5 in that order. Four candidates.
- Three-pass mode:
  - Pass 1 as above. Its four candidates are kept unchanged to the end.
  - A copy of them is refined in place by passes 2 and 3; each recalculates green, then repeats steps
    4, 3, 5 in full, with the choices in 3 and 4 made afresh.
  - The eight at the end are the four after pass 1 and the same four after pass 3. Pass 2's results are
    not kept separately.

**Green recalculation** at a red or blue pixel: three of the four candidates, namely both diagonals and the
one along the solitary line. The candidate along the cross line is *not* recalculated and keeps its first
green estimate; only its red and blue are redone.

The new G is the center's measured color, plus 2/3 of (green minus that color) at the nearer pixel, plus 1/3
of the same difference at the farther one. Both are measured greens, with red or blue interpolated in the
previous pass:
- along the solitary line: the solitary green at 1, and the green at 2 on the other side;
- along a diagonal: the green at 1 step away from the solitary side, and the green at 2 steps on the
  opposite side (the same two greens as in the first estimate).

The same-color samples farther away are no longer used. The result is limited as in 2.

## 7. Color space for homogeneity (read)

CIELAB, D65, from white-balanced camera values on a 0 to 65535 scale:
- camera color is taken to linear sRGB by the camera's matrix, then to XYZ by the sRGB primaries, each of
  X, Y, Z divided by the white point (0.950456, 1, 1.088754). The matrix is normalized so that balanced
  camera white becomes white;
- each is rounded to an integer, clipped to 0 to 65535, and divided by 65535;
- the usual function: cube root above 0.008856, otherwise 7.787 x + 16/116;
- L = 116 f(Y) - 16, a = 500 (f(X) - f(Y)), b = 200 (f(Y) - f(Z)), each multiplied by 64 and truncated to a
  16-bit integer.

The factor 64 only sets the precision of that rounding: the later test is a ratio, so it cancels
(inferred). What matters is that the data's white is 1 before the cube root (inferred).

## 8. Derivative (read)

A **second difference**: twice the center minus the two neighbors one step away, along the candidate's own
direction: one column, one row, or one diagonal step. Diagonals get no allowance for their longer step. The
four refined candidates use the same steps as their originals.

With dL, da, db for the second differences of L, a and b, the derivative is the sum of three squares, with no
square root:

    dL^2 + (da + (500/232) dL)^2 + (db - (500/580) dL)^2

The coefficients are about 2.155 and 0.862; the lightness terms are truncated to integers. Inferred meaning:
they are half of 500/116 and half of 200/116, so the last two terms are 500 times the second difference of
(f(X) - f(Y)/2) and 200 times that of (f(Y)/2 - f(Z)).

## 9. Threshold (read)

- At each pixel: 8 times the smallest derivative at *that pixel* over all candidates (four, or eight in
  three-pass mode).
- For each candidate, count the pixels of the 3x3 window whose derivative in that candidate is at or below
  the center pixel's threshold. Equality counts. The center is included, so the count is 0 to 9.

E7 says "below"; the source says "at or below". It matters where the smallest derivative is exactly 0, as in
flat or clipped areas: the threshold is then 0 and only zero derivatives count (inferred).

## 10. 5x5 sum and selection (read)

- Sum each candidate's counts over the 5x5 window, center included: 0 to 225.
- **Pairing, three-pass mode only**: each pass-1 candidate is compared with the refined one of the same
  direction, and the one with the smaller sum has its sum set to 0. On a tie both stay. One-pass mode has
  no pairing. E8 does not mention this.
- Let M be the largest sum after that. The cut-off is M minus the whole part of M/8.
- Every candidate whose sum is at or above the cut-off contributes equally; the output is their plain mean
  per color, truncated to an integer.
- If all sums were 0, all candidates would be averaged (inferred).

## 11. Borders (read)

- The outermost **8 pixels** on each side are filled by averaging, after the main method.
- Each missing color is the plain, unweighted mean of the measured samples of that color in the 3x3 window,
  cut at the image edge, truncated to an integer. The measured color is kept.
- This differs from E3, which is 5x5 and weighted by distance.
- Every 3x3, 2x3 and 3x2 window of the layout has all three colors (tabulated). Only a 2x2 window at an image
  corner that falls on a green block lacks red and blue; the source then leaves what was there.

## 12. Other points that change the result

- **Input range (read).** Black is subtracted, values are white balanced and scaled to 0 to 65535, and
  *clipped* to that range before interpolation. By default the multipliers are set so that the smallest is 1,
  so all channels clip at a common white. E2 says no clipping.
- **Integer arithmetic (read).** All candidates are 16-bit integers. The first green is rounded down; the
  other divisions truncate toward zero.
- **Clipping of red and blue (read).** Each interpolated red or blue, in every step and pass, is clipped to 0
  to 65535.
- **Order in each pass (read).** Solitary greens, then opposite colors, then blocks. Each depends on the one
  before.
- **Measured values are kept exactly (inferred)**: no step changes them in any candidate, so the average
  returns them.
- **Tiles (read).** 512 x 512 tiles, overlapping by 16; each supplies output from 8 pixels inside its edge.
  They start 3 pixels in from the image edge. Inside a tile, margins are not widened from pass to pass.
- **Effect of tiles (inferred).** In three passes, unfilled values at a tile's edge can spread inward, perhaps
  past 8 pixels, so small differences along tile seams are possible. dcraw also writes output into the image
  that later tiles read, so the overlap holds some finished values; LibRaw writes to a separate image.
- **Near the image border (inferred).** Homogeneity counts are zero for the outermost line of the 5x5 window
  of the first output pixels inside the 8-pixel border. This is alike for all candidates.
- **False color (read).** No median filter is part of the method; dcraw has a separate, optional one
  afterwards.
- **Where the source is more specific than E1 to E8**: E5 reads as if each direction interpolated red and
  blue along itself. That holds for the row and column candidates only in part, and for the diagonal ones only
  at 2x2 block greens (see 3 and 4).

## Not settled

- Whether tile-edge values actually reach output pixels in three-pass mode, and by how much. It was not
  worked through or run.
- Whether leaving out the diagonals at block greens in dcraw's one-pass mode was intended. No comment or log
  entry in the source explains it.
- How far extreme second differences could overflow the source's integer squares. It looks possible for very
  saturated, abrupt changes only.

## Earlier wording of E4 to E8

The claim analysis in the [patent research](x-trans-demosaicing-patents.md#claim-analysis) was made on this text:

- **E4. Directional green estimates.** At each red or blue pixel, green is estimated separately
  along several directions (horizontal, vertical and two diagonals) from nearby green samples in
  that direction, plus a correction from the second difference of the same-color (red or blue)
  samples along it. Each estimate is limited to the range of the surrounding green samples.
- **E5. Red and blue from color differences.** For each direction, missing red and blue values are
  found by interpolating the differences red minus green and blue minus green, then adding green
  back.
- **E6. Optional refinement.** One or more further passes recompute green from the red and blue
  estimates of the previous pass, then repeat E5.
- **E7. Homogeneity.** Each direction's full-color candidate is converted to CIELAB, as published (the
  claim analysis was made for a YPbPr-like space; no verdict turned on the choice). A local derivative
  along its direction is computed, and for each pixel the number of neighbors in a 3x3 window whose
  derivative is below a threshold of 8 times the smallest derivative over all directions is counted,
  then summed over a 5x5 window.
- **E8. Selection.** The output pixel is the average of the candidates from the directions whose
  homogeneity is at least 7/8 of the maximum.

## What this changes for the claim analysis

Noted while the code was written. The claims of rows 3, 7 and 43 were then read again, on 2027-01-01, against this description.
**Their verdicts did not change**, but their reasons did: see [Patent status of X-Trans demosaicing](x-trans-demosaicing-patents.md).
Row 44 was not read again. What was noted:

- **Row 3 (US 9,288,454, "Does not read").** Its table says that the design never determines a direction before interpolating,
  and compares no absolute differences. The method does both in part: section 3 chooses between two lines by sums of absolute
  differences of green, and section 4 chooses between the row and the column by their roughness. Both use estimated as
  well as measured greens, compare two lines and not four, and decide only where red and blue come from.
- **Row 43 (US 8,340,407, "Unclear").** The interpolation regions were taken to lie along each direction's own line, at most 3 pixels
  away. In fact the diagonals also take red and blue from the row or column, and later passes depend on
  pixels much further away. The pairing in section 10 drops a candidate by comparing two sums, before the rest are
  averaged. The patent's questions are about exactly these regions and comparisons.
- **Row 44 (US 10,878,533, "Unclear").** The limit on green is as the analysis assumed: the smallest and largest of the
  surrounding greens, used separately. New is only that it is applied again in later passes.
- **Row 7 (US 9,363,493, "Does not read").** Its argument describes color differences along one direction's line. For
  the diagonals they run along a row or a column instead.
