# ADR-0043 — Edits work in Oklab, and light is mixed in linear RGB

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #32
- **Architecture:** [Working color space](../architecture/editing.md#working-color-space)

## Context

[ADR-0035](0035-the-first-image-is-linear-srgb-with-limited.md) left the working color space open until edits
depended on it, and the first edits are now being designed. After a release, changing it would change how
existing edits render. Most of Cahun's edits will be controlled in terms of how color is perceived.

Measured on the developer's five X-E3 photos of 24 million pixels:

- Converting to Oklab and back changed no value by more than 0.000014, and took up to 0.2 s each way on one core.
- 0.4% to 4% of pixels were outside Rec. 2020 at ISO 400 to 3200, and 12% at ISO 12800. Most were very dark.

## Decision

- Images in the edit chain are stored as Oklab. Color settings are expressed in Oklch, which is the same space
  with chroma and hue in place of two color axes.
- Edits that mix neighboring pixels as light work in linear RGB, and edits that need RGB use linear Rec. 2020.
- Nothing is clipped between the sensor stage's limit where green is full and the export. There is no automatic
  roll-off of highlights.
- Export brings a color outside the file's color space into range by lowering its chroma, keeping its hue and
  lightness. Lightness above white becomes white, and colors already in range do not change.
- This replaces linear sRGB in ADR-0035 as what the edit chain receives. The rest of that record stands.

## Alternatives considered

- **Linear sRGB**: the simplest, but strong colors become negative numbers, which edits on each color handle badly.
- **Linear Rec. 2020 throughout**: one matrix from sRGB, but its numbers do not match perceived lightness and hue.
- **Linear ProPhoto RGB**: has another white point, and some of its primaries are not real colors.
- **Storing Oklch itself**: hue is an angle, so 359 and 1 degrees average to the opposite color, and grays have none.
- **Blurring in Oklab**: a highlight that gives a pixel over black 10% of its light would give it 0.1%, so bloom
  would almost vanish.
- **A warning when a color leaves Rec. 2020**: not needed, since floating point keeps the value.
- **An automatic roll-off of brightness at export**: would change tones the user set deliberately, and compress
  highlights a second time after the tone curve.
- **Limiting red, green and blue separately at export**: on the warm wall behind the lamp in one sample photo, red is
  cut off first, then green, then blue, which leaves an orange fringe around the bright spot.

## Consequences

- Edits that work in linear light pay for a conversion each way.
- Exposure is still exact: it multiplies all three Oklab numbers by the cube root of the change in light.
- A highlight twice as bright as white gives twice the bloom of one at white.
- An sRGB export still cannot show colors outside sRGB: they lose strength, but not hue.
- Without a tone curve, a bright spot still has a hard edge in an export, though a neutral one.
- The exact method of lowering chroma is left to #40. It may need patent research before it is built.
- The code still gives linear sRGB until the edit chain is built.
- Sharpening can use the stored lightness instead of working out luminance ([ADR-0045](0045-sharpening-works-on-oklab-lightness.md)).
