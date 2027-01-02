# ADR-0152 — A strip picture shows the frame of its step, and a histogram counts the whole photo

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #125
- **Architecture:** [Step pictures, histogram and wipe](../architecture/preview.md#step-pictures-histogram-and-wipe)

## Context

A compose edit can be anywhere in the chain, and sets a frame without discarding anything. The rules say that the wipe shows both sides in the
finished frame, but not what the strip's small pictures show before the compose edit, nor whether a tone curve's histogram counts
pixels outside the frame.

## Decision

- Each picture in the strip has the frame that the image has after its step. Before the compose edit, it shows the full image.
- A histogram counts every pixel of the photo that reaches its tone curve, inside the frame or not, wherever the compose edit is.
- A quick preview is reduced from inside the finished frame, in pixels that line up with the frame, and reads beyond it where an edit needs that.

## Alternatives considered

- **The finished frame in every strip picture**: they would all have one shape, but then nothing in the strip would show what the compose edit
  does.
- **A histogram of the finished frame only**: matches what is seen, but then a compose edit later in the chain would change what an earlier tone
  curve's controls show, and each change of the frame would need it counted again.
- **A histogram of the frame that reaches the tone curve**: would be the full image for a compose edit at the end, where the starting chain puts it,
  and another one if the user moves the edit. The curve itself works on every pixel either way.
- **Reducing the whole photo, and cutting the frame from that**: the frame's edges would fall between reduced pixels, so the picture would shift when the
  exact preview replaces it.

## Consequences

- Bright sky that was cropped away still shows in the histogram.
- Steps in the strip can have pictures of different shapes.
- A frame does not make exact previews or exports faster, since every pixel of the photo is still calculated. Skipping what no later edit reads
  is possible, as each edit states its margin, and is left until it is needed.
