# ADR-0033 — TIFF files are written with the tiff crate

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #21
- **Architecture:** [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code)

## Context

The first developed image has to be looked at beside the camera's JPEG (#21), and nothing could write an
image file yet. Writing image files uses a third-party crate by default
([ADR-0017](0017-image-processing-and-raw-file-reading-are-built-in.md)), and the product brief asks for
16-bit TIFF export.

## Decision

`image_export` writes TIFF files with `tiff` 0.11.3 (MIT, from the image-rs project, minimum Rust 1.85),
without its default features. Files are uncompressed, with 16 bits for each color.

## Alternatives considered

- **A temporary PPM file** — needs no crate, but would be thrown away once export is built.
- **Writing TIFF in-house** — a basic file is simple, but departs from the default for no better result.
- **`tiff` with its default features** — adds decoders and compression that nothing uses yet.

## Consequences

- Adds `half`, `quick-error`, `cfg-if` and `zerocopy`, and `zerocopy`'s macro crates at build time.
- A full X-E3 image takes 144 MB. Turning on the crate's compression later needs only a feature.
- The file does not name its color space: no color profile is embedded yet. sRGB is what is written.
- The crate that writes JPEG files is still to be chosen.
