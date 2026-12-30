# ADR-0071 — Exports are sRGB with a color profile that Cahun builds

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #40
- **Architecture:** [Exported color](../architecture/export.md#exported-color)

## Context

[ADR-0043](0043-edits-work-in-oklab-and-light-is-mixed-in-linear.md) settles that export lowers the chroma of colors that do not fit the file's
color space, but not which color space that is. TIFF files name no color space so far
([ADR-0033](0033-tiff-files-are-written-with-the-tiff-crate.md)), so other programs have to guess. The window shows only sRGB
([ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md)).

## Decision

- JPEG and TIFF exports are sRGB, and embed an sRGB color profile.
- Cahun builds the color profile itself, from the published ICC and sRGB standards.
- A color outside sRGB keeps its lightness and hue, and its chroma is lowered only until it just fits.
- Lowering chroma this way counts as a standard color conversion, so it needs no patent research under
  [ADR-0022](0022-patent-research-covers-named-imaging-areas-and.md). No patent search was made.

## Alternatives considered

- **Display P3 or Rec. 2020, at least for TIFF**: keeps stronger colors for further editing elsewhere, but the file could
  hold colors the user never saw in Cahun.
- **Bundling someone else's color profile**: its licence would have to be checked.
- **Copying the operating system's color profile**: it has its own terms, and differs between systems.
- **A color management crate**: a dependency for one small, fixed block of data.
- **Patent research first**: the developer judged the method to be covered by the existing exemption.

## Consequences

- Strong colors outside sRGB are weakened in every export, 16-bit TIFF included.
- The built color profile must be tested with an independent reader, such as macOS.
- A wider color space can be offered later as another export setting.
