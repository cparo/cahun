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
  export cuts to the frame, and what is [shown](preview.md#frames) is the part inside it. `editor_core::frame::Framed` carries the whole
  image with its frame through the chain, and must be cut (`Framed::cut`) before anything can be exported.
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
- Turning the image around a pivot must move the placed frame's center over the photo, so that the frame stays still on screen.
- An edit whose frame the user has not placed must be stored without a center and size.

([ADR-0109](../adrs/0109-a-project-keeps-the-frame-as-the-user-placed-it.md))

## Angle

The angle must run from -180° to +180°, positive clockwise, in steps of 0.1°, and accept finer values typed in.

- Whole quarter turns must copy pixels exactly, and so must an angle of 0. Frames must start and end on whole pixels.
- Any other angle must be resampled once, from the image the edit receives, with bicubic interpolation
  (Catmull-Rom) in linear RGB ([Working color space](editing.md#working-color-space)).
- Buttons must turn the photo by 90° left or right, and turn the frame with it.
- While [straightening](#composing-in-the-window) is on, a protractor must turn the image by dragging: outside its ring to
  turn the image around the pivot, inside the ring to move the pivot. The frame must stay still on screen meanwhile, except where it must shrink or shift to stay
  inside the photo. The pivot must not be stored.

([ADR-0051](../adrs/0051-cropping-and-straightening-are-one-edit-compose.md))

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
  highlight the edit, and the command line must say that it was skipped.
- Selecting an edit that waits must show the largest centered frame of its ratio as a proposal. It must take effect only when
  the user changes it or presses "Use This Frame". Until then the edit must stay highlighted.

([ADR-0052](../adrs/0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md),
[ADR-0111](../adrs/0111-a-ratio-from-a-preset-takes-effect-once-the-user.md))

## Guides

The guides must be: none, center lines, thirds, golden ratio and diagonals. The guide and its options are settings of
the compose edit, kept in projects and presets. They must never change the image.

- The guide of a new compose edit must be the one last used on that photo, or else the preset's, or else golden ratio.
  A project must keep the last-used guide even when the compose edit is removed.
- Golden ratio lines must cross the frame at 38.2% and 61.8% of its width and height, whatever its shape.
- With golden ratio, the user can also show a golden spiral. Its options are the quadrant its center lies in, whether it
  winds inward clockwise or counterclockwise, and whether it is stretched or true. It is off by default, and starts as
  lower right, clockwise, stretched.
- Counting its boxes from the largest inward, the fifth must have a corner on the crossing in the chosen quadrant, and
  lie on the outer side of both lines. A stretched spiral fills the frame, which meets this rule by itself.
  A true spiral keeps its proportions, and must be as large as fits inside the frame.

([ADR-0053](../adrs/0053-a-compose-edit-keeps-its-guide-and-the-default-is.md))

## Composing in the window

Compose is in use while a compose edit is the selected step of an open project. There must be no separate step to apply or
cancel it.

- A "Straighten" button must turn straightening on and off. It is off at first. The protractor must be shown only while it is on.
- While it is off, dragging inside the frame must move the frame, and dragging an edge or a corner must resize it.
- Choosing another ratio must keep the frame's center and about its area, changing them only as much as needed to stay inside the
  photo.
- Selecting compose must fit the whole image in the window, with what lies outside the frame. Leaving it must bring back the
  earlier zoom and position. Meanwhile the other zoom levels must work, with scrolling to move around.

([ADR-0110](../adrs/0110-compose-is-in-use-while-its-step-is-selected-and.md))

## Compose overlays

- While compose is in use, the window must show the picture beyond the frame as well as inside it, told apart. A fine
  grid must appear while the angle changes.
- The protractor must be a cross-hair through the pivot, with lines reaching the edges of the image, and a ring of
  128 px radius with a tick every 5°.
- Guides and the protractor must be drawn as smooth lines about 1 px wide, in bright, fully saturated red.
- These sizes are in screen units that scale with the display.

([ADR-0053](../adrs/0053-a-compose-edit-keeps-its-guide-and-the-default-is.md))
