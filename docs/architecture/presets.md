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
saturation = 0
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
```

- Names must be the words of `GLOSSARY.md`. Curve handles are positions on the curve's grid, not offsets.
- Only `format_version` and each edit's `type` are required. A setting left out takes its default for that
  [version](editing.md#edit-versions), and a version left out is 1. Without `demosaicing`, the default for the photo's
  sensor is used. Cahun must write every setting.
- `format_version` is a whole number that goes up only when the existing layout changes meaning, not when an edit is added.
- `1` and `1.0` must mean the same. Numbers must be written so that they read back exactly.
- A curve point whose handles the user split has `split = true`. Without it, handles up to 1° out of line must be accepted
  and used as written, and beyond that are a mistake.
- Presets must be saved as `.toml`, and read whatever the file is called. The file name is the preset's name.
- The window must ask before replacing a preset, and say so if the file's comments will be lost.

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
- The command line must create no image and fail.
- The window must ask whether to skip every faulty edit, ignore the preset and use the starting chain, or cancel opening the
  photo. Skipping a faulty sensor stage setting uses its default. Where a newer version of a removed one exists, using it must be a
  fourth choice.
- For invalid TOML, a newer `format_version` or a file over the limits, only ignoring and canceling may be offered.
- Reading a preset must never change its file.

([ADR-0055](../adrs/0055-a-mistake-in-a-preset-stops-the-command-line-and.md), [ADR-0058](../adrs/0058-a-released-edit-setting-or-version-may-be-removed.md))

## Fallbacks

Where a valid preset holds something that does not suit the photo, the rest must still be applied, with a warning on
standard error or in the window. The command line must still succeed.

- A demosaicing method for another sensor layout is replaced by the default for the photo's layout.
- Noise reduction, or a hot pixel fix, that does not cover the photo's layout is left out.

([ADR-0054](../adrs/0054-a-preset-lists-the-sensor-stage-settings-and-then.md), [ADR-0055](../adrs/0055-a-mistake-in-a-preset-stops-the-command-line-and.md))

## Presets on the command line

`cahun develop --preset PRESET FILE OUTPUT` must apply one preset, and `develop` without it the starting chain. For each edit
left out because it needs the user's input, one line on standard error must give its place in the chain, its type and what
it needs. The image must still be created, and the command succeed.

([ADR-0056](../adrs/0056-a-preset-is-applied-with-an-option-of-the-develop.md))
