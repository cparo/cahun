# ADR-0125 — The window relies on macOS to mark its surface as sRGB

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #111
- **Architecture:** [Drawing and color](../architecture/window.md#drawing-and-color)

## Context

On a screen that shows more colors than sRGB, macOS must know that the window's colors are sRGB. Otherwise it takes them for the
screen's own, and they look too vivid. Neither iced 0.14 nor the graphics library under it (wgpu 27) says so, and iced offers
no way to.

Tested on macOS 27.2.1 with a Display P3 screen, by reading captured windows: macOS marks a Metal layer as sRGB by itself
when its pixel format is set, which wgpu does. Pure red in Cahun's window came out as it should, and so did the seven other
colors of a test image. In a test window whose mark was removed, red was too vivid. No documentation from Apple is known to
promise this, and no other version of macOS was tested.

## Decision

- Cahun relies on macOS to mark the window's surface as sRGB, and sets nothing itself.
- After each upgrade of iced, and before Cahun is said to work on another major version of macOS, a person compares a photo with
  strong colors in the window with its exported TIFF, on a wide-gamut screen.

## Alternatives considered

- **Setting the window's color space through `objc2-app-kit`**: also gave the right red in the test, and does not rest on
  undocumented behavior. But it puts code for macOS and one more use of that crate
  ([ADR-0098](0098-cahun-app-and-a-small-macos-crate-connect-cahun-to.md) approves two others) where nothing is wrong today.
- **Converting to the screen's colors in Cahun's own GPU code**: needs the screen's color profile from macOS, so the same crates and
  more, and would convert twice wherever macOS marks the surface.
- **A changed copy of wgpu**: one more thing to maintain at every upgrade.

## Consequences

- On a version of macOS that does not mark the surface, colors would look too vivid on a wide-gamut screen, with no error.
  Exported files would still be right.
- The first alternative is the remedy if that happens. It needs a person's approval.
- Linux and Windows are not settled. Each needs the same comparison before it is released for.
