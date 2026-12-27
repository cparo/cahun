# ADR-0016 — File crates stay independent and third-party types stay inside their crate

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Dependency rules](../architecture/crates.md#dependency-rules)

## Context

The crate tiers let a crate depend on others of its own kind, so the file crates could come to depend
on each other. The raw import approach in particular may be replaced, and that should not disturb
the rest of the application.

## Decision

- I/O crates must not depend on each other, for tests included. They share only types defined in core
  crates. `cargo xtask check` enforces this.
- No crate's public interface may show a type from a third-party crate. Review enforces this.

## Alternatives considered

- **The tier rules alone** — they prevent cycles, but not a change to one file format reaching
  another.
- **Third-party types allowed in interfaces** — saves some conversion code, but replacing a library
  would then change every crate that uses the interface.
- **An automated check for third-party types** — it would need a tool that understands public
  interfaces, which is not worth its cost yet.

## Consequences

- A type that two I/O crates both need must go in a core crate.
- Crates convert between a library's types and Cahun's own. For full-size images, the conversion must
  not become a costly copy.
- The second rule holds only as well as reviews apply it.
