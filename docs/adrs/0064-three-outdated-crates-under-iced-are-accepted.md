# ADR-0064 — Three outdated crates under iced are accepted until iced drops them

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #38
- **Architecture:** [Dependency licences](../architecture/licensing.md#dependency-licences)

## Context

iced 0.14.0 ([ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md)) depends on crates that would fail
`cargo deny check` or that Rust warns about:

- `paste` ([RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html)) is unmaintained. It is a macro that
  runs only while compiling.
- `ttf-parser` ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html)) is unmaintained. It reads
  fonts.
- `block` 0.1.6 triggers rustc's `uninhabited_static` lint, which a future Rust version may turn into an error.

Neither advisory reports a vulnerability. The developer accepted all three for Debussy, which uses the same iced.

## Decision

- Both advisories may be ignored in `deny.toml`, by ID and with these reasons. The entries are added together with iced.
- `block` may stay in spite of its warning.
- `ttf-parser` may read only the system's fonts, never anything from a photo, preset or project.
- All three end when an iced release drops the crates. Any other advisory still fails the check.

## Alternatives considered

- **iced's development version**: moves to a newer graphics layer, but is unreleased and can still change.
- **Our own copies of the three crates**: more code to maintain, to silence warnings about code that works.
- **Another toolkit**: see ADR-0063.

## Consequences

- With the two exemptions, the check passes for macOS, Linux and Windows together, so CI's job does not change.
- Raising the pinned Rust toolchain could one day break the macOS build because of `block`. This decision is then
  reopened.
- Every iced upgrade must check whether the exemptions are still needed.
