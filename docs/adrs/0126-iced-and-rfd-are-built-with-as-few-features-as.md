# ADR-0126 — iced and rfd are built with as few features as possible

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #111
- **Architecture:** [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code)

## Context

[ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md) and
[ADR-0065](0065-menus-are-drawn-in-the-window-and-file-dialogs-use.md) turn the default features of iced and rfd off. With none at all,
neither builds for every system: iced refuses to build without something to run its tasks on, and for Linux without `x11` or
`wayland`. rfd refuses to build for Linux without `xdg-portal` or `gtk3`.

## Decision

- iced has the features `wgpu`, `thread-pool` and `x11`. rfd has `xdg-portal`.
- Another feature is turned on only when Cahun needs it, and this is then reconsidered.

| Feature | Why | Crates it adds |
|---|---|---|
| `wgpu` | Draws with the graphics processor, as Cahun's own code for the photo must | 38 on macOS, 43 on Linux, 61 on Windows |
| `thread-pool` | Runs iced's tasks with the fewest crates | 1 |
| `x11` | Shows windows on Linux, and through XWayland where Wayland is used | 8, on Linux only |
| `xdg-portal` | Shows the desktop's own file dialog on Linux | 1, on Linux only |

## Alternatives considered

- **`wayland`, as well as `x11` or alone**: shows a sharp window on every high-density Linux screen, but adds more crates to
  a system that Cahun is not released for yet.
- **`gtk3`**: needs GTK's libraries to build, which CI does not have.
- **`tokio` or `smol`** in place of `thread-pool`: larger, and Cahun needs nothing more from them.
- **`tiny-skia`**, which draws without a graphics processor: it cannot run Cahun's own GPU code.

## Consequences

- On a Linux desktop that uses Wayland, a window on a high-density screen can look blurry. Whether to add `wayland` must be
  decided before a release for Linux.
- On a system without a graphics adapter that wgpu can use, the window does not open. The command line still works.
