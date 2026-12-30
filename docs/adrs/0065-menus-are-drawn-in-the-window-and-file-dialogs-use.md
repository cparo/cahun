# ADR-0065 — Menus are drawn in the window and file dialogs use rfd

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #38
- **Architecture:** [Menus and dialogs](../architecture/window.md#menus-and-dialogs)

## Context

iced ([ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md)) has neither a menu bar nor file dialogs. Both
would come from other crates.

## Decision

- Menus are drawn inside the window with iced's own widgets.
- Files are chosen in the system's own dialogs, through `rfd` 0.17.2 (MIT), without its default features. Only `cahun`
  depends on it, and opens dialogs for `editor_ui` through an interface.

## Alternatives considered

- **A native menu bar with `muda` 0.21.2**: more at home on a Mac, but its Linux version brings in the unmaintained
  `proc-macro-error` ([RUSTSEC-2024-0370](https://rustsec.org/advisories/RUSTSEC-2024-0370.html)), which fails the audit
  even when `muda` is used only on macOS.
- **`rfd` 0.18.0**: the latest, but needs Rust 1.92.
- **Building the dialogs or menu bar in-house**: needs `unsafe` calls to each system.
- **A file browser inside the window**: much more work, and unfamiliar to the user.

## Consequences

- Cahun does not follow the Mac habit of putting its commands in the menu bar.
- `rfd` without its default features has been built only on macOS. The first window spec must check Linux and Windows,
  which CI also builds.
- What the menus contain, and how photos are opened, is left to #73.
