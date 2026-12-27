# ADR-0014 — Cahun targets macOS on Apple silicon first and keeps an MSRV of 1.90

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Target platforms and Rust versions](../architecture/tooling.md#target-platforms-and-rust-versions)

## Context

The [product brief](../product/README.md#what-will-they-run-it-on) puts macOS on Apple silicon in the
initial release, and Linux and Windows on x86-64 later. CI, the dependency audit and the Rust
versions have to follow from that. The template came with an MSRV of 1.90, a development toolchain
pinned to 1.99.1, and an audit that also covered Intel Macs.

## Decision

- The first release ships for macOS on Apple silicon only.
- CI builds and tests on macOS, Linux and Windows from the start.
- `cargo deny` audits those three targets, and no longer Intel Macs.
- The MSRV stays at 1.90 until a dependency or feature the project wants needs a newer one. It is then
  raised, with a new ADR.
- The development toolchain moves to 1.101.0, the current stable release.

## Alternatives considered

- **CI on macOS only until the later platforms ship** — faster, but code that only works on macOS
  would build up unnoticed.
- **Releasing for all three systems at once** — nobody is yet able to test the application properly
  on Linux or Windows.
- **No separate MSRV, supporting only the pinned toolchain** — simpler, with fewer CI jobs, but
  anyone building from source would need a very recent compiler.
- **Staying on 1.99.1 until 1.101 has aged** — avoids early bugs in a release five days old, but
  the upgrade is cheapest while there is little code, and formatting, clippy and the tests pass on it.

## Consequences

- Every change must build on Linux and Windows, though no release ships there yet.
- Graphics and interface crates often need recent compilers, so choosing one may soon raise the MSRV.
- `RELEASE_TARGETS` and the release workflow still list all three systems. Onboarding issue
  `09-release-pipeline` settles them.
