# Editing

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
- A project must open with its own chain only. Nothing may be added to one that was made without a compose edit.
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
- A curve, a point or a suggestion for one must never be derived from a display, from viewing conditions, or from the photo or its
  histogram.

([ADR-0048](../adrs/0048-the-tone-curve-is-a-bezier-curve-in-stops-with-a.md),
[ADR-0092](../adrs/0092-chroma-follows-the-tone-curve-s-slope-with-patent.md),
[ADR-0113](../adrs/0113-close-to-black-a-tone-curve-changes-lightness.md),
[ADR-0142](../adrs/0142-a-histogram-of-256-bars-is-only-shown-and-no-curve.md))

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
  user's input [marked](window.md#strip).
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
