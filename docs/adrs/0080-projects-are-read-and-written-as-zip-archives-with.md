# ADR-0080 — Projects are read and written as ZIP archives with rawzip

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code)

## Context

A project is a ZIP archive ([ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md)) whose entries are uncompressed ([ADR-0078](0078-projects-store-sensor-values-uncompressed.md)). It may come from someone
else, so it is untrusted input. [Research](https://github.com/cparo/cahun/blob/research/project-file-storage/docs/research/project-file-storage.md) compared the crates (#30).

## Decision

`edit_files` uses `rawzip`, pinned to 0.5.3 (MIT, minimum Rust 1.85).

## Alternatives considered

- **`zip`**: far more widely used, but heavier, and most of what it adds is compression and encryption that Cahun does not use.
  It depends on `crc32fast`, whose fast path on x86-64 processors matches an Intel patent in force to 2029.
- **Building it**: small for uncompressed entries, but reading damaged archives safely would be ours to get right.

## Consequences

- It adds no other crate and no `unsafe` code. Its checksum is computed from tables, without the patented speedup.
- It is young and little known. The file is an ordinary ZIP archive, so the crate can be replaced without changing the format.
- It leaves to Cahun the checks for size, checksum, and repeated, overlapping or unexpected entries.
