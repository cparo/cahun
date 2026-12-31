# ADR-0078 — Projects store sensor values uncompressed

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [Project layout](../architecture/projects.md#project-layout)

## Context

[ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md) calls for lossless compression of the sensor values, with the method left open. The patent policy covers
compression too ([ADR-0005](0005-expired-or-royalty-free-patents-may-be-implemented.md)). [Patent research](https://github.com/cparo/cahun/blob/research/project-file-compression-patents/docs/research/project-file-compressors-patents.md) (#45)
cleared no method: the wording of claims in force matches Deflate, Zstandard, and prediction from same-color neighbors as
designed. Its candidate search is unfinished.

## Decision

Every entry of a project is stored uncompressed, the sensor values as plain 16-bit numbers. This replaces "losslessly
compressed" in [ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md). The rest of that record stands.

## Alternatives considered

- **Byte splitting and Deflate**: about 27 to 31 MB on synthetic data, but Red Hat's and Microsoft's claims match Deflate's
  wording, and a Samsung patent is unclear on the splitting.
- **Same-color prediction and Deflate**: about 21 to 28 MB, but adds an ARRI patent in force to 2040. A design with the same
  neighbors for every pixel may avoid it, and would need its own claim check.
- **Legal advice first**: would hold up projects to save only disk space.

## Consequences

- A project takes about 50 MB, much the same as the uncompressed raw file it came from.
- Compression can be added later as a new `format_version`, once a person approves a method. Older projects would still open.
- Uncompressed entries let a save rewrite only the end of the file ([ADR-0083](0083-a-save-changes-a-copy-of-the-project-and-renames.md)).
