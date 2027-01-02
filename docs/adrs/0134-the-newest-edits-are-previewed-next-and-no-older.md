# ADR-0134 — The newest edits are previewed next and no older picture replaces a newer one

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #115
- **Architecture:** [Quick and exact previews](../architecture/preview.md#quick-and-exact-previews)

## Context

[ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md) says when quick and exact previews start, and which of them
finish. It leaves open what happens at the edges: a control let go while a quick preview runs, a value that was typed, noise reduction,
which has no shortcut, a window that changes size, and results that come late. It also does not say what counts toward 2 GB.

## Decision

- One module, `previews`, decides what to calculate next. It has no threads, no clock and no drawing.
- Every change of the edits has a number. A picture is shown only if no exact one with the same or a higher number is there.
- If a quick preview still runs when the control is let go, the last position gets a quick preview too, while the exact one
  is being made. A typed value gets only the exact one.
- Half size lasts until the control is let go. A position that was already shown is not made coarser.
- Going back to the edits of the last exact preview shows that one again at once.
- Without a shortcut, as for noise reduction, a quick preview runs the sensor stage again, never at half size, and "Updating the
  photo…" is shown until the newest edits are.
- The 2 GB cover the raw values, the kept images of the sensor stage, the finished image, the pictures, and the reduced images. Only
  the last are dropped. Images are kept only up to where the selected step starts, as later ones would change with each movement.

## Alternatives considered

- **No quick preview after letting go**: simpler, but after a fast drag the picture would stand still at an older position
  until the exact preview is there, up to a second for white balance.
- **Half size for noise reduction**: gains nothing, as almost all of the time goes to the sensor stage at full size.
- **Keeping the image after every edit**: faster when another step is selected, but those after the moving one are of no use
  then, and copying them takes time.
- **Dropping the full-size images when memory is short**: then each exact preview would develop the photo again.

## Consequences

- For a photo of 24 megapixels, about 1 GB of the 2 GB is left for reduced images.
- The limit is on what is kept. While an exact preview is being made, the old images and the new ones exist together, and a process that
  did nothing else used up to 2.6 GB at its peak.
- Quick and exact previews can run at the same time and share the processor, so both then take longer.
