# ADR-0138 — The whole photo is kept as shown and only its visible part is on the graphics processor

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #116
- **Architecture:** [Zoom](../architecture/preview.md#zoom)

## Context

Moving around the photo must not wait for processing ([ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md)). The finished
image is kept in 32-bit numbers, and the graphics processor gets 16-bit ones. All 24 megapixels take 192 MB there. A photo can also be larger than
8192 pixels, the largest texture that every graphics processor iced accepts can hold. Above 50%, only a part of it is visible.

## Decision

- The exact preview always has the whole photo: at 50% reduced to half, and at 100% and above with all of its pixels. So moving, and going from
  100% to 200% or 400%, needs no calculation. It counts toward the 2 GB.
- The graphics processor holds only the visible part. A pixel's place in the texture is its place in the picture, modulo the texture's
  size. So when the photo moves, only what comes into view is sent.
- Each picture says which part of the photo it has, and is drawn there. So one made for an earlier place or level is never drawn
  in the wrong place. It is stretched, without smoothing, until the right one is ready.
- The photo's place is rounded to whole physical pixels.
- Zooming keeps the middle of the view. Zooming in and out goes to the next level that looks larger or smaller, with fit at the place
  that its size has among them. Each photo opens at fit. The level is not saved.

## Alternatives considered

- **Sending the whole photo**: simplest, but takes 192 MB more, a pause after each change, and fails for photos wider than 8192 pixels.
- **Tiles, each in a texture of its own**: also send only what is new, but need bookkeeping and a drawing step for each tile.
- **Converting the visible part when it is drawn**: saves the 192 MB, but would be processing on the window's own thread.
- **Keeping the picture for fit as well when zoomed in**: shows it at once when zooming out, but then it can have older edits.

## Consequences

- At 100%, 192 MB more are kept for an X-E3 photo: about 1.1 GB in all, which leaves 0.9 GB for reduced images.
- The textures are not counted toward the 2 GB, as before. For 2560 x 1600 visible pixels, each takes about 34 MB, and there are at most two.
- Measured on an M4 Pro for that area: making the full-size picture takes 4 to 16 ms in the background. Sending it takes the window's thread 0.1 to 0.5 ms
  for small movements, and up to 6 ms when everything is new.
- Right after zooming out from 100%, the photo is drawn from every second or third pixel for a moment, which takes the window's thread about 9 ms once.
- The place in a photo is lost when going to fit, since its middle is then in the middle of the view.
