# Presets

## Preset file format

A preset is a TOML file holding the sensor stage settings, the [export settings](export.md#export-settings) and a chain of
edits in order. It must leave out the positions of positioned edits
([Global and positioned edits](editing.md#global-and-positioned-edits)) and all [skipped edits](editing.md#skipped-edits).
Only `edit_files` may read or write it, using the `toml` and `serde` crates; `editor_core` must not depend on either.

Every preset names the version of its format in `format_version`. A preset saved by a released version
of Cahun must keep working in later ones (CLAUDE.md "Breaking Changes"), except where it uses something
[removed](editing.md#removing-released-edits) ([ADR-0018](../adrs/0018-presets-are-toml-files-read-and-written-with-toml.md)).

## Preset layout

A preset must have one `[sensor_stage]` table, then one `[[edit]]` block for each edit, applied from top to bottom. The
example shows every kind of value; its curve is the 100% [starting curve](editing.md#starting-chain).

```toml
format_version = 1

[sensor_stage]
white_balance = "as shot"       # or { temperature = 5600, tint = 8 }
fix_hot_pixels = { version = 1, enabled = true }
noise_reduction = { version = 1, amount = 0.4 }
demosaicing = { method = "markesteijn", version = 1 }

[[edit]]
type = "exposure"
version = 1
stops = 0.33

[[edit]]
type = "tone curve"
version = 1
chroma = 1
allow_falling = false
# Input and output, in stops relative to white
points = [
  { at = [-12, -12], right = [-7.90, -12] },
  { at = [-4.50, -5.45], left = [-7.40, -11.68], right = [-2.75, -1.69] },
  { at = [0.72, 0], left = [-0.58, 0], right = [1.72, 0] },
  { at = [4, 0], left = [3, 0] },
]

[[edit]]
type = "compose"
version = 1
ratio = "3:2"
guide = "golden ratio"
spiral = { quadrant = "lower right", direction = "clockwise", stretched = true }
```

- Names must be the words of `GLOSSARY.md`. Curve handles are positions on the curve's grid, not offsets.
- Only `format_version` and each edit's `type` are required. A setting left out takes its default for that
  [version](editing.md#edit-versions), and a version left out is 1. Without `demosaicing`, the default for the photo's
  sensor is used. Cahun must write every setting.
- `format_version` is a whole number that goes up only when the existing layout changes meaning, not when an edit is added.
- `1` and `1.0` must mean the same. Numbers must be written so that they read back exactly.
- `spiral` holds the options of a compose edit's [spiral](compose.md#guides), is only for the guide "golden ratio", and must be left out when there is no
  spiral. Each of its options may be left out.
- A compose edit's `angle`, `center` and `size` must be mistakes in a preset, and the message must say that they belong to one photo.
- A curve point whose handles the user split has `split = true`. Without it, handles up to 1° out of line must be accepted
  and used as written, and beyond that are a mistake.
- Presets must be saved as `.toml`, and read whatever the file is called. The file name is the preset's name.
- The window must ask before replacing a preset, and say so if the file's comments will be lost ([Saving a preset](#saving-a-preset)).

([ADR-0054](../adrs/0054-a-preset-lists-the-sensor-stage-settings-and-then.md))

## Export settings in presets

A preset must hold its [export settings](export.md#export-settings) in one `[export]` table and one table for each format:

```toml
[export]
format = "jpeg"                 # or "tiff"

[jpeg_export]
quality = 95
chroma_subsampling = "4:4:4"    # or "4:2:2", "4:2:0", "4:1:1"

[tiff_export]                   # no settings yet
```

- `format` is the format the window offers first. The command line must take the format from the output's name instead.
- Each format's settings must be used whenever that format is chosen, whatever `format` says.
- These tables and all their settings are optional when reading, and one left out takes its default. They must be saved
  before the first `[[edit]]` block.

([ADR-0073](../adrs/0073-export-settings-are-kept-for-each-format-and-saved.md))

## Mistakes in presets

A mistake is anything wrong with the preset whatever the photo: invalid TOML, a newer `format_version`, an unknown or
removed edit, setting, method or version, a wrong type, a value out of range, or a file over 1 MiB or 1,000 edits.

- All mistakes that can be found must be listed at once, each with its line, what is wrong and what is allowed. An unknown
  name or version must be said to come perhaps from a newer Cahun.
- Reading must ask the `toml` crate's own values for each setting by name, and must not use `serde`. The names asked for are the
  names allowed.
- When the TOML is invalid, only the first error on each line must be listed. An edit's settings must not be checked when its
  version is unknown.
- The command line must create no image and fail.
- The window must ask whether to skip every faulty edit or not use the preset. An edit with any mistake is skipped whole. A sensor stage
  setting with any mistake uses its default whole, and so does a faulty export setting. Where a newer version of a removed one exists, using it must be a third choice.
- The window may list only the first 200 mistakes, and must then say how many more there are.
- Not using a preset must return to the previous choice in the [opening panel](window.md#opening-panel), or to "None" when the
  photo is just being opened. In an open project it must change nothing.
- For invalid TOML, a newer `format_version` or a file over the limits, the preset must not be used, and the error must say why.
- Reading a preset must never change its file.

([ADR-0055](../adrs/0055-a-mistake-in-a-preset-stops-the-command-line-and.md), [ADR-0058](../adrs/0058-a-released-edit-setting-or-version-may-be-removed.md),
[ADR-0094](../adrs/0094-an-opening-panel-offers-the-last-used-preset-and-a.md),
[ADR-0112](../adrs/0112-presets-are-read-setting-by-setting-without-serde.md),
[ADR-0148](../adrs/0148-skipping-a-preset-s-mistakes-drops-faulty-edits.md))

## Fallbacks

Where a valid preset holds something that does not suit the photo, the rest must still be applied, with a warning on
standard error or in the window. The command line must still succeed.

- A demosaicing method for another sensor layout is replaced by the default for the photo's layout.
- Noise reduction, or a hot pixel fix, that does not cover the photo's layout is left out.
- The sensor stage must return its warnings with the image, as values that hold the text for the user. The command line and the
  window must both show that text.

([ADR-0054](../adrs/0054-a-preset-lists-the-sensor-stage-settings-and-then.md), [ADR-0055](../adrs/0055-a-mistake-in-a-preset-stops-the-command-line-and.md))

## Presets folder

On macOS the presets folder is `~/Library/Application Support/Cahun/Presets`. "Save Preset…" must suggest it, and "Show Presets
Folder" must open it in the Finder, and create it first if there is none. A preset kept anywhere else must work the same.

- Every visible file whose name ends in `.toml` must be listed, up to 1,000 of them among the folder's first 10,000 entries. If some are left
  out, the window must say so.
- Listing must open no file, and must not hold up the window. The folder must be read again each time the selector opens.

([ADR-0095](../adrs/0095-presets-are-listed-from-one-folder.md),
[ADR-0149](../adrs/0149-the-list-of-presets-has-limits-and-the-finder.md))

## Applying a preset to an open project

"Apply Preset…" in the File menu must replace the open project's sensor stage settings, whole edit chain and export settings.

- It must be one undo step, without confirmation. Undoing it must leave the export settings as the preset set them.
- When the preset has no compose edit, the project's own ones must be kept, skipped ones too, in their order at the end of the preset's chain. A
  project without any must get an as-shot one if the photo was cropped in the camera.
- No more edits may be added than a preset can hold.
- Only the ratios of the preset may be [turned to suit the photo](compose.md#ratios).

([ADR-0096](../adrs/0096-applying-a-preset-to-an-open-project-is-one-undo.md),
[ADR-0163](../adrs/0163-saved-presets-keep-the-ratio-and-guide-of-each.md))

## Saving a preset

"Save Preset…" in the File menu must save a preset made from the open project.

- It must hold the sensor stage settings, chain and export settings as they are when the save dialog closes. A control that still moves must be
  finished first. Where no demosaicing method was chosen, the default for the photo's sensor must be written.
- [Skipped edits](editing.md#skipped-edits) must be left out. Every other edit must stay in its place.
- A [compose edit](compose.md#compose-in-starting-chains-and-presets) must be saved with its ratio and its guide with the options, and never with its angle, center or
  size. The guide last used on the photo must be left out.
- Reading the preset again must give no mistake.
- It must not be an undo step, leave the project unsaved, or change the last preset used.
- The dialog must suggest the name `New preset.toml` in the [presets folder](#presets-folder), which must be created if there is none. If there
  can be none, it must suggest the project's folder.
- If the chosen name does not end in `.toml`, it must get that ending, and must then be free.
- What may be replaced, and how, must follow the rules [for exports](export.md#existing-files): only the file that was there when the dialog closed,
  a link itself, and never the open project or raw file.
- After the system's dialog, the window must ask once more only if the file that is replaced has comments or may have some. It may have some if it
  cannot be read, is over 1 MiB, or has a `#` and is not valid TOML. A `#` in quotes must not count.
- A preset over the limits for reading one must not be saved. A failed save must leave the old file as it was, and no incomplete file.

([ADR-0150](../adrs/0150-cahun-asks-before-a-saved-preset-replaces-a-file.md),
[ADR-0163](../adrs/0163-saved-presets-keep-the-ratio-and-guide-of-each.md))

## Presets on the command line

`cahun develop --preset PRESET FILE OUTPUT` must apply one preset, and `develop` without it the starting chain. For each edit
left out because it needs the user's input, one line on standard error must give its place in the chain, its type and what
it needs. The image must still be created, and the command succeed. The same goes for the edits of a project.

([ADR-0056](../adrs/0056-a-preset-is-applied-with-an-option-of-the-develop.md))
