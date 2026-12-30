# ADR-0063 — The window is built with iced and shows sRGB

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #38
- **Architecture:** [Drawing and color](../architecture/window.md#drawing-and-color)

## Context

[ADR-0015](0015-cahun-is-one-program-over-a-core-crate-and-three.md) left the interface toolkit open. The
[window's layout](../architecture/window.md) needs custom drawing with precise dragging (the tone curve editor, the
wipe, the compose frame), a strip of pictures, and sliders that report when they are released.

The [toolkit research](https://github.com/cparo/cahun/issues/26) favored egui, partly because iced has no screen reader
support or trackpad pinch. The developer needs neither, and has already used iced for Debussy, a separate project with a
curve editor, custom drawing and undo for each finished drag.

Tested for this decision, in a scratch project on an M4 Pro: iced 0.14.0 builds on Rust 1.90 and drew a 2560 x 1600 image
of 16-bit floating-point values with its own GPU code, under `forbid(unsafe_code)`. Each upload took about 3 to 6 ms.

## Decision

- The window is built with `iced` 0.14.0, pinned exactly, with its default features off.
- It lives in one UI crate, `editor_ui`, the only crate that depends on iced. The crate is created with the window's first
  code. No macOS platform crate is created for the window.
- The photo is drawn by Cahun's own GPU code, through iced's shader widget.
- The window shows sRGB. Showing more colors on a wide-gamut display is a later improvement.
- Text uses the system's font.
- The same interface serves macOS now, and Linux and Windows later.
- The minimum Rust version stays at 1.90.

## Alternatives considered

- **egui 0.38.1**: current crates, screen reader support and pinch, but it needs Rust 1.95, breaks its interface in most
  releases, and nobody here has built with it.
- **Slint**: the most stable interface, but none of its licences is in `deny.toml`.
- **GPUI**: can show Display P3, but brings in MPL-2.0 crates and promises no minimum Rust version.
- **AppKit**: real Mac controls and full control of color, but needs `unsafe` code and a second interface for other systems.
- **Xilem**: calls itself alpha.
- **Building one in-house**: text, input and windows are a large amount of work that gains the user nothing.
- **iced's ordinary image widget for the photo**: holds 8 bits for each color, and in Debussy an image over 2 MiB went
  blank while it was replaced.
- **Bundling a font**: looks the same everywhere, but adds a file and a licence to manage.

## Consequences

- About 200 crates on macOS, some of them outdated
  ([ADR-0064](0064-three-outdated-crates-under-iced-are-accepted.md)).
- iced releases rarely: 0.14.0 is a year old. Fixes come slowly, but so do breaking changes.
- iced has no reorderable list, so the strip's dragging is written in-house.
- The window needs a graphics adapter that iced's GPU renderer can use. The command line does not.
- Colors outside sRGB are kept in the image but shown less strong. If #40 allows an export wider than sRGB, the
  window cannot show it exactly.
- Display P3 depends on a later iced: 0.14 does not offer it, and whether the next version will is unknown.
- Text looks slightly different on each system.
- Color on a wide-gamut display has not been checked by eye. The first window spec must include that.
- Whether the GPU also processes the image is left to #39.
