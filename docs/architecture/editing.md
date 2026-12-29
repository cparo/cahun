# Editing

## Sensor stage

`editor_core` must turn sensor values into an RGB image in a sensor stage that comes before the edit
chain. Its steps, such as dead-pixel handling, sensor denoising and white balance, run in a fixed order
that ends in demosaicing. The user can adjust their settings at any time but not reorder them. One method
may do the work of several steps.

The stage applies the black level, white balance and demosaicing in that order, without limiting any
value. Then these steps follow in order: limiting each camera color to the level at which green is full,
converting to linear RGB, brightening by the dynamic range push the file records, and converting to the
[working color space](#working-color-space). Values outside 0 to 1 are kept until export
([ADR-0035](../adrs/0035-the-first-image-is-linear-srgb-with-limited.md),
[ADR-0044](../adrs/0044-a-photo-opens-with-a-visible-tone-curve-and-the.md)).

- The dynamic range push is calibration. It must be applied to every photo, and must not show in the exposure
  setting.
- The exposure compensation a file records must be kept as metadata, and must not affect processing.

Only the sensor stage may depend on the sensor's color filter layout.

X-Trans files must be demosaiced with Markesteijn's algorithm as published, with a distance-weighted
average of same-color pixels at the image borders. A departure from the published algorithm must be
recorded in an ADR ([ADR-0030](../adrs/0030-x-trans-files-are-demosaiced-with-markesteijn-s.md)).

([ADR-0027](../adrs/0027-processing-has-a-fixed-sensor-stage-before-the.md))

## Noise reduction

Noise reduction must be a step of the sensor stage that takes sensor values and gives sensor values, before
demosaicing. It must not be an edit in the edit chain.

- Each value must become a weighted average of the values of its own color within 5 pixels. The weight must
  fall with distance, and with the difference from the center value compared with the noise there.
- The noise level must follow brightness, as variance = a × signal + b, with a and b measured from the photo. The
  signal is the center pixel's own value, or 0 if that is negative. It must not be an average of nearby pixels.
- It must read only the original sensor values, never values it has already changed.
- Its only setting is the amount, from 0 to 1, which scales the noise level. At 1, differences are compared with
  2.5 times the noise.
- The amount is 0 unless the user or a preset sets another. An amount of 0 must leave the sensor values
  exactly as they were.
- It covers the X-Trans layout only.

([ADR-0039](../adrs/0039-noise-reduction-is-a-sensor-stage-step-with-one.md),
[ADR-0041](../adrs/0041-noise-reduction-averages-nearby-sensor-values-of.md),
[ADR-0042](../adrs/0042-cahun-may-include-same-color-noise-reduction-with.md))

## Edit chain

`editor_core` must represent the rest of the editing as an ordered chain of edits applied to the sensor
stage's image. Order matters: the same edits in another order may give another result.

- Every edit can be adjusted, reordered or removed at any time, and the rendered output must follow.
- A run of consecutive uses of one retouching tool may form a single edit holding a list of actions. The
  list is ordered when the actions depend on each other's results, and may be unordered when they do not.
- Rendered output along the chain may be kept and reused for speed. It must be identical to rendering the
  whole chain again.

([ADR-0025](../adrs/0025-editing-is-a-non-destructive-ordered-chain-of.md))

## Starting chain

A photo opened without a preset must start with a chain of one edit: a tone curve that the user can adjust,
move or remove like any other.

- Its shape is the same for every photo. It must reach white, unless set otherwise, at the brightest level the
  sensor could record, which the dynamic range push sets.
- It must have a soft shoulder: highlights are compressed gradually, and the curve flattens out as it reaches
  white, so that a bright spot has no visible edge.
- A preset must hold that white setting as the sensor's limit, not as a number, unless the user set a number.
- Applying a preset must replace the whole starting chain.
- The command line must use the starting chain when it is given no preset.
- Projects and presets must store the curve's own settings, so that a later change to the starting curve does
  not alter them.

([ADR-0044](../adrs/0044-a-photo-opens-with-a-visible-tone-curve-and-the.md))

## Working color space

Images in the edit chain must be stored as Oklab, in 32-bit floating point. Settings that describe color must
be expressed in Oklch, the same space as lightness, chroma and hue.

- An edit that mixes neighboring pixels as light, such as a blur, bloom, resizing or straightening, must do so
  in linear RGB. Linear Rec. 2020 is used where an edit needs RGB.
- No conversion may limit values. Colors outside a space's range must be kept as numbers below 0 or above 1.
- Highlights may be limited in two places only: at the level where green is full in the sensor stage, and at
  the range of the file's color space on export. Any other roll-off must be an edit in the chain.
- Export must bring a color outside the file's color space into range by lowering its chroma, keeping its hue
  and lightness, and never by limiting red, green and blue separately. Lightness above white becomes white.
  Colors already in range must not change.

([ADR-0043](../adrs/0043-edits-work-in-oklab-and-light-is-mixed-in-linear.md))

## Global and positioned edits

Every edit is either global (it applies to the whole image alike, such as a tone curve) or positioned (it
depends on where things are in the image, such as cropping, healing, cloning, dodging and burning).

- A preset holds a global edit in full.
- A preset holds a positioned edit with its reusable settings only, such as a crop's aspect ratio or a
  tool's size, and never where it was applied.
- In the window, a photo opened with a preset must show the whole chain, with the edits that need the
  user's input highlighted.
- The command line applies the sensor stage settings and global edits only.

([ADR-0026](../adrs/0026-presets-keep-global-edits-whole-and-positioned.md))

## Sharpening

Sharpening must use an à trous wavelet transform with 5 scales, on Oklab lightness only. All three Oklab
numbers must then be scaled by the ratio of the new lightness to the old, with a gradual change to altering
lightness alone where it is close to 0 or below.

- Detail below the noise threshold must not change, and the amount added to stronger detail must level off
  at the detail limit.
- The settings are amount, detail size, noise threshold and detail limit. An amount of 0 must leave the image
  exactly as it was.
- It must not be built before a person approves its patent risk
  ([Patent policy](patents.md#patent-policy)).

([ADR-0038](../adrs/0038-sharpening-uses-trous-wavelets-on-luminance-only.md),
[ADR-0045](../adrs/0045-sharpening-works-on-oklab-lightness.md))
