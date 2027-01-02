# Sensor stage and its settings

## Sensor stage

`editor_core` must turn sensor values into an RGB image in a sensor stage that comes before the edit
chain. Its steps, such as fixing hot pixels, sensor denoising and white balance, run in a fixed order
that ends in demosaicing and turning the photo upright. The user can adjust their settings at any time but
not reorder them. One method may do the work of several steps.

The stage applies the black level, the [hot pixel fix](#hot-pixels), [noise reduction](#noise-reduction), white balance and
demosaicing in that order, without limiting any value. Then these steps follow in order: limiting each camera color to the
lowest level at which any of them is full after white balance, converting to linear RGB, brightening by the
dynamic range push the file records, converting to the [working color space](editing.md#working-color-space), and turning the photo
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
- When a preset sets only one of the two, the temperature must be 5500 K, or the tint 0.

([ADR-0046](../adrs/0046-white-balance-is-a-temperature-and-a-tint-that.md),
[ADR-0104](../adrs/0104-one-step-of-tint-is-1-3000-in-cie-1960-uv.md),
[ADR-0117](../adrs/0117-a-light-s-temperature-and-tint-follow-krystek-s.md))

### White balance picker

- It must average the 25 x 25 pixels of the full-size photo around the pixel under the pointer, at every zoom level, or as many of them
  as the photo has there.
- It must average the demosaiced camera colors without white balance, from the sensor stage calculated last. No edit, and not the white
  balance in use, may affect the result.
- It must leave out each pixel with a color at 95% of its full level or more.
- It must change nothing and say why when more than half of the pixels are left out, when the place is too dark, and when no allowed
  temperature and tint make its colors equal within 1%.
- The temperature must be rounded to 1 K and the tint to 0.1.
- Only a click may pick. Dragging must move the photo as usual.
- A pick must be one undo step and end the picker. A refused one must leave the picker on. Escape, its button, selecting another step,
  and undo or redo that selects one must end it without a change.

([ADR-0139](../adrs/0139-the-picker-averages-a-fixed-square-of-camera.md))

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
