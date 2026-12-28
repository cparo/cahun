# ADR-0028 — A project file holds the sensor values with the edits

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** #15
- **Architecture:** [Project file](../architecture/projects.md#project-file)

## Context

A preset leaves out positions, so it cannot bring back a photo's own edits. The user needs to close a
photo and carry on later, with everything kept together.

## Decision

A project is one ZIP file (`.cahun`) with the sensor values, all the metadata, and the settings and edit
chain as TOML. The sensor values are the camera's integers, losslessly compressed. The demosaicing method
used is recorded.

## Alternatives considered

- **A small settings file beside the photo** — tiny, but easily separated from the photo by a move or a
  rename.
- **Storing the demosaiced RGB image** — opens without demosaicing, but fixes the sensor stage's settings
  for good, and is about 144 MB at 16 bits before compression, against about 42 MB for sensor values.
- **Storing normalized sensor values** — ready to use, but no longer exact, and harder to compress.
- **Embedding the raw file itself** — keeps everything, but opening a project would depend on
  the camera's file format.
- **A database of edits** — one more thing to back up, and out of step with files moved in Finder.

## Consequences

- Each project repeats the photo's pixel data on disk.
- Opening one demosaics again. That time has not been measured; a cached RGB copy can be added if it is
  too long (#15).
- Cahun must keep each demosaicing method it has released for as long as projects use it.
- A project carries the photo's metadata, such as the camera's serial number, to whoever it is shared
  with.
