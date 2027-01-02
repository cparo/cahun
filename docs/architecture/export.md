# Export

## Export formats

`image_export` must write JPEG and 16-bit TIFF files. The ending of the output's name must choose the format: `.jpg` or
`.jpeg`, `.tif` or `.tiff`. Any other ending is an error.

- JPEG files must be baseline, not progressive. TIFF files must be uncompressed.
- No dithering may be added when values are rounded.

([ADR-0073](../adrs/0073-export-settings-are-kept-for-each-format-and-saved.md))

## Export settings

The export settings are the format to offer first and the settings of each format:

| Format | Setting | Range | Default |
|---|---|---|---|
| JPEG | quality | 1 to 100 | 95 |
| JPEG | chroma subsampling | `4:4:4`, `4:2:2`, `4:2:0`, `4:1:1` | `4:4:4` |
| TIFF | none yet | | |

- The format to offer first is JPEG by default.
- When a format is chosen, its own settings must apply. Choosing another format must not change them.
- `editor_core` must define the range and default of each export setting, once, as it does for
  [edit settings](crates.md#edit-settings).
- Subsampling must average the color of the pixels it combines.
- Presets and projects must hold the export settings ([Export settings in presets](presets.md#export-settings-in-presets)).
- `cahun develop` must take `--quality` and `--chroma-subsampling`, which override the preset for that run. With a TIFF output,
  either option is an error, but a preset's JPEG settings are not.

([ADR-0073](../adrs/0073-export-settings-are-kept-for-each-format-and-saved.md))

## Exported color

- Every exported file must be sRGB and embed an sRGB color profile. `image_export` must build that color profile from the
  published ICC and sRGB standards, without a bundled file or a crate. It must be ICC version 4.4, give sRGB's tone encoding
  as a formula, and be the same in every file.
- A color outside sRGB must have its chroma lowered only until it just fits, as
  [Working color space](editing.md#working-color-space) requires.

([ADR-0071](../adrs/0071-exports-are-srgb-with-a-color-profile-that-cahun.md),
[ADR-0115](../adrs/0115-the-color-profile-is-icc-version-4-4-with-srgb-s.md))

## Exported metadata

An export must hold only what is needed to show the picture correctly, plus the metadata fields flagged for inclusion. No
field can be flagged yet, so only the color profile is written. Orientation is not needed, since photos are already
[upright](compose.md#orientation).

The export panel must show which of the photo's metadata the export will include. While no field can be flagged, it must say
that none is. Once fields can be flagged:

- it must list every one that will be included;
- a warning icon must mark each that probably identifies someone, such as a location, name, serial number or date, and each
  that Cahun does not understand.

Saving a project must not warn about the metadata it holds.

([ADR-0072](../adrs/0072-an-export-holds-only-the-metadata-flagged-for.md), [ADR-0087](../adrs/0087-the-export-panel-shows-which-metadata-is-included.md))

## Existing files

- The command line must never replace a file, and has no option to do so.
- The window may replace a file once the user has confirmed it in the system's save dialog. Only the file that is there when the dialog
  closes counts as confirmed, and only while its identity, length and time of last change stay the same. That must be checked
  again right before it is replaced. If there was none, or something that is not a file, the name must be free.
- If the chosen name does not end as the format's files do, it must get the format's first ending, and must then be free.
- A link that the user confirmed must be replaced itself, and not its target.
- An export must never replace the raw file or project that is open, even when reached through a link or another name. Nor may it
  replace the raw file that the open project was started from in the same window. Files must be recognized by what the
  system knows them by (`macos_platform::file_id`), and not by their paths alone.
- The new file must be complete before it takes the old one's place. A failed export must leave the old file as it was, and
  no incomplete file.
- `image_export` must write each file under a temporary name in the same folder, and give it its own name only once it is
  complete.

([ADR-0074](../adrs/0074-only-the-window-may-replace-a-file-and-only-after.md),
[ADR-0144](../adrs/0144-an-export-replaces-only-the-file-that-was-there.md))

## Exporting from the window

- Export must first show a panel of Cahun's own with the format, its settings and the
  [metadata to be included](#exported-metadata), then the system's save dialog.
- The suggested name must be the opened file's name without its ending, then `-export` and the format's ending, such as
  `DSCF0001-export.jpg`, in the opened file's folder.
- The export settings must belong to the open photo. They start from its preset or project, or else the defaults, and last
  until it is closed. The next photo must not take them over.
- Changing them must not be an undo step.
- The window and the command line must create images with the same function, `develop::create` in `cahun`, which starts from the sensor
  values and the state. It must be given no image that was made for the window.
- An export must have a copy of the state as it is when the user has chosen the place. Later changes must not reach it.
- It must run in the background with `Workers::in_background`, half as many threads as the processor has cores for, and must wait
  while a quick preview is made ([Where processing runs](preview.md#where-processing-runs)). Only one may run at a time. What it needs while it runs does not count toward the [limit for an open photo](preview.md#memory).
- A sign over the photo must say that an export runs, with a button to cancel it. Canceling must take effect in every step, also while
  the file is written. An export that is canceled too late must be named in a warning.
- After a failed export the window must say why. If it was to close the photo, open another or quit after the export, it must not
  ([Closing and quitting](window.md#closing-and-quitting)).

([ADR-0073](../adrs/0073-export-settings-are-kept-for-each-format-and-saved.md), [ADR-0074](../adrs/0074-only-the-window-may-replace-a-file-and-only-after.md),
[ADR-0145](../adrs/0145-an-export-starts-from-the-sensor-values-on-half-of.md))
