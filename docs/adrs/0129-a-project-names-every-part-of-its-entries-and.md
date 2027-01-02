# ADR-0129 — A project names every part of its entries and refuses what it does not know

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #113
- **Architecture:** [Project entries](../architecture/projects.md#project-entries)

## Context

[ADR-0081](0081-a-project-puts-what-never-changes-first-and-keeps.md) lists a project's entries and what each holds, but not the
names and units in them. Files will depend on these. A project can come from anyone, so what is unclear or too large has to be
refused, not guessed.

## Decision

- **`project.toml`** holds `format_version` and one `[sensor_values]` table. All of its names are required. The camera's colors are
  the matrix from CIE XYZ to camera colors, as `raw_import` gives it, and not the matrices computed from it.
- **Identifiers** of metadata fields include the kind of directory where one place has several: "Exif tag 0xa431",
  "GPS tag 0x0002". A tag alone could mean two things, and a field unknown today could not be recognized later.
- **Metadata values** are stored under the name of their kind: `text`, `integers`, `fractions`, `decimals` or `data`, which is in
  hexadecimal. A decimal that is not a number is stored as its 64 bits, since TOML would lose them.
- **`edits.toml`** has no `format_version`, as that of `project.toml` covers it. The demosaicing method is always written, so that
  a later default does not change the photo.
- **A snapshot** starts with `name` and `time`, and its state follows word for word. Snapshots are numbered from 0001 to 9999 in
  rising order, and a number may be left out. Only the name, the time and valid TOML are checked on opening.
- **Anything else in `project.toml` or `metadata.toml` counts as damage**, so adding a name there raises `format_version`. An error
  about metadata gives the line but never repeats the content, which can be private.
- **Limits:** 1 GiB for the file, 2^26 sensor values, 64 MiB and a million separators of TOML for the metadata, 2 MiB for a snapshot
  and ten million separators for all of them, and the limits of presets for the current state. Cahun writes nothing over them.
- Entries have no date, so that the same project always gives the same bytes.

## Alternatives considered

- **The directory as a name of its own beside the identifier**: one more name that means nothing for most places.
- **Metadata values without their kind**: a text, bytes and a number that is not one could not be told apart.
- **Renumbering snapshots when one is deleted**: possible with this format too, but not required.
- **Ignoring unknown names in `project.toml`**: an older Cahun would show a photo wrongly without saying so.
- **Limiting only the file's size**: 2 MiB of TOML can take over 100 MB of memory once it is read, so a file of 1 GiB took 4.5 GB.

## Consequences

- A raw file with more metadata than the limit cannot become a project. That of an X-E3 photo takes about 170 KB.
- The type a raw file gives a number, and the zeros that end a text, are not kept.
- The limits can be raised later without a new `format_version`, but older versions of Cahun would refuse the larger files.
- Each entry's sizes follow it in the archive, as `rawzip` writes them. Programs that read ZIP archives from their start, without
  the list of entries at the end, may fail to unpack a project.
