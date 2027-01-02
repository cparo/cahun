# ADR-0124 — The window fits a photo to sRGB first and then reduces it

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #111
- **Architecture:** [Drawing and color](../architecture/window.md#drawing-and-color)

## Context

The window shows a photo of 24 megapixels on a screen with fewer pixels, and must show the colors that an export would have
([ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md)). The finished image must be reduced and brought into
sRGB, and the order changes the result: a highlight far brighter than white spreads over more pixels if it is reduced first. How
to reduce was settled only for [straightening](0051-cropping-and-straightening-are-one-edit-compose.md).

## Decision

- The finished image is brought into sRGB at full size, as for an export, and then reduced in linear RGB.
- It is reduced with the Catmull-Rom kernel, widened to cover every pixel that is combined. The values that go a little beyond
  the range of sRGB next to strong edges are then limited.
- A photo shown to fit is never enlarged.
- The window lays a photo on whole physical pixels, and draws each pixel of the reduced image on one of them. While the window
  changes size, the last reduced image is stretched until the new one is ready.

## Alternatives considered

- **Reducing first, then fitting**: fewer pixels to convert, so faster, but bright highlights would look larger in the window
  than in the exported file.
- **Averaging the pixels**: simpler, but softer, which makes sharpness harder to judge.
- **Letting the graphics processor reduce**: fast, but its filters skip pixels at this scale, and results differ between
  processors.

## Consequences

- The window shows what an export would, made smaller. Another program that shows the exported file reduces it in its own way, so
  fine detail can differ slightly.
- The full-size image in sRGB stays in memory while the photo is open: 288 MB for an X-E3 photo.
- Reducing takes about 0.07 s on one core of an M4 Pro. The quick preview (#115) has its own, faster path.
- Zooming (#116) uses the full-size image that is already kept.
