# Crates that could write Cahun's JPEG files

Research for [#29](https://github.com/cparo/cahun/issues/29), read on 2026-12-28. It gives findings only;
a person chooses. "Measured" marks this note's own tests, described under [Measurements](#measurements).

## Short answer

- **No candidate is free of questions.** Each leaves a licence, patent, provenance, maturity or feature
  question for a person.
- **The licence rule decides much of it.** `deny.toml` does not allow the `IJG` licence, which rejects
  `jpeg-encoder` and `mozjpeg`. Allowing it is a human decision (`license`).
- **The smallest files come from an encoder that uses trellis quantization, which has an open patent
  question.** A US patent on such methods may run until November 2028 ([Patents](#patents)). It concerns
  `smallpeg` (no public switch), `mozjpeg-rs` (can be switched off) and `mozjpeg`.
- **Speed hardly separates them.** All but C mozjpeg write 24 megapixels in 0.1 to 1.6 s (measured).
- **Embedding a profile and EXIF is easy** in every pure Rust candidate, and in TIFF with the pinned `tiff`.

## Candidates

Versions, licences and dates are from each crate's crates.io page. "Deny" is `cargo deny` 0.20.2 run with
this repository's `deny.toml`. "1.90" is a release build with Rust 1.90 (measured). "Crates" counts the
crate itself and everything it pulls in, build-time crates included.

| Crate | Licence | Deny | 1.90 | Crates | First published, latest |
|---|---|---|---|---|---|
| [`jpeg-encoder`](https://crates.io/crates/jpeg-encoder/0.7.1) 0.7.1 | (MIT OR Apache-2.0) AND IJG | **fails** | yes | 1 | 2021, 2026-07 |
| [`image`](https://crates.io/crates/image/0.25.10) 0.25.10, `jpeg` only | MIT OR Apache-2.0 | passes | yes | 9 | 2014, 2026-03 |
| [`mozjpeg-rs`](https://crates.io/crates/mozjpeg-rs/0.10.0) 0.10.0 | BSD-3-Clause | passes | yes | 18 (13 without defaults) | 2025-12, 2026-12 |
| [`smallpeg`](https://crates.io/crates/smallpeg/0.19.0) 0.19.0 | MIT OR Apache-2.0 | passes | yes | 1 | 2026-11, 2026-12 |
| [`libjpeg-turbo-rs`](https://crates.io/crates/libjpeg-turbo-rs/0.10.2) 0.10.2 | MIT OR Apache-2.0 | passes | yes | 7 | 2026-03, 2026-12 |
| [`jpeg-rusturbo`](https://crates.io/crates/jpeg-rusturbo/0.9.2) 0.9.2 | MIT OR Apache-2.0 | passes | yes | 7 | 2026-05, 2026-06 |
| [`oxiarc-jpeg`](https://crates.io/crates/oxiarc-jpeg/0.4.2) 0.4.2 | Apache-2.0 | passes | yes | 8 | 2026-09, 2026-09 |
| [`mozjpeg`](https://crates.io/crates/mozjpeg/0.10.13) 0.10.13 (C) | IJG; its C code IJG AND Zlib AND BSD-3-Clause | **fails** | yes | 10 | 2018, 2025-02 |
| [`turbojpeg`](https://crates.io/crates/turbojpeg/1.6.0) 1.6.0 (C) | Unlicense OR MIT, but see below | passes | yes, with CMake | 16 | 2021, 2026-12 |

Ruled out early:

- [`zenjpeg`](https://crates.io/crates/zenjpeg/0.9.1) 0.9.1: AGPL or commercial, and needs Rust 1.93.
- [`jpegli-rs`](https://crates.io/crates/jpegli-rs/0.12.0) 0.12.0: AGPL, and needs Rust 1.92.
- [`gamut-jpeg`](https://crates.io/crates/gamut-jpeg/1.0.0) 1.0.0: needs Rust 1.92.
- [`rusty_jpeg`](https://crates.io/crates/rusty_jpeg/0.5.2) 0.5.2: its encoder is a fork of `jpeg-encoder`,
  with the same IJG licence ([notice](https://docs.rs/crate/rusty_jpeg/0.5.2/source/NOTICE.md)).
- [`jpegli`](https://crates.io/crates/jpegli/0.1.0) 0.1.0 (C++ bindings): one release, April 2024.

## Features

All take 8-bit RGB, so Cahun would round to 8 bits before the call.

| Crate | Chroma subsampling | Progressive | Color profile and EXIF | `unsafe` in its own source |
|---|---|---|---|---|
| `jpeg-encoder` | 4:4:4, 4:2:2, 4:4:0, 4:2:0 and more ([docs](https://docs.rs/jpeg-encoder/0.7.1/jpeg_encoder/enum.SamplingFactor.html)) | yes | both | forbidden unless `simd` is on |
| `image` | none: always 4:4:4 ([source](https://docs.rs/crate/image/0.25.10/source/src/codecs/jpeg/encoder.rs)) | no | both | 8 places, none in the encoder |
| `mozjpeg-rs` | 4:4:4, 4:2:2, 4:4:0, 4:2:0 ([docs](https://docs.rs/mozjpeg-rs/0.10.0/mozjpeg_rs/enum.Subsampling.html)) | yes | both | forbidden |
| `smallpeg` | 4:4:4 and 4:2:0 only ([docs](https://docs.rs/smallpeg/0.19.0/smallpeg/enum.Sampling.html)) | yes | both | forbidden |
| `libjpeg-turbo-rs` | several modes, or per component ([docs](https://docs.rs/libjpeg-turbo-rs/0.10.2/libjpeg_turbo_rs/struct.Encoder.html)) | yes | both | 283 places |
| `jpeg-rusturbo` | 4:4:4, 4:2:2, 4:2:0 ([docs](https://docs.rs/jpeg-rusturbo/0.9.2/jpeg_rusturbo/enum.ChromaSubsampling.html)) | yes, **with a bug** | both | 167 places |
| `oxiarc-jpeg` | five modes, or per component ([docs](https://docs.rs/oxiarc-jpeg/0.4.2/oxiarc_jpeg/enum.Subsampling.html)) | yes | both | forbidden |
| `mozjpeg` | by component size ([docs](https://docs.rs/crate/mozjpeg/0.10.13/source/src/compress.rs)) | yes | profile; EXIF as a raw marker | 64 places, over C |
| `turbojpeg` | TurboJPEG's modes ([docs](https://docs.rs/turbojpeg/1.6.0/turbojpeg/struct.Compressor.html)) | yes | neither in the safe interface | 33 places, over C |

- `unsafe` counts are lines matching `unsafe` blocks, functions, impls and externs in `src/` (measured).
  Dependencies add more: `mozjpeg-rs` rests on `archmage`, `safe_unaligned_simd` and `bytemuck`,
  `oxiarc-jpeg` on `oxiarc-core` (70 places), and `jpeg-rusturbo` on `rayon`.
- `image`'s doc comments say 4:2:2, but its code gives every component a 1x1 factor.
- `jpeg-encoder` keeps one chroma sample of each block when subsampling, unless
  `ChromaSubsamplingMethod::Average` is set
  ([source](https://docs.rs/crate/jpeg-encoder/0.7.1/source/src/encoder.rs)).
- **`jpeg-rusturbo` writes damaged progressive 4:2:0 files at some sizes** (measured). C libjpeg-turbo
  reported "Corrupt JPEG data" for 4 of the 9 sizes tried: 17x33, 100x75, 255x129 and 1800x1200. 1792x1200
  was fine, so a cropped photo could hit this. Its other modes passed.
- Every other pure Rust encoder's files decoded correctly in C libjpeg-turbo at all nine sizes, 1x1 to
  1801x1199, in 4:4:4 and (except `image`) 4:2:0 (measured).
- For all seven pure Rust crates, macOS ImageIO read back the profile, exposure time and maker (measured).
- `mozjpeg-rs` returns errors. `smallpeg`'s `encode_rgb` instead
  [panics](https://docs.rs/smallpeg/0.19.0/smallpeg/struct.Encoder.html#method.encode_rgb) on a wrong
  buffer size, and its `exif` leaves out data over 65,527 bytes without an error.

## Maintenance and provenance

- **`jpeg-encoder`** had 6.8 million downloads in 90 days. Its
  [IJG file](https://docs.rs/crate/jpeg-encoder/0.7.1/source/LICENSE-IJG) names only the forward DCT as
  IJG-derived, "at least". An open [pull request](https://github.com/vstroebel/jpeg-encoder/pull/43) of
  October 2026, with no replies, would replace it and drop IJG from the licence.
- **`image`** comes from the image-rs project, like `tiff`.
- **`mozjpeg-rs`** says that Claude "assisted substantially" and that some code
  ["has yet to receive manual review"](https://docs.rs/crate/mozjpeg-rs/0.10.0). It points users who want
  perceptual optimization to the AGPL `zenjpeg`. Nearly all commits are by
  [one person](https://github.com/imazen/mozjpeg-rs/graphs/contributors).
- **`smallpeg`** is six weeks old, with one main author and about 1,400 downloads. It says it contains
  [no third-party code](https://docs.rs/crate/smallpeg/0.19.0/source/THIRD_PARTY.md).
- **`libjpeg-turbo-rs`** is nine months old, with one main author. Its own review lists memory-safety faults
  [reachable from safe Rust](https://github.com/developer0hye/libjpeg-turbo-rs/blob/main/docs/security/AFFECTED_VERSIONS.md)
  up to 0.8.0, and says later releases fix them. `cargo deny` found no advisory for 0.10.2.
- **`jpeg-rusturbo`** has had no push since June 2026. **`oxiarc-jpeg`** has had one release.
- **`mozjpeg-sys`** describes its C code as MozJPEG 4. Upstream's last release is
  [4.1.1, August 2022](https://github.com/mozilla/mozjpeg/releases/tag/v4.1.1).

`cargo deny` checks only the licence a crate declares. These contain or port IJG-derived work without
naming IJG in that field:

- `libjpeg-turbo-rs` ports C files such as `jcdctmgr.c` and `jcphuff.c`. Its
  [README](https://docs.rs/crate/libjpeg-turbo-rs/0.10.2) acknowledges the IJG.
- `mozjpeg-rs` is a port of mozjpeg and prints the IJG terms in its
  [third-party licences](https://docs.rs/crate/mozjpeg-rs/0.10.0/source/THIRD-PARTY-LICENSES).
- `jpeg-rusturbo` acknowledges the IJG in its
  [notice](https://docs.rs/crate/jpeg-rusturbo/0.9.2/source/NOTICE.md).
- `oxiarc-jpeg` says its forward DCT is libjpeg's, ["reproduced"](https://docs.rs/crate/oxiarc-jpeg/0.4.2/source/src/fdct.rs).
  Its package has no licence or notice file.
- `turbojpeg-sys` bundles libjpeg-turbo, whose TurboJPEG library is under
  [both the IJG and BSD licences](https://github.com/libjpeg-turbo/libjpeg-turbo/blob/main/LICENSE.md).

The IJG terms ask that the documentation of a program say "this software is based in part on the work of the
Independent JPEG Group" ([text](https://docs.rs/crate/jpeg-encoder/0.7.1/source/LICENSE-IJG)).

## C builds

- `turbojpeg` builds its bundled library with CMake. Its default `require-simd` feature makes the build fail
  when SIMD cannot be built ([build script](https://docs.rs/crate/turbojpeg-sys/1.2.0/source/build.rs)); on
  x86-64 that needs NASM. The bundled 3.1.0 trails upstream's
  [3.2.2](https://github.com/libjpeg-turbo/libjpeg-turbo/releases/tag/3.2.2).
- `mozjpeg` uses the `cc` crate, not CMake, and needs
  [NASM on Intel](https://docs.rs/crate/mozjpeg-sys/2.2.3) with its default features.
- With both linked into one program, `mozjpeg` gave files of libjpeg-turbo's size, not its own (measured).
  Both export the same C names, so probably only one library was used.
- Not tested: Windows and Linux builds of any candidate.

## Patents

Not legal advice, and not the full `patent-research` procedure.

- **The JPEG format:** the standard, [ITU-T T.81](https://www.w3.org/Graphics/JPEG/itu-t81.pdf), dates from
  September 1992. Baseline, progressive and optimized Huffman coding are all in it, so patents on them
  should have expired. That is an inference from the date, not a patent search.
- **Trellis quantization** picks each block's coefficients by weighing error against coded size. `smallpeg`
  ([source](https://docs.rs/crate/smallpeg/0.19.0/source/src/trellis.rs)) and `mozjpeg-rs`
  ([source](https://docs.rs/crate/mozjpeg-rs/0.10.0/source/src/trellis.rs)) both do it with dynamic
  programming over run lengths. Slipstream Data patented methods in this area:

  | Patent | Filed | Adjustment printed on it | Latest expiry, computed |
  |---|---|---|---|
  | [US 7,570,827](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/7570827) | 2004-08-24 | 785 days | 2026-10-18, passed |
  | [US 7,742,643](https://patentimages.storage.googleapis.com/14/4a/dc/d0e44874004db0/US7742643.pdf) | 2005-07-14 | 1,210 days | **2028-11-05** |

  Claim 1 of US 7,742,643 covers choosing a sequence of (run, index) pairs by a cost made of distortion and
  rate, then entropy coding it. Claim 3 adds dynamic programming. Whether a crate's method falls under it
  needs a proper reading.
- **Not verified:** whether US 7,742,643 is still in force (fees, disclaimers) and who owns it. Google
  Patents refused the automated lookup, so under
  [ADR-0010](../adrs/0010-the-agent-reads-patent-status-from-google-patents.md) a person checks it. Related
  patents (such as US 7,978,923, 8,194,990, 8,374,449 and 8,768,087) and foreign ones were not read.
- `mozjpeg-rs` can turn it off with `.trellis(TrellisConfig::disabled())`. `smallpeg` has no documented
  switch. C mozjpeg turns it on by default.
- The word "trellis" does not appear in the source of `jpeg-encoder`, `image`'s encoder, `libjpeg-turbo-rs`,
  `jpeg-rusturbo`, `oxiarc-jpeg` or the bundled libjpeg-turbo.
- Overshoot deringing, in `mozjpeg-rs` and `smallpeg`, had no patent search.

## Measurements

Apple M4 Pro, 12 cores, macOS, Rust 1.101.0, release build, 2026-12-28. The picture is synthetic: overlapping
textured discs of many sizes with light grain. Real photos could rank the encoders differently, so small gaps
mean little until checked on some. Huffman tables were optimized for the image, except in `image`, which
cannot, and `jpeg-rusturbo`'s progressive mode, where that was left off. `jpeg-encoder` averaged its chroma.
`mozjpeg` and `turbojpeg` ran in separate programs.

**Time** is the median of 5 for 6000x4000 pixels at quality 90, on one thread unless noted. Other programs
were using the machine, so differences under about a third may be noise. **Size** is the change against C
libjpeg-turbo baseline at an equal [SSIMULACRA2](https://crates.io/crates/ssimulacra2/0.5.1) score of 85,
interpolated from 1800x1200 pixels at qualities 70, 80, 85, 90 and 95.

| Encoder | Time 4:4:4 | Time 4:2:0 | Size 4:4:4 | Size 4:2:0 |
|---|---|---|---|---|
| C libjpeg-turbo, baseline | 0.19 s | 0.13 s | 0 | 0 |
| C libjpeg-turbo, progressive | 0.43 s | 0.31 s | -4% | -6% |
| C mozjpeg, progressive | 2.55 s | 1.80 s | +5% | -7% |
| `libjpeg-turbo-rs`, baseline | 0.15 s | 0.10 s | 0 | 0 |
| `libjpeg-turbo-rs`, progressive | 0.40 s | 0.28 s | -4% | -6% |
| `oxiarc-jpeg`, baseline | 0.30 s | 0.20 s | 0 | 0 |
| `jpeg-rusturbo`, baseline | 0.23 s | 0.14 s | 0 | 0 |
| `jpeg-rusturbo`, progressive | 0.25 s | 0.16 s | +6% | damaged file |
| `image` | 0.20 s | n/a | +1% | n/a |
| `jpeg-encoder`, baseline | 0.27 s | 0.21 s | 0 | 0 |
| `jpeg-encoder`, progressive | 0.28 s | 0.21 s | +6% | +4% |
| `mozjpeg-rs`, defaults, progressive | 1.58 s | 1.16 s | +5% | -7% |
| `mozjpeg-rs`, same without trellis | 0.48 s | 0.36 s | +10% | -6% |
| `smallpeg`, default tables | 0.72 s | 0.54 s | -12% | -16% |
| `smallpeg`, default tables, 8 threads | 0.19 s | 0.15 s | same | same |
| `smallpeg`, standard tables | 0.77 s | 0.55 s | -10% | -10% |

- In 4:4:4, both mozjpeg encoders did worse as quality rose: 4% smaller than the baseline at a score of 80,
  but 10 to 11% larger at 87.
- The same quality number means different things. At 90 in 4:4:4, `smallpeg` scored 84.0 and libjpeg-turbo 86.8.
- `oxiarc-jpeg`'s progressive mode was not measured.

## Color profile and EXIF in TIFF

With `tiff` 0.11.3 as pinned, no new feature or crate is needed. macOS ImageIO read a test file written this
way correctly: profile name, maker, exposure time, ISO and date (measured).

- **Profile:** it goes in the image's directory as tag 34675 with
  [type 7, UNDEFINED](https://archive.color.org/files/technotes/ICC-Technote-ProfileEmbedding.pdf). The crate
  has `Tag::IccProfile`, but `write_tag` with bytes writes type 1, BYTE. For type 7, call
  `write_entry_bytes(Type::UNDEFINED, ..)` on `ImageEncoder::encoder()`, put the entry in a `Directory`, and
  add it with `extend_from` ([source](https://docs.rs/crate/tiff/0.11.3/source/src/encoder/mod.rs)).
- **EXIF:** maker, model, date and orientation are ordinary tags in the image's directory. Exposure settings
  go in a second directory: write it first with `TiffEncoder::extra_directory()`, end it with
  `finish_with_offsets()`, then write that offset as `Tag::ExifDirectory`. `Tag::GpsDirectory` would work the
  same way (not tried). Tags the crate does not name use `Tag::Unknown(number)`.
- **One EXIF writer can serve both formats.** The JPEG crates take EXIF as a small TIFF file. `tiff` can write
  one with `image_directory()` and no pixels, and all seven pure Rust crates accepted it (measured).
- After an odd-length value, such as `"FUJIFILM"` with its end byte, the crate puts the next value or strip at
  an odd offset (measured). TIFF 6.0 expects values to
  ["begin on a word boundary"](https://www.itu.int/itudoc/itu-t/com16/tiff-fx/docs/tiff6.pdf). ImageIO did
  not mind.

## Questions this raises

1. Should `deny.toml` allow `IJG`? Should crates that contain IJG-derived code but declare only MIT, Apache or
   BSD be treated the same way?
2. Is US 7,742,643 in force, and does it cover these trellis methods?
3. Where do the profile's bytes come from? They could be generated in-house, or shipped as a file whose
   licence is known.
4. What personal data (GPS, serial numbers, owner name) may an export copy from the raw file? (`privacy`)
