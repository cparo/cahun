# ADR-0024 — Each edit setting's range and default is defined once in the core

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Edit settings](../architecture/crates.md#edit-settings)

## Context

An edit setting such as exposure appears in four places: a control in the window, a preset file, the
command line and the user guide. If each had its own idea of the allowed values, they would drift apart.

## Decision

`editor_core` defines the range and default of every edit setting. The window, the command line,
preset checking and the user guide all follow that definition.

## Alternatives considered

- **Ranges in the interface, wider limits in the core** — a preset could then hold a value that no
  control can show.
- **Ranges in the preset format** — the core would depend on a file format to know its own limits.

## Consequences

- Changing a range affects every place at once, including which presets are valid. Narrowing one after a
  release is a breaking change, and changing a default may change how existing presets render.
- The user guide is written by hand, so it follows the definition only as well as it is kept up to date.
