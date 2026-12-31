# Window

## Layout

The window must have three separate areas: the photo, the [strip](#strip) under it, and the controls of the selected step
beside the photo. A step is the sensor stage or one edit.

- Selecting a step in the strip must show its controls. Adding or moving an edit must select it.
- The strip and the controls must not be merged, so that the strip can later show a chain that branches.
- Behind the curve of a tone curve edit, the controls must show a histogram of the lightness that reaches that edit, on the
  curve's own scale in stops.
- Warnings, such as [a preset's fallbacks](presets.md#fallbacks), must appear in a bar above the photo until dismissed.

([ADR-0059](../adrs/0059-the-window-shows-the-edit-chain-as-a-strip-of.md))

## Strip

The strip must show the sensor stage first, then every edit in the order it is applied, from left to right.

- Each step must show only its name and a picture of the image as it is after that step, plus the marks below.
- An edit that needs the user's input must be highlighted, and a button must step from one to the next.
- A [skipped edit](editing.md#skipped-edits) must stay in its place, dimmed and marked "Skipped".
- The user must be able to move an edit by dragging it. The sensor stage cannot be moved or removed.
- Adding is offered at the end of the strip, where the new edit goes. Removing an edit needs no confirmation.

([ADR-0059](../adrs/0059-the-window-shows-the-edit-chain-as-a-strip-of.md))

## Wipe

The photo area must show a wipe: a vertical line with a handle, which the user drags. Left of it is the image as it is after the
selected step, and right of it the finished image.

- Both sides must use the finished image's angle and frame, so that they line up.
- It must start in the center for each photo, and keep its position when another step is selected.
- It must be hidden when both sides would be the same, and while compose or the white balance picker is in use. The finished
  image is then shown alone, except as [compose](compose.md#compose-overlays) requires.

([ADR-0060](../adrs/0060-a-wipe-compares-the-image-at-the-selected-step.md))

## Undo

Each finished adjustment must be one undo step: a control dragged and released, a value typed, or an edit added, moved, removed,
skipped or enabled again.

- Undo and redo must cover the sensor stage as well as the chain, and select the step they change.
- Selecting a step, zooming and moving the wipe must not be undo steps.
- The history must last until the photo is closed. Saving and exporting must not clear it, and a project must not hold it.
- [Restoring a snapshot](projects.md#snapshots) must be one undo step.

([ADR-0061](../adrs/0061-undo-covers-each-finished-adjustment-until-the.md))

## Drawing and color

- The photo must be drawn with Cahun's own GPU code inside the toolkit's window, from floating-point values.
- The window must show colors as sRGB, and must not change the image being edited to do so.
- Text must use the operating system's own font. No font file may be bundled.

([ADR-0063](../adrs/0063-the-window-is-built-with-iced-and-shows-srgb.md))

## Menus and dialogs

- The interface is in English only. Its text needs no preparation for translation ([ADR-0089](../adrs/0089-the-interface-is-in-english-only.md)).
- Menus must be drawn inside the window, not in the system's menu bar.
- Choosing a file to open or save must use the operating system's own dialog, which `cahun` opens for the window.

([ADR-0065](../adrs/0065-menus-are-drawn-in-the-window-and-file-dialogs-use.md))

## Keyboard

- Common actions, undo and redo among them, must have keyboard shortcuts.
- The user must be able to type an exact value for every numeric edit setting.
- Other controls may need a pointer. Screen reader support is not required.

([ADR-0066](../adrs/0066-common-actions-have-shortcuts-but-full-keyboard.md))
