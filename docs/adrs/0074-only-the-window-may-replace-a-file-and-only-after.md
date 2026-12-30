# ADR-0074 — Only the window may replace a file and only after confirmation

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #40
- **Architecture:** [Existing files](../architecture/export.md#existing-files)

## Context

An export must never overwrite its source ([ADR-0019](0019-six-domain-constraints-govern-every-change.md)), but nothing said what
happens to other existing files. A camera can record a raw file and a JPEG together, so `DSCF0001.JPG` often sits beside
`DSCF0001.RAF`. Mac disks usually ignore case in names.

## Decision

- The command line refuses to replace any file, with no option to override that.
- The window replaces a file once the user has confirmed it in the system's save dialog.
- Neither ever replaces the open raw file or project, even through a link or another name.
- A new file is written in full before it takes the old one's place.
- The window suggests the opened file's name with `-export` added, such as `DSCF0001-export.jpg`.

## Alternatives considered

- **An option to replace files from the command line**: a script can delete the old file first, and an option can be added
  later without breaking anything.
- **Never replacing files in the window**: tedious when exporting the same photo again.
- **Suggesting the photo's name unchanged**: invites replacing the camera's own JPEG.
- **Adding `-edited`**: the developer preferred `-export`.

## Consequences

- Exporting again from a script takes an extra step.
- Replacing a file needs room on the disk for both versions for a moment.
