# ADR-0066 — Common actions have shortcuts but full keyboard control is not promised

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #38
- **Architecture:** [Keyboard](../architecture/window.md#keyboard)

## Context

iced ([ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md)) has no screen reader support, and most of its
controls cannot be reached from the keyboard. How much of that to add ourselves affects every control in the window.

## Decision

- Common actions, such as undo and redo, have keyboard shortcuts.
- Every numeric edit setting accepts a typed value.
- The first release does not promise that every control works from the keyboard, or support screen readers.

## Alternatives considered

- **Full keyboard control from the first release**: cheaper to build in now than to add later, but each control would need
  its own keyboard handling, for a program made for a pointer.
- **Screen reader support**: editing a photo depends on seeing it, and iced offers nothing to build on.

## Consequences

- People who cannot use a pointer cannot use the window fully. The command line still applies presets without it.
- Adding full keyboard control later means revisiting every custom control.
- Which actions have shortcuts is settled in the window's specs.
