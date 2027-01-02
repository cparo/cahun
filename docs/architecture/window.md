# Window

## Layout

The window must have three separate areas: the photo, the [strip](#strip) under it, and the controls of the selected step
beside the photo. A step is the sensor stage or one edit.

- Selecting a step in the strip must show its controls. Adding or moving an edit must select it.
- The strip and the controls must not be merged, so that the strip can later show a chain that branches.
- Behind the curve of a tone curve edit, the controls must show a histogram of the lightness that reaches that edit, on the
  curve's own scale in stops.
- Warnings, such as [a preset's fallbacks](presets.md#fallbacks), must appear in a bar above the photo until dismissed.

- The controls must have the same width for every step, so that the photo keeps its size.

([ADR-0059](../adrs/0059-the-window-shows-the-edit-chain-as-a-strip-of.md),
[ADR-0141](../adrs/0141-a-drag-on-a-tone-curve-slides-along-its-limits-and.md))

## Controls of numbers

Every setting that is a number must have a slider and a field, except that a [point of a tone curve](#tone-curve-editor) has the curve's
grid in place of sliders. `editor_ui::numbers` must say for each what it is called, how its slider
is divided, and where it is in the photo's state. Moving, typing, refusing, undoing and saving must be the same code for all.

- The JPEG quality, in the [export panel](export.md#exporting-from-the-window), must look and work the same, but is no undo step.
  `editor_ui::exporting` must keep it. While that panel is shown, no shortcut may change an edit.
- Ranges and defaults must come from `editor_core`.
- A field must take every number that is allowed, also one between the slider's steps. Any other text must be refused with the allowed
  range under the slider, and leave the setting as it was.
- The temperature slider must be even in mired (a million divided by the temperature), in steps of 2.5 mired rounded to 10 K.
- Showing a value must never change it. A white balance "as shot" must stay so until the user changes one of its numbers, picks a
  place, or undoes to another. "As shot" must be a button that goes back to it.
- When the user changes the temperature or the tint of a white balance as shot, the other must become the number shown, or the closest
  that is allowed.
- A note beside a control must say so if the control has no effect on this photo. While the user works, the bar above the photo must not
  gain a warning that such a note gives. A warning already there must be kept up to date.

([ADR-0140](../adrs/0140-every-number-has-one-kind-of-control-and-the.md))

## Tone curve editor

The grid must show input and output from -12 to +4 stops, with lines at white. `editor_ui::curve_pointer` must decide what the pointer is
on, and `editor_ui::curve_changes` what the curve becomes, both without drawing. Whether a curve is allowed must come from `editor_core`
alone.

- Clicking the curve must add a point without changing the curve's shape, and take hold of it. Dragging must move a point with its
  handles, or one handle. The ends move only up and down.
- A drag must be worked out from the curve as it was when the pointer was pressed, so that going back gives that curve exactly. Selecting,
  showing and undoing must not change any number of the curve.
- Against a limit, what is dragged must slide along it. No other point may change. The moved point's own handles may become shorter, and
  keep their direction.
- The handles of a point must turn together until the user splits them, and be in line again after the user joins them. Splitting alone must
  move nothing.
- The handles of the selected point only are shown. Points and handles must be taken within 10 logical pixels, the closest first, and the
  curve within 7. A handle closer than 18 to its point must be drawn and taken at that distance.
- Delete must remove the selected point and never the edit then. An end must stay, and then nothing happens. With no point selected, Delete
  must remove the edit. Removing a point must undo what adding one does to its neighbors' handles.
- Escape must give back the curve from before a drag, and otherwise select no point.

([ADR-0141](../adrs/0141-a-drag-on-a-tone-curve-slides-along-its-limits-and.md))

## Opening a photo

The window must hold one photo at a time, from a raw file or a project. Opening another must close the first. A photo can be
opened with "Open…" in the File menu, by dropping a file on the window, with `cahun FILE`, or [from the Finder](#files-opened-from-the-finder).

- With no photo open, the window must show only an "Open…" button and the words "or drop a raw file or project here". It must
  not keep a list of recent files.
- The new file must be read and checked before the open photo is closed. If it cannot be opened, the open photo and its undo
  history must stay as they were.
- A project with [mistakes](projects.md#mistakes-in-projects) must ask what to do while the open photo stays. Opening another file, closing and quitting must drop the question, with
  nothing written.
- An error must appear in the middle of the window, name the file, say in plain words what is wrong, and stay until dismissed.
- When several files are opened together, only the first may be opened, and a warning must name the others.
- `cahun FILE` must take no preset.

([ADR-0093](../adrs/0093-the-window-holds-one-photo-and-opens-files-four.md))

## Opening panel

While a raw file has no project, the opening panel must take the place of the controls beside the photo. It must hold:

- A preset selector: "None" for the [starting chain](editing.md#starting-chain), each preset in the
  [presets folder](presets.md#presets-folder) by name, and "Choose a file…". The photo must be redrawn as soon as one is chosen.
- A "Start project" button and, if the raw file already has a project, one to carry on with it
  ([Starting a project](projects.md#starting-a-project)).

The user must be able to zoom, use the wipe and export without a project, but not edit.

The selector must start at the last preset used, and the photo must be shown with it from the start. "None" counts as a choice.

- Starting a project and exporting a raw file must remember the selector's choice, and
  [applying a preset](presets.md#applying-a-preset-to-an-open-project) must remember that preset. Trying presets in the
  selector, or opening a project, must not. A project or export must count only once its file exists.
- The choice must be kept after quitting, in the [settings file](#settings-file).
- If that preset has gone, the selector must show "None", with a warning that says why.
- While a preset is being read or a question about one is open, no project may be started and nothing exported. A raw file must not be developed
  before it is settled which preset it opens with.

([ADR-0094](../adrs/0094-an-opening-panel-offers-the-last-used-preset-and-a.md),
[ADR-0147](../adrs/0147-the-last-preset-used-is-written-once-a-project-or.md))

## Settings file

On macOS the settings file is `~/Library/Application Support/Cahun/settings.toml`. It is a TOML file that only `edit_files` may
read or write.

- It must hold only the last preset used: its file name, or its full path if it is outside the
  [presets folder](presets.md#presets-folder). That is one line, such as `last_preset = "Soft.toml"`. For "None", the file must be empty.
- Anything else in it, or more than 64 KiB, must count as damage.
- If it is missing, the preset selector must start at "None". If it is damaged, so must the selector, with a warning, and the
  next save must replace the file.
- If it cannot be written, a warning must say so.
- Until Cahun is released on another system, there must be no settings file and no presets folder there.

([ADR-0094](../adrs/0094-an-opening-panel-offers-the-last-used-preset-and-a.md),
[ADR-0108](../adrs/0108-the-last-preset-used-is-kept-in-a-toml-settings.md),
[ADR-0147](../adrs/0147-the-last-preset-used-is-written-once-a-project-or.md))

## Closing and quitting

- "Close Photo" (Cmd+W) must return to the window with no photo open. With none open, it must close the window.
- Closing the window, by any means, must quit Cahun. So must Cmd+Q.
- Closing a photo, opening another and quitting must first wait for the last [save](projects.md#saving), any running export and a
  [preset being saved](presets.md#saving-a-preset).
  They must also wait for a [snapshot](projects.md#snapshots) that is being restored. A name that was not entered is dropped.
  Quitting must also wait until the last preset used is written, but must go on if that fails. While an export runs, "Finishing the export…" must be shown, with a button to cancel it.
- After a failed export, or a preset, a copy or a snapshot that could not be saved or restored, none of them may go on by itself: the photo must stay open, and the error must be shown. If macOS asked, it must be
  told "no" at once.
- macOS must ask the window before Cmd+Q, Quit in the Dock's menu or logging out ends the program, and wait for its answer. The
  window must agree at once if nothing is pending, and otherwise when the work is done. `macos_platform` must leave winit's
  application delegate in place to do so.
- While the question about a preset's comments, about a snapshot's mistakes, or about the present state before a snapshot is restored, is open, macOS must be told "no" at once, and the window must end the program after the user's
  answer. "Cancel" must stop closing and quitting.
- After each upgrade of `iced`, a person must try every way of quitting with work pending.
- After a failed save, each of them must first ask as
  [Protecting the saved project](projects.md#protecting-the-saved-project) requires. If macOS asked, it must be told "no" at once, and
  the window must end the program after the user's decision.

([ADR-0097](../adrs/0097-closing-and-quitting-wait-for-saves-and-exports.md),
[ADR-0128](../adrs/0128-quitting-waits-by-extending-the-application.md),
[ADR-0132](../adrs/0132-after-a-failed-save-the-system-is-told-not-to-quit.md),
[ADR-0146](../adrs/0146-a-failed-export-stops-closing-and-quitting.md),
[ADR-0150](../adrs/0150-cahun-asks-before-a-saved-preset-replaces-a-file.md))

## Files opened from the Finder

`macos_platform` must receive the files that macOS asks Cahun to open, and pass their paths to the window. They are untrusted,
and must go through the same checks as a file chosen with "Open…". Several files sent at once count as opened together. macOS sends
files only to a Cahun that runs from its [app bundle](releases.md#app-bundle).

([ADR-0098](../adrs/0098-cahun-app-and-a-small-macos-crate-connect-cahun-to.md))

## Strip

The strip must show the sensor stage first, then every edit in the order it is applied, from left to right.

- Each step must show only its name and a picture of the image as it is after that step, plus the marks below.
- An edit that needs the user's input (`Edit::need`) must have a mark with words on its picture, which must be readable on every picture and beside the signs of a selected and of a
  skipped step. A skipped edit must have none. The strip must not ask what kind of edit it is.
- While there is such an edit, a button beside the strip must select the next one after the selected step in the order of the chain, and after the last the
  first, and scroll to it. It must do no more than [selecting a step](#undo) does, and must not change the size of the photo's area.
- A [skipped edit](editing.md#skipped-edits) must stay in its place, dimmed and marked "Skipped".
- The user must be able to move an edit by dragging it. The sensor stage cannot be moved or removed.
- Adding is offered at the end of the strip, where the new edit goes. Removing an edit needs no confirmation.
- While an edit is dragged, a line must show where it would land, and the strip must scroll when the pointer is held at one of its ends. Escape
  must leave the edit in its place.
- `editor_ui::strip` must decide what a place in the strip means, without drawing.
- The strip's pictures must be drawn with Cahun's own GPU code.

([ADR-0059](../adrs/0059-the-window-shows-the-edit-chain-as-a-strip-of.md),
[ADR-0135](../adrs/0135-the-strip-s-pictures-are-averaged-before-colors.md),
[ADR-0164](../adrs/0164-an-edit-that-needs-input-has-a-mark-on-its-picture.md))

## Wipe

The photo area must show a wipe: a vertical line with a handle, which the user drags. Left of it is the image as it is after the
selected step, and right of it the finished image.

- Both sides must use the finished image's angle and frame, so that they line up.
- It must start in the center for each photo, and keep its position when another step is selected.
- Its position must be a share of the part of the photo that is in view, so that it can be reached at every zoom level.
- A press on the line or its handle must take hold of it, and a press elsewhere of the photo. `editor_ui::wipe` must decide that, without
  drawing.
- While the user holds the line, and for 5 seconds after, the labels "at step" and "final image" must be in the top left and top right corner
  of the visible photo. A label that does not fit on its own side of the line must be left out.
- Both sides count as the same if no edit after the selected step has an effect (`Edit::has_effect`): each is skipped, has settings that
  change nothing, or is a compose edit, whose frame both sides have.
- It must be hidden when both sides would be the same, and while [compose](compose.md#composing-in-the-window) or the white
  balance picker is in use. The finished image is then shown alone, except as [compose](compose.md#compose-overlays) requires.

[Step pictures, histogram and wipe](preview.md#step-pictures-histogram-and-wipe) has what each side is made from.

([ADR-0060](../adrs/0060-a-wipe-compares-the-image-at-the-selected-step.md),
[ADR-0143](../adrs/0143-both-sides-of-the-wipe-are-always-made-from-the.md))

## Undo

Each finished adjustment must be one undo step: a control dragged and released, a value typed, a switch
turned, a point of a tone curve or a handle dragged (with adding the point, if the same press did), a neutral place picked, "As shot"
chosen, a [frame](compose.md#composing-in-the-window) dragged or used, its ratio chosen or swapped, its [guide](compose.md#guides) chosen, the photo turned by 90° or with the [protractor](compose.md#straightening), or an edit added, moved, removed, skipped or enabled again.

- Undo and redo must cover the sensor stage as well as the chain, and select the step they change.
- Selecting a step, zooming, moving the wipe, and taking up or leaving the picker must not be undo steps.
- The history must last until the photo is closed. Saving and exporting must not clear it, and a project must not hold it.
- [Restoring a snapshot](projects.md#snapshots) must be one undo step, and so must
  [applying a preset](presets.md#applying-a-preset-to-an-open-project).
- Every undo and redo must be saved like an adjustment. The history must not cover the export settings.
- Undo must first drop a number that was typed and not entered, and then do nothing else. During a movement, it must finish that and take it
  back.
- While the user types in a field, undo may only drop what was typed, and no shortcut may change the chain or reach the field as a letter.
- Selecting another step or changing the chain must take a typed number as entered, or drop it if it is not allowed.

([ADR-0061](../adrs/0061-undo-covers-each-finished-adjustment-until-the.md),
[ADR-0136](../adrs/0136-undo-first-finishes-a-movement-or-drops-typing-and.md))

## Drawing and color

- The photo must be drawn with Cahun's own GPU code inside the toolkit's window, from floating-point values.
- The window must show colors as sRGB, and must not change the image being edited to do so.
- For the [exact preview](preview.md#quick-and-exact-previews), the finished image must be brought into sRGB at full size, as
  [for an export](export.md#exported-color), and only then reduced in linear RGB, with the Catmull-Rom kernel widened to cover every
  pixel that is combined. A photo shown to fit must not be enlarged.
- The photo must lie on whole physical pixels, and each pixel of the reduced image must fill one of them. While the window changes
  size, the last reduced image may be stretched until the new one is ready.
- No code may set the color space of the window's surface, which macOS marks as sRGB itself. After each upgrade of `iced`, and for each
  new system or major version of macOS, a person must compare a photo with strong colors in the window with its exported TIFF on a
  wide-gamut screen.
- Text must use the operating system's own font. No font file may be bundled.

([ADR-0063](../adrs/0063-the-window-is-built-with-iced-and-shows-srgb.md),
[ADR-0124](../adrs/0124-the-window-fits-a-photo-to-srgb-first-and-then.md),
[ADR-0125](../adrs/0125-the-window-relies-on-macos-to-mark-its-surface-as.md))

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
