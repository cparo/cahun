# Projects

## Project file

A project is one file that holds everything needed to go on editing a photo, without the raw file. It is a ZIP archive
with the extension `.cahun`. It holds the sensor values, all of the raw file's metadata, the project's current state and
its [snapshots](#snapshots).

The current state is everything the user can change: the sensor stage settings, the whole edit chain with positions and
[skipped edits](editing.md#skipped-edits), the last-used [guide](compose.md#guides) and the
[export settings](export.md#export-settings).

Opening a project must render it with the methods and [versions](editing.md#edit-versions) it records. A newer version of
Cahun must not change how it looks unless the user asks. A project saved by a released version must keep working in later
ones (CLAUDE.md "Breaking Changes"). The exception to both is something [removed](editing.md#removing-released-edits).

([ADR-0028](../adrs/0028-a-project-file-holds-the-sensor-values-with-the.md), [ADR-0073](../adrs/0073-export-settings-are-kept-for-each-format-and-saved.md))

## Project layout

Only `edit_files` may read or write a project. It must hold these entries, in this order:

| Entry | Holds |
|---|---|
| `project.toml` | `format_version`, which covers every entry, and what is needed to use the sensor values: size, crop, color filter layout, black and white levels, white balance levels, the camera's colors, dynamic range push, highlight room, orientation, and the aspect ratio set in the camera |
| `sensor_values` | The sensor values exactly as the camera recorded them, as 16-bit whole numbers, row by row, low byte first |
| `metadata.toml` | Every metadata field: its place, the identifier the raw file uses for it (such as tag `0xa431`), its name if Cahun knows it, and its value |
| `snapshots/0001.toml` and so on | One [snapshot](#snapshots) each: its name, its time with the offset from UTC, and the state it keeps |
| `edits.toml` | The current state |

- Every entry must be stored uncompressed ([ADR-0078](../adrs/0078-projects-store-sensor-values-uncompressed.md)).
- A state must use the tables of the [preset layout](presets.md#preset-layout), with three additions: positions, `enabled`
  for each edit, and the guide last used on the photo.
- Every metadata field must be kept whole, those Cahun does not understand included. The picture in the raw file's embedded
  preview must be left out.
- A project must not hold a developed image.
- `format_version` must go up when an entry is added or changes meaning, not when an edit is added.

([ADR-0081](../adrs/0081-a-project-puts-what-never-changes-first-and-keeps.md))

## Project entries

`project.toml` must hold exactly these names, all in the `[sensor_values]` table but the first:

```toml
format_version = 1

[sensor_values]
width = 6160                    # of the whole sensor, in pixels
height = 4032
crop = { top = 16, left = 16, width = 6000, height = 4000 }
color_filter_layout = ["RBGBRG", "GGRGGB", "GGBGGR", "BRGRBG", "GGBGGR", "GGRGGB"]
black_levels = [[1022, 1022, 1022, 1022, 1022, 1022], ...]    # 6 rows of 6, from the sensor's corner
white_level = 16382
white_balance = { red = 600.0, green = 300.0, blue = 500.0 }
xyz_to_camera = [[11434.0, -4948.0, -1210.0], [-3746.0, 12042.0, 1903.0], [-666.0, 1479.0, 5235.0]]
dynamic_range_push = 1.72       # in stops, as is the next
highlight_room = 1.72
turn = "none"                   # or "clockwise", "half", "counterclockwise": what makes the photo upright
aspect_ratio = { width = 3, height = 2 }    # set in the camera, before the turn
```

`metadata.toml` must hold one `[[field]]` block for each field:

```toml
[[field]]
place = "embedded preview"      # or "raw file", "sensor values", "maker fields", "embedded thumbnail", "unaccounted"
identifier = "Exif tag 0x829a"
name = "Exposure time (s)"      # only if Cahun knows it
fractions = [[10, 1000]]        # or text = "...", integers = [...], decimals = [...], data = "00ff"
```

- An identifier must name the kind of directory where a place has several. It must never change, and nothing but it and the place
  may be used to recognize a field. A name is only to show.
- `data` is bytes in hexadecimal. A decimal that is not a number must be its 64 bits in hexadecimal, as a text.
- `edits.toml` must not have a `format_version`, and must always name a demosaicing method that has a name.
- In a project, a compose edit must also have its `angle` in degrees, and if the user has [placed its frame](compose.md#placed-frame),
  `center = [x, y]` and `size = [width, height]`. One of these two without the other, a size that is not above 0 and a number that is not
  finite are mistakes. An edit without an `angle` has an angle of 0.
- The [guide last used](compose.md#guides) on the photo must be in a table of its own, with `guide` and `spiral` as a compose edit has them. It must be
  left out while there is none, and a preset must not have it:

  ```toml
  [last_guide]
  guide = "golden ratio"
  spiral = { quadrant = "lower right", direction = "clockwise", stretched = true }
  ```

- A snapshot must start with `name`, a text, and `time`, a date and time with its offset from UTC. Its state must follow, kept word
  for word. Snapshots are numbered from 0001 to 9999 in rising order, and numbers may be left out.
- Numbers must read back bit for bit. The same project must always give the same bytes.
- The limits are 1 GiB for the file, 2^26 sensor values, 64 MiB for the metadata, 2 MiB for a snapshot, and for the current state
  those of [a preset](presets.md#mistakes-in-presets). The number of values in the metadata and in all snapshots must be limited too.
  Every size must be checked before memory is reserved for it. Cahun must write nothing that it would refuse to read.

([ADR-0109](../adrs/0109-a-project-keeps-the-frame-as-the-user-placed-it.md),
[ADR-0129](../adrs/0129-a-project-names-every-part-of-its-entries-and.md))

## Starting a project

A raw file opens without a project, and the [opening panel](window.md#opening-panel) must offer to start one. No version of
Cahun may let a photo be edited in the window without one.

- **Start project:** the project must be saved at once, with the preset chosen in the panel applied. Its name must be the raw
  file's, such as `DSCF0001.cahun`, in the same folder.
- **That project already exists:** the panel must also offer to carry on with it, with its own edits and not the chosen preset.
  A new one must take the next free name, such as `DSCF0001-2.cahun`, and never replace a file, even one that appears meanwhile.
- **The folder cannot be written to:** the system's save dialog must ask where to put it, and the place must follow the rules for
  [Save As](#saving).

([ADR-0082](../adrs/0082-the-window-asks-to-start-a-project-and-then-saves.md), [ADR-0094](../adrs/0094-an-opening-panel-offers-the-last-used-preset-and-a.md),
[ADR-0107](../adrs/0107-the-first-controls-wait-for-projects.md))

## Saving

The window must save the open project by itself, in the background, after each finished adjustment
([Undo](window.md#undo)), and after a change to its guide, export settings or snapshots.

- Changes made during a save must go into the next one. Closing must wait for the last save.
- Opening a project without changing it must write nothing.
- **Save** must save at once. **Save As** must write a copy, snapshots included, and go on in that copy, with the undo history.
- For Save As, the rules for [existing files](export.md#existing-files) must decide what may be replaced, and the raw file must never be.
  A name that does not end in `.cahun` must get that ending and be free.
- Choosing the open project's own file must be an ordinary save. Its own file is the one with its name in its folder, or the one that the
  opened link leads to. Any other link to it must be replaced itself.
- A change that is not finished when the place is chosen must go only into the copy. The first project must stay as at its last save.
- If the copy cannot be written, an error must say so, and the window must go on in the first project and save there what is not saved yet.
- There is no command to go back to the last saved state, and no question about unsaved changes unless a save has failed.

([ADR-0082](../adrs/0082-the-window-asks-to-start-a-project-and-then-saves.md),
[ADR-0161](../adrs/0161-save-as-takes-unsaved-changes-along-and-a-failed.md))

## Protecting the saved project

A save must leave either the old project or the complete new one, whatever interrupts it.

- It must copy the old project to a new file in the same folder with the standard library's `fs::copy`, change the copy,
  flush it to disk, and rename it over the old one. The copy's name must be free and unlikely to result in a collision. If the project was opened through a link, the file the link points to
  must be replaced, not the link.
- Only the entries that changed, and what follows them, should be written. The result must be the same as writing the whole
  file, so the whole project must be compared with the copy.
- A project that may not be written, such as one locked in the Finder, must not be copied. The save fails.
- The permissions, Finder tags and creation date must be kept on APFS. On other file systems the creation date may be lost.
- Before each save, Cahun must check that the file is as it last left it. If it has changed or gone, Cahun must ask before
  replacing or creating it. It must check again just before renaming. A file that was only touched does not count as changed.
- A failed save must leave the old project as it was, and no incomplete file. A failure to flush counts as a failed save.
- After one, editing must go on. A warning must stay until a save succeeds, and offer Save As. Each later change must try
  again. Closing the photo must then ask whether to save elsewhere, close without saving, or cancel.

([ADR-0083](../adrs/0083-a-save-changes-a-copy-of-the-project-and-renames.md),
[ADR-0131](../adrs/0131-a-save-writes-only-what-differs-in-a-copy-that-is.md))

## Snapshots

A snapshot is a named copy of the project's current state, kept in the project. The File menu must offer "Create Snapshot"
and "Restore Snapshot".

- The name must be the local date and time unless the user types another. Two snapshots may share a name, so the list must
  also show when each was taken.
- Restoring must let the user choose a snapshot, and replace the whole current state with it, as one undo step.
- If the current state is not exactly the same as some snapshot, restoring must first ask whether to take a snapshot of it,
  restore anyway, or cancel.
- The user must be able to rename and delete snapshots in the same place. Deleting must ask first.
- Creating, renaming and deleting snapshots must not be undo steps. Restoring a snapshot must not change it.
- Two states are exactly the same only if `edit_files` would write the same text for both.
- The window must hold the snapshots and save them with the state, in the same save. Renaming one must change nothing but its name in
  the project.
- Reading, comparing and finding out the time must not hold up the window.
- A name can be empty and have any character. The user can type 200 characters. The window must show at most 60, on one line, without control
  characters and those that change the direction of text (`editor_core::printable`).
- The list must show the newest first, and lay out only the rows near those in view.
- Names and times must be stored in the project only, and go to no log.

([ADR-0084](../adrs/0084-a-snapshot-keeps-a-named-state-inside-the-project.md),
[ADR-0160](../adrs/0160-snapshots-stay-whole-in-memory-and-are-compared-as.md))

## Mistakes in projects

What counts as a mistake is the same as [in a preset](presets.md#mistakes-in-presets), and all of them must be listed at once.

- **An edit, setting or version that is unknown, removed or invalid:** the window must ask whether to skip every faulty edit,
  use the current version where there is one, or cancel. Skipping a faulty sensor stage setting uses its default.
- Before going on, it must keep the state as it was loaded, word for word, in a snapshot named "contains unrecognized edits
  which were ignored on load", or "contains edits which were updated on load" if current versions were used.
- That snapshot must be saved in the same save as the state that the user goes on with. Nothing may be written, and the open photo must stay as it was, until
  the user has answered. "Cancel" must leave it so.
- "Use Current Versions" must be offered only if a faulty part has a version that was [removed](editing.md#removing-released-edits) and a current one. What is faulty all
  the same must be skipped, and the question must say so.
- If no snapshot can keep the state, because the project would be over a limit or the state has `name` or `time` outside its tables, the project must be refused, with the reason and the mistakes.
- The question must list every mistake, at most 200 at a time.
- A snapshot's own mistakes must be reported only when it is restored, with the same choices, before any question about the current state. The snapshot must stay as it is.
- **Damage, invalid TOML or a newer `format_version`:** the project must not be opened, and the error must say why. An entry
  that is missing, repeated, unexpected, compressed, overlapping another or of the wrong size counts as damage, as does a
  wrong checksum, and any missing, unknown or wrong name in `project.toml` or `metadata.toml`.
- No error may repeat a project's metadata.

([ADR-0085](../adrs/0085-a-project-with-edits-cahun-cannot-use-opens-after.md),
[ADR-0162](../adrs/0162-a-project-with-faulty-edits-is-kept-whole-before.md))

## Projects on the command line

`cahun develop` must accept a project in place of a raw file, and use its current state and export settings.

- Any mistake in the current state must create no image and fail.
- A file is taken for a project if its name ends in `.cahun`, in capitals or not.
- `--preset` with a project is an error.
- The command line must not create or change a project.

([ADR-0086](../adrs/0086-the-develop-command-accepts-a-project.md))
