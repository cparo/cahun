# ADR-0154 — A frame shifts before it shrinks, and beyond a turned photo lies its mirror image

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #126
- **Architecture:** [Fitting the frame](../architecture/compose.md#fitting-the-frame)

## Context

[Compose](../architecture/compose.md#compose-edit) says that the frame always lies inside the photo, and shrinks or shifts only as much as it must. It
does not say when to do which, and the answer belongs to version 1 of the edit: after a release it cannot change. Turning also leaves empty
corners beside the photo. No frame shows them, but sharpening reads beyond the frame, and needs something there.

## Decision

- **Shifting goes before shrinking.** A placed frame keeps its size if it fits anywhere, and its center moves by the shortest way. Only a
  frame that fits nowhere shrinks. Then it goes on whole pixels.
- The size of a placed frame is its width and height as seen on screen, so a quarter turn does not swap them by itself.
- A frame that is not placed is the largest of the ratio as shot. That ratio belongs to the photo, so it lies on its side once the photo does.
- An edit that waits for its frame does not turn the photo either, so that "was skipped" is true of all of it.
- Where not one pixel fits, which takes a received frame of a few pixels, the edit changes nothing.
- Beyond the photo's edge, turning reads the photo mirrored at its outermost pixels. Later edits read on into that.
- Sine and cosine come from a series of sums and products, since those of the standard library can differ between systems.

## Alternatives considered

- **Shrinking around the placed center**: the subject stays in the middle, but a frame near the edge of the photo shrinks to almost nothing at a small
  angle, though there is room beside it.
- **Mixing both**, such as the largest area after moving at most so far: needs a limit that no one can explain, and is harder to keep the same.
- **Black or transparent pixels outside the photo**: sharpening next to the edge would draw a light line into the frame.
- **Repeating the outermost pixel**: makes streaks, whose lack of noise sharpening treats in another way than the photo. Sharpening already mirrors at the
  borders of a photo.
- **Turning once for several compose edits**, from the original: sharper, but edits between them would have to be moved along, and the order of
  the chain would no longer be what it says.

## Consequences

- Each compose edit with an angle that is not a quarter turn softens the finest detail a little. Two of them do it twice.
- After a turn, the photo no longer goes beyond the needed part in an exported image, so only the preview holds all of it, for the histogram.
- A frame placed near an edge moves over the photo while the angle changes, and comes back with it.
- A retouch action, later, has to turn its stored place with `editor_core::turning::Pose`.
- Quick previews turn the reduced image, which looks a little softer than the exact preview that follows.
