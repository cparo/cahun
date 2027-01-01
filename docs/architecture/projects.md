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
  for each edit, and the guide.
- Every metadata field must be kept whole, those Cahun does not understand included. The picture in the raw file's embedded
  preview must be left out.
- A project must not hold a developed image.
- `format_version` must go up when an entry is added or changes meaning, not when an edit is added.

([ADR-0081](../adrs/0081-a-project-puts-what-never-changes-first-and-keeps.md))

## Starting a project

A raw file opens without a project, and the [opening panel](window.md#opening-panel) must offer to start one. No version of
Cahun may let a photo be edited in the window without one.

- **Start project:** the project must be saved at once, with the preset chosen in the panel applied. Its name must be the raw
  file's, such as `DSCF0001.cahun`, in the same folder.
- **That project already exists:** the panel must also offer to carry on with it, with its own edits and not the chosen preset.
  A new one must take the next free name, such as `DSCF0001-2.cahun`.
- **The folder cannot be written to:** the system's save dialog must ask where to put it.

([ADR-0082](../adrs/0082-the-window-asks-to-start-a-project-and-then-saves.md), [ADR-0094](../adrs/0094-an-opening-panel-offers-the-last-used-preset-and-a.md),
[ADR-0107](../adrs/0107-the-first-controls-wait-for-projects.md))

## Saving

The window must save the open project by itself, in the background, after each finished adjustment
([Undo](window.md#undo)), and after a change to its guide, export settings or snapshots.

- Changes made during a save must go into the next one. Closing must wait for the last save.
- Opening a project without changing it must write nothing.
- **Save** must save at once. **Save As** must write a copy, snapshots included, and go on in that copy.
- There is no command to go back to the last saved state, and no question about unsaved changes unless a save has failed.

([ADR-0082](../adrs/0082-the-window-asks-to-start-a-project-and-then-saves.md))

## Protecting the saved project

A save must leave either the old project or the complete new one, whatever interrupts it.

- It must copy the old project to a new file in the same folder with the standard library's `fs::copy`, change the copy,
  flush it to disk, and rename it over the old one. If the project was opened through a link, the file the link points to
  must be replaced, not the link.
- Only the entries that changed, and what follows them, should be written. The result must be the same as writing the whole
  file.
- The permissions, Finder tags and creation date must be kept on APFS. On other file systems the creation date may be lost.
- Before each save, Cahun must check that the file is as it last left it. If it has changed or gone, Cahun must ask before
  replacing or creating it.
- A failed save must leave the old project as it was, and no incomplete file. A failure to flush counts as a failed save.
- After one, editing must go on. A warning must stay until a save succeeds, and offer Save As. Each later change must try
  again. Closing the photo must then ask whether to save elsewhere, close without saving, or cancel.

([ADR-0083](../adrs/0083-a-save-changes-a-copy-of-the-project-and-renames.md))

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

([ADR-0084](../adrs/0084-a-snapshot-keeps-a-named-state-inside-the-project.md))

## Mistakes in projects

What counts as a mistake is the same as [in a preset](presets.md#mistakes-in-presets), and all of them must be listed at once.

- **An edit, setting or version that is unknown, removed or invalid:** the window must ask whether to skip every faulty edit,
  use the current version where there is one, or cancel. Skipping a faulty sensor stage setting uses its default.
- Before going on, it must keep the state as it was loaded, word for word, in a snapshot named "contains unrecognized edits
  which were ignored on load", or "contains edits which were updated on load" if current versions were used.
- A snapshot's own mistakes must be reported only when it is restored, with the same choices.
- **Damage, invalid TOML or a newer `format_version`:** the project must not be opened, and the error must say why. An entry
  that is missing, repeated, unexpected, compressed, overlapping another or of the wrong size counts as damage, as does a
  wrong checksum.

([ADR-0085](../adrs/0085-a-project-with-edits-cahun-cannot-use-opens-after.md))

## Projects on the command line

`cahun develop` must accept a project in place of a raw file, and use its current state and export settings.

- Any mistake in the current state must create no image and fail.
- `--preset` with a project is an error.
- The command line must not create or change a project.

([ADR-0086](../adrs/0086-the-develop-command-accepts-a-project.md))
