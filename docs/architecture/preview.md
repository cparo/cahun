# Preview

## Where processing runs

All image processing must run on the processor, in `editor_core`. The graphics processor must only draw the result.

- Work must be spread over cores with the standard library's threads, divided in a way that does not depend on how many
  there are, so that the result does not either.
- Each step must share its work out through `editor_core::workers`, in pieces that threads take as they come free. Each piece
  must write only its own part of the result.
- A step must not return before all of its threads have ended.
- Work that is abandoned must give an error and no image. It stops as soon as the pieces already started are done.
- Processing must not run on the window's own thread.
- Long work that the user does not wait for, such as an [export](export.md#exporting-from-the-window), must leave half of the cores
  free, and must wait between two pieces of work while a quick preview is made (`Workers::in_background`, `RightOfWay`).

([ADR-0067](../adrs/0067-all-image-processing-runs-on-the-processor.md),
[ADR-0130](../adrs/0130-each-step-starts-its-own-threads-and-can-be.md),
[ADR-0145](../adrs/0145-an-export-starts-from-the-sensor-values-on-half-of.md))

## Quick and exact previews

While a control moves, the window must show a quick preview. When an adjustment is
[finished](window.md#undo), it must at once start calculating the exact preview, which replaces the quick one.

- The quick preview must run the chain from a kept image that is already reduced to the size shown. If updates take longer
  than 100 ms, it must drop to half the width and height until the control is released, except at [100% and above](#zoom).
- When a control moves again during a quick preview, that one must be finished and shown. The newest position comes next,
  and any in between are skipped.
- The exact preview must run the whole chain at full size, and only then reduce the result to the size shown. Kept
  full-size images may be reused. It should finish within 1 second on the reference machine, an Apple M4 Pro.
- Moving a control must abandon an exact preview that is not finished.
- Export must never use an image made for a quick preview. Quick previews must have a type that exporting does not accept.
- A picture must never replace one of newer edits, nor a quick one an exact one of the same edits. Results for a photo that was
  closed must be dropped.
- If a quick preview is still running when the control is released, the last position must get a quick preview too. A typed value
  gets only an exact one, except where the photo then lies [elsewhere in the picture](#the-photo-while-compose-is-in-use).
- `editor_ui::previews` must decide what to calculate next, without threads, a clock or drawing.

([ADR-0068](../adrs/0068-the-preview-is-quick-while-a-control-moves-and.md),
[ADR-0134](../adrs/0134-the-newest-edits-are-previewed-next-and-no-older.md))

## Shortcuts in the quick preview

- **White balance:** the change must be applied to the kept, demosaiced camera colors, before highlights are limited, without
  demosaicing again.
- **Noise reduction:** there is no shortcut. The last image must stay, with a sign that work is going on, until the next is
  ready. It must not drop to half size. The same goes for any other setting of the sensor stage without a shortcut.
- **Sharpening:** scales finer than the reduced image can hold must be left out, and the others matched to its size: the distance
  over which a scale smooths is divided by the reduction and rounded to whole pixels, and the scale is left out below 0.75
  pixels. Strengths, thresholds and limits stay the same. The reduced image must never be compared or combined with the full-size
  one ([Sharpening](editing.md#sharpening)). A note beside the controls must suggest judging sharpening at 100%.
- **Highlights and sRGB:** highlights may be limited, and colors fitted to sRGB, on the reduced image.

([ADR-0069](../adrs/0069-white-balance-is-previewed-by-re-tinting-and-noise.md),
[ADR-0133](../adrs/0133-a-quick-preview-is-reduced-before-anything-else.md))

## Benchmark

`cargo run --release -p cahun --example preview_times -- PHOTO.RAF` must time the previews of every setting, with the chain that the photo opens with
plus a compose edit, sharpening and another exposure edit in that order, moved by the window's own controls ([numbers](window.md#controls-of-numbers), [tone curve](window.md#tone-curve-editor)),
from a new setting to the picture that the graphics processor gets, both at fit and at 100%, each with and without the
[wipe](window.md#wipe). It is the test of [Stay responsive](constraints.md#rules-every-change-must-respect), and a person must run it on
the reference machine after a change that could slow the previews. A new setting must be added to it. With `--while-exporting` before the photo, it measures the same during exports, and with `--turned`, with a
photo that a compose edit turns, and how long that takes at full size. Photos used for it must stay out of the repository.

([ADR-0070](../adrs/0070-the-100-ms-rule-allows-an-approximate-preview-and.md))

## Zoom

The window must offer fit, 50%, 100%, 200% and 400%. At 100%, one image pixel must fill one physical pixel of the screen.

- When zoomed in, the quick preview must calculate only the visible part, with the margin its edits need. At 100% and above
  it must use full-size pixels, and must never drop to half size.
- Each kind of edit must state its margin in `EditKind::margin`, taken from how far its code looks. A part must have exactly the pixels
  that the whole has there, at the photo's borders too. A new kind of edit must be added to the test of that.
- An edit must get either a reduced image or a part of the full-size one, never both. At 50%, that is a reduced one.
- Above 100%, pixels must be drawn as plain squares, without smoothing.
- The finished full-size image must be kept, so that moving around the photo does not wait for processing. At 100% and above, so must
  the whole photo as the graphics processor needs it. At 50%, the exact preview must have the whole photo in that size.
- The graphics processor must get only the visible part, and when the photo moves, only what comes into view.
- Each picture must say which part of the photo it has, and must be drawn only there. Where a quick preview does not reach, the last exact
  one must show.
- Zooming must keep the middle of the view in place. The view must not go past the photo's edges, and a side that fits must be centered, except
  while the photo is [turned](compose.md#straightening).
- The level must be chosen in a menu whose name shows it, and with Cmd+0 for fit, Cmd+1 for 100%, and Cmd+plus and Cmd+minus for the next level
  up and down. The photo must move by dragging and scrolling.
- `editor_ui::zoom` must decide where the photo is, without drawing.

([ADR-0068](../adrs/0068-the-preview-is-quick-while-a-control-moves-and.md),
[ADR-0137](../adrs/0137-a-zoomed-quick-preview-calculates-only-the-visible.md),
[ADR-0138](../adrs/0138-the-whole-photo-is-kept-as-shown-and-only-its.md))

## Frames

The photo must be shown inside its [frame](compose.md#compose-edit) only. The size of the finished image, which fit, the zoom levels and the edges of the
view go by, is that of the frame.

- A quick preview must be reduced from inside the finished frame, in pixels that line up with it, and read beyond it where an edit needs that.
- Where the chain turns the photo, each edit must get the pixels of the grid that the photo has at that step, and a compose edit must turn the
  reduced image by itself. `editor_core::route` must work out which pixels each edit needs, for quick and exact previews and exports alike.
- Each picture must say which frame and angle it has. Pictures with another frame than the newest must not be drawn with it.
- A place that the user picks in the picture must be turned into a place in the whole upright photo with the frame and angle of the picture shown.

([ADR-0052](../adrs/0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md),
[ADR-0152](../adrs/0152-a-strip-picture-shows-the-frame-of-its-step-and-a.md),
[ADR-0154](../adrs/0154-a-frame-shifts-before-it-shrinks-and-beyond-a.md))

## The photo while compose is in use

While [compose](compose.md#composing-in-the-window) is in use, the previews must run the chain with all that the selected compose edit receives, turned by
its angle, and with every later edit except compose edits (`EditChain::opened`).

- That chain must not hold the frame, so that moving the frame calculates nothing again. An export must never use it.
- Inside the frame, the pixels must be exactly those of the finished image, unless a later compose edit changes them.
- The frame drawn over a picture must be the one for the angle that the picture was made with.
- When the picture shown has another angle, or another size than the one to show after a [turn](compose.md#straightening), or compose comes into use or is left, a quick preview must be made even though no control moves.
- Edits that differ only in their [guides](compose.md#guides) must count as the same edits. Choosing one must not calculate anything again.
- The strip's pictures must be made of the same chain and drawn cut to the frame after their step. Where the picture was made for another angle, they must
  be cut to that of the selected edit until the next exact preview. They must have twice the width and height, unless the chain has more than 100 edits.

([ADR-0156](../adrs/0156-while-compose-is-in-use-the-preview-leaves-out-its.md))

## Step pictures, histogram and wipe

- The strip's pictures and the tone curve's histogram must be updated by the exact preview only.
- Each step's picture must be made by averaging its full-size image as soon as that is calculated. The full-size image may
  then be freed. The final bicubic reduction and the conversion to sRGB must be separate from the main work.
- The pictures must be averaged in linear light, and then fitted to sRGB. They must fit in 240 x 160 pixels. A skipped edit must get the
  picture of the step before it. Until an exact preview of a changed chain is ready, the strip may show the last pictures.
- Each step's picture must have the frame that the image has after that step.
- The histogram must count every pixel of the full-size image that shows the photo, those outside the frame too, that reaches the tone curve edit, skipped or not, by its Oklab lightness in
  stops: 256 equal bars from -12 to +4, one count for all below that, zero and negative lightness included, and one for all above. Those
  two must be shown as bars beside the grid. It may only be drawn ([Tone curve](editing.md#tone-curve)).
- The [wipe](window.md#wipe)'s left side must come from the image kept at the selected step, put into the finished angle and frame. It must
  be exactly what the chain would give if it ended there, brought into sRGB and reduced like the finished image.
- Both sides must always have the same edits and size, in quick and exact previews. Until both are ready, the last pair must stay. Only
  while there is no left side yet may the finished image come first.
- A quick preview must bring each side into sRGB only where it is seen. When moving or hiding the line shows more before the exact preview
  is ready, another quick one must be made. Until then, the last exact one shows there, as when a [zoomed](#zoom) photo moves.
- The left side must be made only while the wipe is shown. Selecting a step may start nothing but the new left side and the picture
  [for compose](#the-photo-while-compose-is-in-use), and a left side that
  stays the same must not be made again at full size.

([ADR-0068](../adrs/0068-the-preview-is-quick-while-a-control-moves-and.md),
[ADR-0135](../adrs/0135-the-strip-s-pictures-are-averaged-before-colors.md),
[ADR-0142](../adrs/0142-a-histogram-of-256-bars-is-only-shown-and-no-curve.md),
[ADR-0143](../adrs/0143-both-sides-of-the-wipe-are-always-made-from-the.md),
[ADR-0152](../adrs/0152-a-strip-picture-shows-the-frame-of-its-step-and-a.md))

## Memory

The images kept for an open photo must take at most 2 GB. When a long chain would pass that, the reduced images furthest from
the selected step must be dropped first, then the full-size image of the wipe's left side, and calculated again when needed. The limit
must count the raw values, the sensor stage's images, the finished image, the wipe's left side, the pictures shown, the strip's pictures and
the histograms as well. What is kept must never change a result.

([ADR-0068](../adrs/0068-the-preview-is-quick-while-a-control-moves-and.md),
[ADR-0134](../adrs/0134-the-newest-edits-are-previewed-next-and-no-older.md),
[ADR-0143](../adrs/0143-both-sides-of-the-wipe-are-always-made-from-the.md))
