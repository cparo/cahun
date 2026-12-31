# ADR-0088 — The local date and time come from jiff

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #43
- **Architecture:** [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code)

## Context

A snapshot is named by the local date and time unless the user names it ([ADR-0084](0084-a-snapshot-keeps-a-named-state-inside-the-project.md)). Rust's standard library has no time zones.

## Decision

`cahun` uses `jiff`, pinned to 1.1.1 (MIT or Unlicense, minimum Rust 1.85), with only the features needed to read the system's time
zone. Tried on Rust 1.90, it gave the right local time and passed the repository's licence check. `edit_files` receives the time,
and stores it with its offset from UTC.

## Alternatives considered

- **`chrono`**: adds five crates on macOS, against two.
- **`time`**: adds seven.
- **UTC without a crate**: the names would look wrong to the user.
- **Asking the operating system directly**: needs `unsafe` and a platform crate.

## Consequences

- Adds `jiff` and `jiff-core`.
