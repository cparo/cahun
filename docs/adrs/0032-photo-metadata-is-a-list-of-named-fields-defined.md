# ADR-0032 — Photo metadata is a list of named fields defined in the core

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2026-12-27
- **Issue:** #7
- **Architecture:** [Metadata](../architecture/raw-import.md#metadata)

## Context

`raw_import` reads metadata and `cahun` displays it. Export and project files will need it later, and I/O
crates may share only types defined in the core
([ADR-0016](0016-file-crates-stay-independent-and-third-party-types.md)). A person reviews the result
before a photo becomes public, so an incomplete list must not look complete
([ADR-0021](0021-raw-import-reads-and-displays-metadata-from-the.md)). In the X-E3 files examined,
a 22 KB block that no public documentation we found explains held a second copy of the camera's serial
number and the date.

## Decision

- `editor_core` defines metadata as a list of fields. Each has the place it was found, a display name or an
  "unknown" label, and a value.
- `raw_import` accounts for every byte of the file. Bytes that no header covers are listed as unknown too,
  except for zeros.
- Damaged metadata makes the whole read fail. No partial list is returned.
- The names of Fujifilm's fields come from ExifTool's published tag list. A field missing from it, or
  explained there only in part, stays unknown.

## Alternatives considered

- **A struct with one member for each fact** (camera, exposure time, and so on) — easier to use from code,
  but has no room for unknown fields or for two places that disagree.
- **Defining the types in `raw_import`** — export and project files could not use them.
- **Listing only unknown fields, not uncovered bytes** — would have missed over 50 KB in each preview examined.
- **Returning what was read before the damage** — a reviewer could take it for everything.

## Consequences

- Code that needs one particular fact, such as export, will need a way to find it that does not depend on
  the display name. That is left until export is built.
- Most of Fujifilm's codes are shown as numbers, without their meaning.
- A file with one damaged field shows no metadata at all.
- The display searches unknown data for plain text only. Encoded or compressed text shows as bytes.
