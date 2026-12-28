# ADR-0037 — JPEG files are written with the jpeg-encoder crate

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #40
- **Architecture:** [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code)

## Context

The initial use case ends in a finished JPEG, and writing image files uses a third-party crate by default
([ADR-0017](0017-image-processing-and-raw-file-reading-are-built-in.md)). The
[research](https://github.com/cparo/cahun/issues/29) found no crate free of questions.

`jpeg-encoder` 0.7.1 has been published since 2021, is widely used, has no dependencies, and forbids
`unsafe` code unless its `simd` feature is on. Part of it is under the IJG licence, which `deny.toml` does
not allow.

## Decision

- `image_export` writes JPEG files with `jpeg-encoder`.
- The IJG licence is allowed for this crate. `deny.toml` changes together with the change that adds it.

## Alternatives considered

- **`smallpeg`**: files 10 to 16% smaller in one synthetic test, but weeks old, and its trellis
  quantization has an open patent question.
- **`mozjpeg-rs`**: the same patent question unless trellis is turned off, and code its author says is not
  yet reviewed by a person.
- **`image`**: passes the licence check, but has no chroma subsampling or progressive files.
- **`libjpeg-turbo-rs` and `oxiarc-jpeg`**: young, and contain IJG-derived code that their licence field
  does not declare.
- **`mozjpeg` and `turbojpeg`**: wrap C libraries, which adds a C build and `unsafe` code.
- **Writing JPEG in-house**: departs from the default with no gap in the crates to justify it.

## Consequences

- The IJG licence asks for a credit in the documentation: "this software is based in part on the work of
  the Independent JPEG Group".
- When reducing color detail, the crate keeps one sample of each block unless it is told to average them.
- Quality and chroma settings, the color profile, and existing files are still to be decided (#40).
