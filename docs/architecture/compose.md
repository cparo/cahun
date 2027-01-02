# Compose

## Orientation

The sensor stage must end by turning the image upright, by whole quarter turns, as the raw file's orientation says.

- It must be applied in the window and on the command line alike, and must move pixels without changing them.
- It is not an edit, and a preset must not hold it.
- A raw file that records no orientation must be taken to be upright. One that records a mirrored photo must be refused.
- Everything after it, including the edit chain and every stored position, must use the upright photo.

([ADR-0050](../adrs/0050-photos-are-turned-upright-at-the-end-of-the-sensor.md))

## Compose edit

Cropping and straightening must be one positioned edit, compose. Its settings are an angle, a frame, a ratio and a
[guide](#guides).

- The frame must set the bounds of the picture without discarding what lies outside. Later edits must be able to read
  the real pixels beyond it, and an edit that fits the picture's shape, such as a vignette, must fit the frame. Only
  export cuts to the frame, and what is [shown](preview.md#frames) is the part inside it. `editor_core::frame::Framed` carries the image
  with its frame through the chain, and must be cut (`Framed::cut`) before anything can be exported.
- The frame must always lie inside the photo, so that no empty corner can show. When the angle changes, the frame
  must shrink or shift only as much as it must, keeping its ratio, and grow back when the angle is undone.
- A chain may hold several compose edits. Each works on the frame of the one before and must stay inside it.
- Positions in later edits must be stored relative to the whole upright photo, so that changing a compose edit does not
  move them. A retouch action outside the frame must be kept, and works again when the frame covers it.

([ADR-0051](../adrs/0051-cropping-and-straightening-are-one-edit-compose.md))

## Placed frame

A project must store a compose edit's angle, and its frame as the user last placed it: the center and the size, in pixels of the
whole upright photo.

- The visible frame must be calculated from the placed frame and the angle, in the same way each time. That calculation belongs to
  the edit's [version](editing.md#edit-versions).
- Moving or resizing the frame must make the frame then visible the placed one. Shrinking or shifting it to fit an angle must not.
- Turning the image around a pivot must turn the placed frame's center around it over the photo, by the same angle, and keep its size, so that
  the frame stays still on screen. Turning back around the same pivot must give the same frame again. A frame as shot must stay not placed if the
  pivot is within 3 pixels of its center.
- An edit whose frame the user has not placed must be stored without a center and size.

- The size is the width and height as the frame is seen, whatever the angle. The center may lie outside the photo, and the size may be larger
  than it: both must be fitted, and must not be a mistake.

([ADR-0109](../adrs/0109-a-project-keeps-the-frame-as-the-user-placed-it.md))

## Placing the frame

`editor_core::placing` must decide what each action makes of a compose edit, without drawing. Whatever it gives must be allowed, and its visible
frame must lie inside the frame that the edit receives.

- Dragging must start from the visible frame, and store the one then visible. A drag must be worked out from the edit as it was when the pointer
  was pressed. One that ends where it began must change nothing.
- A ratio, swapping its sides and a quarter turn must start from the placed frame. Another angle must leave that as it is, except while
  [straightening](#straightening) is on.
- A dragged frame must stop at the limits of the area it can lie in. Dragging an edge or a corner must keep the opposite one in place.
- Whatever changes an edit that [waits](#compose-in-starting-chains-and-presets) must place the proposal first. Selecting, leaving, skipping, removing
  and moving it must not, nor choosing its [guide](#guides).

([ADR-0155](../adrs/0155-an-action-starts-from-the-frame-it-changes-a-drag.md))

## Fitting the frame

Version 1 of the edit must find the visible frame in this order (`editor_core::fitting`):

1. If the placed frame fits at its own size inside the frame that the edit receives, turned with the image, it must keep that size. Its center
   must move by the shortest way.
2. Only if it fits nowhere must it shrink, to the largest size of its ratio that fits.
3. Its longer side must then be a whole number of pixels, and the other the nearest one, at least 1. Its corner goes to the nearest pixel that
   keeps all of it inside.
4. A frame that is not placed must be the largest of the ratio as shot around the middle of the frame received. That ratio must lie on its side
   once the photo is turned by more than 45° from upright or upside down.
5. Where not one pixel fits, the edit must change nothing.

An edit that [waits](#compose-in-starting-chains-and-presets) for its frame must not apply its angle either.

([ADR-0154](../adrs/0154-a-frame-shifts-before-it-shrinks-and-beyond-a.md))

## Angle

The angle must run from -180° to +180°, positive clockwise, in steps of 0.1°, and accept finer values typed in.

- Whole quarter turns must copy pixels exactly, and so must an angle of 0. Frames must start and end on whole pixels.
- Any other angle must be resampled once, from the image the edit receives, with bicubic interpolation
  (Catmull-Rom) in linear RGB ([Working color space](editing.md#working-color-space)).
- The angle must be added to those of the compose edits before it. The sine and cosine must be calculated with sums and products only.
- The turned image is the smallest rectangle of whole pixels that holds the whole turned photo, with the same middle
  (`editor_core::turning::Pose`). Only the part that the frame and later edits need may be calculated.
- Beyond the photo's edge, turning must read the image it receives mirrored at the outermost pixels. Later edits may read the result
  there, but none of it may be in the frame, a picture or a [histogram](preview.md#step-pictures-histogram-and-wipe).
- `Pose` must turn places in the whole upright photo into places in the turned image, and back.
- Buttons must turn the photo by 90° left or right, and turn the frame with it.
- While [straightening](#straightening) is on, a protractor must turn the image by dragging.

([ADR-0051](../adrs/0051-cropping-and-straightening-are-one-edit-compose.md),
[ADR-0154](../adrs/0154-a-frame-shifts-before-it-shrinks-and-beyond-a.md))

## Ratios

The ratios must be: as shot, free, full image, 1:1, 5:4, 4:3, 3:2, 16:9, and one typed in. The default is as shot. A
button must swap landscape and portrait.

- "As shot" is the ratio set in the camera. Until the user places the frame, it is the largest centered frame of that
  ratio.
- The largest frame of a ratio must keep one side whole and round the other to the nearest pixel, and at least 1. It must be centered, with one
  fewer pixel cut off at the left or the top if their number is odd. An area that already has a size that this can give must be kept whole.
- A ratio set in the camera that is missing, zero, negative or more than 100 to 1 must count as that of the full image.
- A typed ratio must be two whole numbers from 1 to 10,000, neither more than 100 times the other.
- "Full image" is the ratio of the whole image the edit receives.
- A ratio from a preset must follow the photo's own orientation, so that 3:2 becomes 2:3 on a portrait photo.

([ADR-0052](../adrs/0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md),
[ADR-0151](../adrs/0151-frames-are-on-whole-pixels-and-impossible-ratios.md))

## Compose in starting chains and presets

- A photo whose camera ratio differs from that of its full image must open with an as-shot compose edit at the end of the
  starting chain. Other photos must open without one.
- A preset must hold a compose edit's ratio and guide settings, and never its angle or frame.
- When a preset has no compose edit and the photo was cropped in the camera, an as-shot compose edit must be added at
  the end of the preset's chain.
- An as-shot compose edit from a preset must be applied without asking for input.
- With any other ratio, the photo must keep its as-shot frame until the user places the new one. The window must
  [mark the edit](window.md#strip), and the command line must say that it was skipped.
- Selecting an edit that waits must show the largest centered frame of its ratio as a proposal. It must take effect only when
  the user changes it or presses "Use This Frame". Until then the edit must keep its mark.

([ADR-0052](../adrs/0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md),
[ADR-0111](../adrs/0111-a-ratio-from-a-preset-takes-effect-once-the-user.md))

## Guides

The guides must be: none, center lines, thirds, golden ratio and diagonals. The guide and its options are settings of
the compose edit, kept in projects and presets. They must never change the image.

- The guide of a new compose edit must be the one last used on that photo, or else the preset's, or else golden ratio.
  A project must keep the last-used guide even when the compose edit is removed.
- The last-used guide is the one that the user last chose in any compose edit of the photo, with its spiral. If there is none yet when a compose
  edit is removed, the guide of that edit becomes it. Applying a preset must not change it, and neither must skipping or moving an edit.
- "The preset's" is the guide of the last compose edit in the chain. An as-shot edit that is added to a photo cropped in the camera
  must get the last-used guide, or else golden ratio.
- Choosing a guide or an option of the spiral must be one undo step, which covers the last-used guide too.
- Golden ratio lines must cross the frame at 38.2% and 61.8% of its width and height, whatever its shape.
- With golden ratio, the user can also show a golden spiral. Its options are the quadrant its center lies in, whether it
  winds inward clockwise or counterclockwise, and whether it is stretched or true. It is off by default, and starts as
  lower right, clockwise, stretched.
- Counting its boxes from the largest inward, the fifth must have a corner on the crossing in the chosen quadrant, and
  lie on the outer side of both lines. A stretched spiral fills the frame, which meets this rule by itself.
  A true spiral keeps its proportions, and must be as large as fits inside the frame.
- Each box must cut 61.8% off what the ones before left. The curve must be a quarter of an ellipse in each, going on without a corner from
  box to box, and end where the boxes get narrower than three times the line.

([ADR-0053](../adrs/0053-a-compose-edit-keeps-its-guide-and-the-default-is.md),
[ADR-0158](../adrs/0158-a-project-remembers-the-guide-last-chosen-which.md),
[ADR-0159](../adrs/0159-the-golden-spiral-is-made-of-quarter-ellipses-and.md))

## Composing in the window

Compose is in use while a compose edit is the selected step of an open project. There must be no separate step to apply or
cancel it.

- A "Straighten" button must turn straightening on and off. It is off at first. The protractor must be shown only while it is on.
- While it is off, dragging inside the frame must move the frame, and dragging an edge or a corner must resize it.
- Choosing another ratio must keep the frame's center and about its area, changing them only as much as needed to stay inside the
  photo.
- An edge must be taken within 9 logical pixels on either side, and a corner within 20 along the edges. Inside a small frame, each must reach over
  a third of it at most. A drag must start once the pointer has moved by 3. A press beside the frame must do nothing.
- Escape must give back the frame from before a drag.
- The menu must offer the ratios of two numbers standing if the frame stands. A typed ratio must be taken as typed, and its field must work
  like that of a [number](window.md#controls-of-numbers).
- A compose edit that is skipped must show no frame, and nothing that can be dragged.
- With several compose edits, the image that the selected one receives must be shown, and the later ones left out.
- Each compose edit must start at fit when it comes into use, and have a zoom of its own, so that the photo's stays as it was.
- Selecting compose must fit the whole image in the window, with what lies outside the frame. Leaving it must bring back the
  earlier zoom and position. Meanwhile the other zoom levels must work, with scrolling to move around.

([ADR-0110](../adrs/0110-compose-is-in-use-while-its-step-is-selected-and.md),
[ADR-0155](../adrs/0155-an-action-starts-from-the-frame-it-changes-a-drag.md),
[ADR-0156](../adrs/0156-while-compose-is-in-use-the-preview-leaves-out-its.md))

## Straightening

While straightening is on, a press on the protractor's ring or outside it must turn the image around the pivot, and one inside the ring must
move the pivot.

- The image must turn by the angle between the directions from the pivot to where the pointer was pressed and to where it is, rounded to 1/10,000°.
  Each movement must be worked out from the edit as it was at the press. On the pivot itself, the last angle must stay.
- The slider and the field of the angle must turn the image around the pivot too.
- The frame must stay still on screen, except where it must shrink or shift to stay inside the photo.
- The pivot must start at the frame's center and stay on the photo. It must not be stored, and moving it must not change an image, be undone or
  saved.
- One turn must be one undo step. Escape must take back a turn, or a movement of the pivot, that is not finished.
- Straightening must end when another step is selected, when its edit is removed, and when a preset is applied. A skipped edit must show no protractor.
- While the angle changes, by the protractor or the slider, the scale must stay that at the start, and the pivot must stay where it is on
  screen. Without a pivot, this goes for the frame's center. Zooming and scrolling must do nothing meanwhile.
- Afterwards, the photo must be shown at its zoom level again, with the pivot as close to where it was as the photo's edges allow. The last picture
  must stay where it is until there is one in the new size.

([ADR-0109](../adrs/0109-a-project-keeps-the-frame-as-the-user-placed-it.md),
[ADR-0157](../adrs/0157-turning-around-a-pivot-turns-the-placed-frame-and.md))

## Compose overlays

- While compose is in use, the window must show the picture beyond the frame as well as inside it, told apart. A fine
  grid must appear inside the frame while the angle changes. Its lines are 32 px apart, and one in each direction goes through the pivot, or without
  one through the frame's center.
- The picture beyond the frame must be darkened. Beside the photo, and beside the frame of an earlier compose edit, the color around the photo must be
  drawn over the picture.
- The frame's edges and the marks on them must be light with a dark line beside them. While the protractor is shown, the marks must be hidden. A proposal must have dashed edges and a lighter shade.
- `editor_ui::compose_view` must decide where all of this is, without drawing.
- The protractor must be a cross-hair through the pivot, with lines reaching the edges of the image, and a ring of
  128 px radius with a tick every 5°.
- Guides and the protractor must be drawn as smooth lines about 1 px wide, in bright, fully saturated red.
- The guide must lie inside the frame only and follow it, also while it is dragged and while the photo turns. It must stay while the protractor and
  the fine grid are shown. A proposal must show it too.
- These sizes are in screen units that scale with the display.

([ADR-0053](../adrs/0053-a-compose-edit-keeps-its-guide-and-the-default-is.md),
[ADR-0156](../adrs/0156-while-compose-is-in-use-the-preview-leaves-out-its.md),
[ADR-0159](../adrs/0159-the-golden-spiral-is-made-of-quarter-ellipses-and.md))
