# ADR-0087 — The export panel shows which metadata is included and marks what may identify someone

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Exported metadata](../architecture/export.md#exported-metadata)

## Context

A project carries all of the photo's metadata, which may include location, names and serial numbers. #43 asked what the user should
be told (tag `privacy`). Projects are rarely shared beyond trusted colleagues. Exports are made to be given away.

## Decision

- The export panel shows which metadata the export will include, with a warning icon on each field that probably identifies
  someone and on each field Cahun does not understand.
- Saving a project gives no warning.
- Until fields can be flagged for inclusion ([ADR-0072](0072-an-export-holds-only-the-metadata-flagged-for.md)), the panel says that none is included.

## Alternatives considered

- **A notice when a photo is first saved as a project**: interrupts at the less risky moment, and does not suit constant saving.
- **Marking known fields only**: a block no public documentation explains was found to hold the camera's serial number
  ([ADR-0032](0032-photo-metadata-is-a-list-of-named-fields-defined.md)).

## Consequences

- Someone who shares a project shares its metadata without being told at that moment. The user guide must say so once projects are
  built.
- The list and its icons are built with the metadata interface.
