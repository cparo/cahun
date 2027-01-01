# Editing

## Sensor stage

`editor_core` must turn sensor values into an RGB image in a sensor stage that comes before the edit
chain. Its steps, such as fixing hot pixels, sensor denoising and white balance, run in a fixed order
that ends in demosaicing and turning the photo upright. The user can adjust their settings at any time but
not reorder them. One method may do the work of several steps.

The stage applies the black level, the [hot pixel fix](#hot-pixels), [noise reduction](#noise-reduction), white balance and
demosaicing in that order, without limiting any value. Then these steps follow in order: limiting each camera color to the
lowest level at which any of them is full after white balance, converting to linear RGB, brightening by the
dynamic range push the file records, converting to the [working color space](#working-color-space), and turning the photo
upright ([Orientation](compose.md#orientation)). Values outside 0 to 1 are kept until export
([ADR-0035](../adrs/0035-the-first-image-is-linear-srgb-with-limited.md),
[ADR-0046](../adrs/0046-white-balance-is-a-temperature-and-a-tint-that.md),
[ADR-0044](../adrs/0044-a-photo-opens-with-a-visible-tone-curve-and-the.md),
[ADR-0069](../adrs/0069-white-balance-is-previewed-by-re-tinting-and-noise.md)).

- The dynamic range push is calibration. It must be applied to every photo, and must not show in the exposure
  setting.
- The exposure compensation a file records must be kept as metadata, and must not affect processing.

Only the sensor stage may depend on the sensor's color filter layout.

X-Trans files must be demosaiced with Markesteijn's algorithm as published, with a distance-weighted
average of same-color pixels in the outer 8 pixels on each side only. A departure from the published algorithm
must be recorded in an ADR.

- It must run with three passes, for previews and exports alike.
- It must follow the [description of the published method](../research/x-trans-demosaicing-method.md), with only the
  differences in precision, limits, borders and blocks that ADR-0114 lists.
- The image must be made in blocks that each depend only on the sensor values up to a fixed distance around
  them. The result must not depend on how it is divided.
- A sensor with another layout gets the average for the whole image.

([ADR-0030](../adrs/0030-x-trans-files-are-demosaiced-with-markesteijn-s.md),
[ADR-0105](../adrs/0105-markesteijn-s-algorithm-runs-with-three-passes.md),
[ADR-0114](../adrs/0114-markesteijn-s-algorithm-matches-dcraw-except-for.md)).

([ADR-0027](../adrs/0027-processing-has-a-fixed-sensor-stage-before-the.md))

## White balance

White balance must be a setting of the sensor stage, as a temperature from 2000 to 15,000 K and a tint from -100
(green) to +100 (magenta).

- The default is "as shot": the levels the camera recorded, used exactly. The window must show them as a temperature
  and a tint, even outside the range above.
- A preset must hold "as shot" unless the user set numbers.
- The window must offer a picker that averages a small area and sets the temperature and tint that make it neutral.
  Only the numbers may be stored, never the place.
- One step of tint must be 1/3000 in CIE 1960 uv, measured from the blackbody curve at right angles to it. A positive tint
  must stand for greener light, and so shift the picture toward magenta.
- The blackbody curve must be Krystek's formula. Temperatures shown must stop at 1000 and 40,000 K.
- Levels must come from the temperature and tint through the camera's color matrix. No level may be more than 100 times
  another, which limits only tints greener than any light.
- When only one of the two is set, the temperature must be 5500 K, or the tint 0.

([ADR-0046](../adrs/0046-white-balance-is-a-temperature-and-a-tint-that.md),
[ADR-0104](../adrs/0104-one-step-of-tint-is-1-3000-in-cie-1960-uv.md),
[ADR-0117](../adrs/0117-a-light-s-temperature-and-tint-follow-krystek-s.md))

## Hot pixels

The sensor stage must find and replace hot pixels, which read far too bright whatever the light, right after the black
level and before noise reduction.

- A pixel must first pass a check that protects detail: no pixel of another color touching its side may also be raised above
  its own color nearby. A pixel that fails it must never be tested for being hot.
- A pixel that passes is hot when it is far brighter than every pixel of its own color within 2 pixels, compared with the
  noise expected at the brightest of them. That noise must never be taken from the pixel being tested.
- "Far brighter" means above 1.5 times the brightest of them plus 6 times the noise. A touching pixel is raised when it is above the
  median of its color nearby by more than 15% of what the pixel being checked is above its own.
- The noise must be measured as for [noise reduction](#noise-reduction), once for both steps, from the values before this one.
  One rule, one noise curve and one window must serve all colors, with no stored pattern of places for each color.
- When the noise cannot be measured, the step must be skipped and the image still made. The command line must print a
  warning, and the window must show a note beside the switch. One warning must cover both steps when noise reduction is skipped too, also
  when neither covers the photo's layout.
- Hot pixels must be found from the photo alone, with no stored list of positions and no lens-cap frame.
- A hot pixel must take the median of the other pixels of its own color within 2 pixels, never a value from a gradient. No other
  value may change.
- Every pixel must be judged and replaced from the values before this step, never from values it has already changed.
- Its only setting is a switch, "Fix hot pixels", which is on by default. Off must leave the values exactly as they were.
- It covers the X-Trans layout only. Dead pixels are not looked for.

([ADR-0091](../adrs/0091-hot-pixels-are-found-in-each-photo-and-fixed.md),
[ADR-0101](../adrs/0101-noise-reduction-stays-approved-with-noise-measured.md),
[ADR-0102](../adrs/0102-cahun-may-include-the-hot-pixel-fix-with-the.md),
[ADR-0118](../adrs/0118-a-hot-pixel-is-above-1-5-times-its-brightest.md),
[ADR-0119](../adrs/0119-both-steps-that-compare-with-the-noise-share-one.md))

## Noise reduction

Noise reduction must be a step of the sensor stage that takes sensor values and gives sensor values, before
demosaicing. It must not be an edit in the edit chain.

- Each value must become a weighted average of the values of its own color within 5 pixels. The weight must
  fall with distance, and with the difference from the center value compared with the noise there. It must fade
  smoothly with that difference, and no set difference, nor rounding, may cut it to 0.
- The noise level must follow brightness, as variance = a × signal + b, with a and b measured from the photo. The
  signal is the center pixel's own value, or 0 if that is negative. It must not be an average of nearby pixels.
- The noise must be measured from the spread of values around the mean of each 2x2 block of green pixels, in the photo's
  smoothest areas. It must not be measured from differences between pixels, or taken from ISO or gain.
- Brightnesses with only detail must count little in the measurement. When only one brightness can be measured, and it is not
  nearly black, the noise counts as not measured.
- When the noise cannot be measured, the step must be skipped and the image still made. The command line must print a
  warning, and the window must show a note beside the amount.
- It must read only the values the [hot pixel fix](#hot-pixels) gives, never values it has already changed.
- Its only setting is the amount, from 0 to 1, which scales the noise level. At 1, differences are compared with
  2.5 times the noise.
- The amount is 0 unless the user or a preset sets another. An amount of 0 must leave those
  values exactly as they were.
- It covers the X-Trans layout only.

([ADR-0039](../adrs/0039-noise-reduction-is-a-sensor-stage-step-with-one.md),
[ADR-0041](../adrs/0041-noise-reduction-averages-nearby-sensor-values-of.md),
[ADR-0042](../adrs/0042-cahun-may-include-same-color-noise-reduction-with.md),
[ADR-0101](../adrs/0101-noise-reduction-stays-approved-with-noise-measured.md),
[ADR-0116](../adrs/0116-noise-is-measured-with-a-correction-for-chance-and.md))

## Edit chain

`editor_core` must represent the rest of the editing as an ordered chain of edits applied to the sensor
stage's image. Order matters: the same edits in another order may give another result.

- Every edit can be adjusted, reordered or removed at any time, and the rendered output must follow.
- A run of consecutive uses of one retouching tool may form a single edit holding a list of actions. The
  list is ordered when the actions depend on each other's results, and may be unordered when they do not.
- An edit the user adds must go at the end of the chain, whatever its kind ([ADR-0047](../adrs/0047-a-photo-opens-with-exposure-and-then-a-tone-curve.md)).
- Rendered output along the chain may be kept and reused for speed. It must be identical to rendering the
  whole chain again, except in a [quick preview](preview.md#quick-and-exact-previews).

([ADR-0025](../adrs/0025-editing-is-a-non-destructive-ordered-chain-of.md))

## Skipped edits

Every edit has an "Enabled" switch, on unless the user turns it off in the window. It is not an edit setting. A chain must be rendered as if an
edit that is not enabled were absent.

- The edit must keep its place and its other settings, and can still be adjusted and moved.
- A project must keep whether each edit is enabled. A preset must leave out edits that are not.

([ADR-0062](../adrs/0062-an-edit-can-be-skipped-without-removing-it-and.md))

## Edit versions

Every edit, the hot pixel fix, noise reduction and demosaicing must have a version number, kept in presets and
projects. Cahun must render each with the version recorded.

- The version must go up when a perceptible change in output is intended, or is accepted after being flagged. It must
  not go up for a change that alters nothing perceptible.
- Where [baselines](../../GLOSSARY.md) exist, output within the difference threshold counts as imperceptible and needs no review. A
  person decides on any other, and whether it makes a new version ([Flagged changes](baselines.md#flagged-changes)).
- Where none exist, a person must compare finished images at 100% zoom and decide on any change beyond rounding error.
- A bug fix that changes output perceptibly must be a new version, never a change to the old one.
- Output may change without a new version until the first release.

([ADR-0057](../adrs/0057-each-edit-has-a-version-that-goes-up-when-its.md),
[ADR-0077](../adrs/0077-a-person-settles-each-flagged-rendering-change-in.md))

## Removing released edits

A released edit, setting or version may be removed when a person decides so for security, legal, bug or upkeep reasons.

- Removal for upkeep must wait for a major release.
- Each removal must be recorded in an ADR and the release notes.
- Cahun must keep a list of what was removed and in which release, and report its use as no longer supported, naming the
  current version if there is one ([Mistakes in presets](presets.md#mistakes-in-presets)).
- Projects follow the same rule. The state as it was loaded must be kept in a snapshot
  ([Mistakes in projects](projects.md#mistakes-in-projects)).

([ADR-0058](../adrs/0058-a-released-edit-setting-or-version-may-be-removed.md))

## Starting chain

A photo opened without a preset must start with a chain of two edits: exposure at 0, then a tone curve. A photo cropped in
the camera must also have a compose edit after them
([Compose in starting chains and presets](compose.md#compose-in-starting-chains-and-presets)).
The user can adjust, move or remove them like any other.

- The curve must be chosen by the photo's highlight room, which is how many stops above white its file can record: the one
  in the table below with the highest white that is not above the highlight room, or the first if there is none. Both
  numbers are compared in hundredths of a stop.
- The I/O crate that reads the file must give the highlight room as a number. The choice must not depend on a camera's own
  names for its settings.
- The curve must have a soft shoulder: highlights are compressed gradually, and the curve flattens out as it reaches
  white, so that a bright spot has no visible edge.
- Applying a preset must replace the whole starting chain, except that a photo cropped in the camera keeps its framing.
- The command line must use the starting chain when it is given no preset.
- Projects and presets must store the curve's own settings, so that a later change to the starting curve does
  not alter them.

The curves are provisional, with a chroma setting of 1. Inputs and outputs are in stops relative to white:

| White at (X-E3 setting) | Point | Left handle | Right handle |
|---|---|---|---|
| +0.72 (100%) | -12, -12 | | -7.90, -12 |
| | -4.50, -5.45 | -7.40, -11.68 | -2.75, -1.69 |
| | +0.72, 0 | -0.58, 0 | +1.72, 0 |
| | +4, 0 | +3, 0 | |
| +1.72 (200%, 400%) | -12, -12 | | -8.20, -12 |
| | -4.45, -5.43 | -7.33, -12 | -2.55, -1.10 |
| | +1.72, 0 | -0.28, 0 | +2.72, 0 |
| | +4, 0 | +3, 0 | |

([ADR-0044](../adrs/0044-a-photo-opens-with-a-visible-tone-curve-and-the.md),
[ADR-0047](../adrs/0047-a-photo-opens-with-exposure-and-then-a-tone-curve.md),
[ADR-0049](../adrs/0049-the-starting-tone-curve-is-chosen-by-how-far-above.md),
[ADR-0092](../adrs/0092-chroma-follows-the-tone-curve-s-slope-with-patent.md))

## Exposure

Exposure must be a global edit that multiplies light by a number of stops, from -5 to +5, with 0 as the default.
Controls must move in steps of 1/3 stop, and accept finer values typed in.

([ADR-0047](../adrs/0047-a-photo-opens-with-exposure-and-then-a-tone-curve.md))

## Tone curve

A tone curve must be a global edit: a chain of cubic Bezier segments from input to output, both in stops relative to
white, from -12 to +4. For Oklab lightness L, that is 3 × log2(L).

- Points at inputs of -12 and +4 must always exist, and move only up or down. Up to 14 more may lie between them.
- The output must stay a function of the input. A new curve is a straight line that changes nothing.
- Beyond each end the curve must continue in a straight line at its slope there, limited to between -4 and 4.
- The curve may fall only when its option for falling curves is on. The option is off by default, and must not turn off
  while the curve falls. A preset with a falling curve and the option off must be rejected. A falling dark end must stop
  rising at +4 stops.
- The curve must act on lightness and keep hue. Chroma must follow its slope, as the next rule says.
- The chroma setting, from 0 to 1 with a default of 1, must multiply chroma by 1 + setting × (slope - 1). This slope is
  of output against input as plain Oklab lightness: the curve's slope in stops, limited to between -4 and 4, times output
  lightness over input lightness. A negative result gives the opposite hue.
- Where lightness is close to 0 or below, the curve must change gradually to altering lightness alone: chroma must not
  follow it up to a lightness of 0.03, and must follow it in full from 0.09. Below a lightness of 0.001, lightness must move
  by as much as it does there.
- Handles must lie on the grid. Every point must have a handle toward each neighbor, and an end point has one only.
- A curve must never be derived from a display or from viewing conditions.

([ADR-0048](../adrs/0048-the-tone-curve-is-a-bezier-curve-in-stops-with-a.md),
[ADR-0092](../adrs/0092-chroma-follows-the-tone-curve-s-slope-with-patent.md),
[ADR-0113](../adrs/0113-close-to-black-a-tone-curve-changes-lightness.md))

## Working color space

Images in the edit chain must be stored as Oklab, in 32-bit floating point. Settings that describe color must
be expressed in Oklch, the same space as lightness, chroma and hue.

- An edit that mixes neighboring pixels as light, such as a blur, bloom, resizing or straightening, must do so
  in linear RGB. Linear Rec. 2020 is used where an edit needs RGB.
- No conversion may limit values. Colors outside a space's range must be kept as numbers below 0 or above 1.
- Highlights may be limited in two places only: at the lowest level where a camera color is full in the
  sensor stage, and at the range of the file's color space on export. Any other roll-off must be an edit in the chain.
- Export must bring a color outside the file's color space into range by lowering its chroma, keeping its hue
  and lightness, and never by limiting red, green and blue separately. Lightness above white becomes white.
  Colors already in range must not change.

([ADR-0043](../adrs/0043-edits-work-in-oklab-and-light-is-mixed-in-linear.md))

## Global and positioned edits

Every edit is either global (it applies to the whole image alike, such as a tone curve) or positioned (it
depends on where things are in the image, such as composing, healing, cloning, dodging and burning).

- A preset holds a global edit in full.
- A preset holds a positioned edit with its reusable settings only, such as a compose edit's ratio or a
  tool's size, and never where it was applied.
- In the window, a photo opened with a preset must show the whole chain, with the edits that need the
  user's input highlighted.
- The command line applies the sensor stage settings, global edits and as-shot compose edits only.

([ADR-0026](../adrs/0026-presets-keep-global-edits-whole-and-positioned.md),
[ADR-0052](../adrs/0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md))

## Sharpening

Sharpening must use an à trous wavelet transform with 5 scales, on Oklab lightness only. All three Oklab
numbers must then be scaled by the ratio of the new lightness to the old, with a gradual change to altering
lightness alone where it is close to 0 or below: color must not follow up to an old lightness of 0.03, and must follow in
full from 0.09. Where the new lightness is 0 or below, the ratio must count as 0 for color, never as a
negative number. The image must be mirrored at its outermost pixels, without repeating them.

- Detail below the noise threshold must not change, and the amount added to stronger detail must level off
  at the detail limit.
- The settings are amount (0 to 8, default 1.75), detail size (0 to 3, default 0.5), noise threshold (0 to 8, default 2)
  and detail limit (0.5 to 20, default 8). An amount of 0 must leave the image exactly as it was.
- Detail size must be the scale the sharpening peaks at, counted from 0 for the finest. The threshold and the limit must be
  in hundredths of Oklab lightness at the finest scale.
- The threshold and the limit must be applied by a formula at each pixel, never through a stored table of results.
- The threshold must come only from the user's setting and fixed numbers, never from noise measured in the photo or
  from the noise reduction step.
- The reduced image of the quick preview must never be compared or combined with the full-size image to sharpen it.

([ADR-0038](../adrs/0038-sharpening-uses-trous-wavelets-on-luminance-only.md),
[ADR-0045](../adrs/0045-sharpening-works-on-oklab-lightness.md),
[ADR-0090](../adrs/0090-cahun-may-include-trous-sharpening-under-three.md),
[ADR-0106](../adrs/0106-sharpening-settings-start-from-the-prototype-s.md),
[ADR-0120](../adrs/0120-close-to-black-sharpening-changes-lightness-alone.md))
