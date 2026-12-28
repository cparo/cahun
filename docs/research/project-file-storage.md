# Crates and methods for the project file

Research note, 2026-12-28, for [issue #30](https://github.com/cparo/cahun/issues/30). It gathers facts for
the project file of [ADR-0028](../adrs/0028-a-project-file-holds-the-sensor-values-with-the.md). It chooses
nothing. It is not legal advice. Crates that read and write TOML were not compared.

Labels used below:

- **[measured]**: my own measurement or test, described under [How it was measured](#how-it-was-measured).
- **[unverified]**: I could not confirm it from a primary source.

## Short answer

- **ZIP:** `zip` and `rawzip` both pass the licence allowlist and build on Rust 1.90. `rawzip` has no
  dependencies and no `unsafe`, but leaves more checks to Cahun. `zip` does more, with 22 dependencies and
  a policy that lets its minimum Rust version pass 1.90 in a minor release.
- **Compression:** on synthetic data, predicting each value from its same-color neighbors matters more
  than which compressor follows. Plain 16-bit values shrink from 49.7 MB to about 41 MB with deflate. With
  prediction, deflate, zstd and pco all reach 21 MB at low noise and 27 to 29 MB at high noise.
- **Speed:** every method took at most about 1.3 s to compress and 0.6 s to decompress on one core.
- **Patents:** no method has a complete, recorded clearance of the kind the project's policy asks for.
  Deflate has the oldest and clearest statement. The `patent-research` skill is still needed.
- **Safe saving:** the standard library is enough on macOS: write a new file in the same folder,
  `sync_all`, then `rename`.

## ZIP crates

Versions, licences and Rust versions are from the crates.io API on 2026-12-28.

| | [`zip`](https://crates.io/crates/zip) 9.10.1 | [`rawzip`](https://crates.io/crates/rawzip) 0.5.3 |
|---|---|---|
| Licence | MIT | MIT |
| Minimum Rust | 1.89 | 1.85 |
| Released | 2026-12-22 | 2026-11-21 |
| Downloads, 90 days | 139 million | 0.9 million |
| Crates added on macOS [measured] | 22, with only `deflate-flate2-zlib-rs` on | 0, plus a compressor |
| `unsafe` | about 105 lines [measured] | none: `#![forbid(unsafe_code)]` |
| Compression | built in, chosen by feature | the caller supplies it |
| Known advisories | 9, all fixed by 9.0.5 | none listed |

All dependencies passed `cargo deny check licenses` with this repository's `deny.toml` [measured].

**`zip`**

- Its default features add AES, bzip2, LZMA, PPMd, XZ and zstd ([README][zip-readme]). Cahun would need
  `default-features = false`. The `deflate` feature also brings in `zopfli`; `deflate-flate2-zlib-rs` does
  not ([Cargo.toml][zip-toml]).
- It promises only to support a Rust version that has been stable for six months, and raises its minimum
  in minor releases ([README][zip-readme]). An exact version pin would keep 1.90 working.
- It has gone from 2.0.0 (May 2024) to 9.0.0 (October 2026), per crates.io.
- Of the [nine RustSec advisories][zip-rustsec], most concern extracting to disk (symbolic links,
  permissions, paths). Cahun would read entries into memory and never extract. The others concern old
  compression methods, AES and the streaming reader, none of which Cahun needs.
- It can report [duplicate names and overlapping entries][zip-archive], but the caller must ask.
- It stops with an error once an entry yields more bytes than its header declares ([source][zip-crc]).

**`rawzip`**

- Its [README][rawzip-readme] lists what the caller must handle: archives that expand enormously,
  overlapping data, duplicate names and an unexpected number of entries. Checking size and checksum is
  opt-in, through `verifying_reader`.
- It is young (0.5) and little known: 29 GitHub stars. It is active, last pushed 2026-12-20 (GitHub API).

**Not taken further:** `async_zip` 0.0.19 is asynchronous, `rc-zip` 5.4.1 was last released in November
2025, and `zip-core` 0.0.4 in August 2024 (crates.io).

**Damaged archives [measured].** A small archive with two deflated entries was damaged 15,000 times per
crate: cut short, or with one bit flipped anywhere or in the headers. The reader capped the size and
checked the checksum. Neither crate panicked or returned wrong data. Every shortened file gave an error.
Some flipped bits changed nothing that was read. This is a quick test, not fuzzing.

With either crate, Cahun can work out the exact size of the sensor values from the image dimensions, and
refuse an entry that declares or yields more. That bounds the size of the output.

**Which method the ZIP entry uses.** ZIP has a number for zstd, 93 ([APPNOTE 6.3.11][appnote]). On
macOS 27.2.1, `ditto` and the bundled `unzip` both refused such an entry and both opened a deflate one
[measured]. Finder was not tested. An entry can also be stored uncompressed and hold data that Cahun
compressed itself.

## Compression crates

| Crate | Licence | Minimum Rust | Crates added on macOS [measured] | `unsafe` and native code |
|---|---|---|---|---|
| [`flate2`](https://crates.io/crates/flate2) 1.2.0 (deflate) | MIT or Apache-2.0 | 1.67 | 5 | Default backend `miniz_oxide` forbids it; `flate2` has about 37 lines |
| [`zstd`](https://crates.io/crates/zstd) 0.14.6 | BSD-3-Clause; the C library adds BSD-2-Clause | 1.64 | 8 | Builds the C library; needs a C compiler |
| [`ruzstd`](https://crates.io/crates/ruzstd) 0.9.1 (zstd in Rust) | MIT | 1.87 | 1 | About 39 lines |
| [`pco`](https://crates.io/crates/pco) 1.1.0 (numbers) | Apache-2.0 | 1.87 | 12 | About 103 lines |
| [`png`](https://crates.io/crates/png) 0.18.1 | MIT or Apache-2.0 | 1.73 | 9 | Forbidden in `png` |
| [`tiff`](https://crates.io/crates/tiff) 0.11.3 | MIT | 1.85 | 14; already used without deflate | About 2 lines |
| [`zune-jpegxl`](https://crates.io/crates/zune-jpegxl) 0.5.5 (writes) | MIT, Apache-2.0 or Zlib | 1.80 | 1 | Forbidden |
| [`jxl-oxide`](https://crates.io/crates/jxl-oxide) 0.12.6 (reads) | MIT or Apache-2.0 | not declared; built on 1.90 | 19 | Its parts have over 200 lines |

- The whole set built on Rust 1.90 and passed the repository's licence check [measured].
- `cargo deny check advisories` found nothing against these versions on 2026-12-28 [measured]. Earlier
  `zstd`, `ruzstd` and `zlib-rs` versions have fixed advisories ([RustSec][rustsec]). One was a small zstd
  file that exhausted memory in `ruzstd` before 0.9.1 ([advisory][ruzstd-bomb]).
- `zstd` can use a Rust port instead of C, but calls that experimental ([README][zstd-readme]).
- `ruzstd` compresses only at roughly zstd's level 1 ([README][ruzstd-readme]).
- `pco` promises that each version reads everything earlier versions wrote ([format][pco-format]). Whether
  anyone else maintains an implementation of its format is [unverified].
- `zune-jpegxl` writes 16-bit grayscale losslessly ([README][zune-readme]).

**Ruled out by licence:** `jpegxl-rs` and `jpegxl-sys` (GPL-3.0-or-later) and `jxl-encoder` (AGPL-3.0 or
commercial), per crates.io. **Not measured:** JPEG-LS through `charls` 0.4.2, last released in April 2025.

## Size and speed

All rows are [measured]. Sizes are in MB (millions of bytes) for 24,837,120 values: 49.7 MB as 16-bit
numbers, 43.5 MB packed to 14 bits. The noise alone holds about 19.5 MB (low) and 25.7 MB (high) of
information, estimated from its known spread, so no lossless method can go much below that.

Times are seconds on one core, the range over two low-noise runs and one high-noise run. They include the
rearranging and predicting. Other programs were busy on the machine, so read them as rough.

| Preparation | Compressor | Low noise | High noise | Compress | Decompress |
|---|---|---|---|---|---|
| None | deflate 6 | 40.9 | 41.2 | 0.67-0.69 | 0.13 |
| None | zstd 3 | 40.6 | 41.2 | 0.08-0.12 | 0.04-0.05 |
| None | pco 8 | 23.5 | 34.8 | 0.51-0.64 | 0.04-0.07 |
| None | PNG | 38.8 | 40.1 | 0.71-0.72 | 0.10-0.11 |
| None | JPEG XL | 35.1 | 36.0 | 0.07-0.19 | 0.24-0.43 |
| Bytes | deflate 6 | 27.5 | 31.3 | 0.45-0.60 | 0.03-0.04 |
| Bytes | zstd 3 | 27.8 | 31.7 | 0.04-0.07 | 0.03 |
| Positions, bytes | deflate 6 | 27.4 | 30.2 | 0.56-0.72 | 0.04-0.05 |
| Positions | pco 8 | 22.6 | 28.1 | 0.26-0.40 | 0.04-0.06 |
| Positions | PNG | 29.8 | 35.2 | 0.66-1.31 | 0.11-0.25 |
| Positions | TIFF, deflate and predictor | 28.9 | 34.6 | 0.64-1.22 | 0.17-0.29 |
| Positions | JPEG XL | 22.7 | 28.6 | 0.09-0.21 | 0.25-0.53 |
| Positions, left, bytes | deflate 6 | 22.8 | 29.3 | 0.45-0.77 | 0.14 |
| Positions, left, bytes | zstd 3 | 22.8 | 29.9 | 0.06-0.08 | 0.08-0.09 |
| Average, bytes | deflate 6 | 21.0 | 28.0 | 0.45-0.77 | 0.15-0.18 |
| Average, bytes | zstd 3 | 21.0 | 28.8 | 0.10-0.12 | 0.10-0.12 |
| Average, bytes | zstd 9 | 21.0 | 28.2 | 0.14-0.38 | 0.10-0.11 |
| Average, bytes | `ruzstd` | 25.3 | 33.3 | 0.41-0.48 | 0.13-0.14 |
| Average | pco 8 | 20.8 | 26.9 | 0.28-0.37 | 0.10-0.11 |
| Average | Rice code, written for the test | 21.0 | 27.1 | 0.17-0.18 | 0.18 |

The preparations:

- **Bytes:** all the low bytes first, then all the high bytes.
- **Positions:** the 36 positions of the 6x6 filter tile split into 36 small images.
- **Left:** the difference from the previous value of the same position.
- **Average:** the difference from the mean of the four nearest earlier pixels of the same color, with
  the pixels left in their original order.

What the table shows, for this data:

- Splitting by filter position alone hardly helps deflate once the bytes are split (27.5 to 27.4 MB at low
  noise). It helps the image formats much more, because their own prediction then compares pixels of one
  color.
- Predicting from the nearest pixels of the same color beats splitting by position, whose neighbors are
  six pixels apart. It needs no split, but it is Cahun's own code.
- PNG and TIFF end up larger than the same deflate after Cahun's own preparation.

Real photos will differ: the scene, lens and noise here are invented. The ranking should be checked on a
real X-E3 file before anything is decided.

## Patent status

This records only what primary sources state. [The patent policy](../architecture/patents.md#patent-policy)
covers crates as well as Cahun's own code, and lossless compression is not among the exempt areas in that
file. So `patent-research` is needed for whichever method is chosen.

| Method | What primary sources state | Still open |
|---|---|---|
| Deflate | Its 1996 specification says it can be implemented "in a manner not covered by patents" ([RFC 1951][rfc1951]) | That is the author's statement, not a patent search |
| ZIP container | PKWARE claims patents on parts of its strong encryption, section 7 ([APPNOTE][appnote], 1.4.3 and 7.0.1). Cahun would not use it | Whether any other marked section applies |
| zstd | Facebook's separate patent file was removed in August 2017, leaving BSD and GPLv2 ([commit][zstd-commit], [release 1.3.1][zstd-131]). The [BSD licence text][zstd-licence] and [RFC 8878][rfc8878] do not mention patents | No royalty-free declaration found. The IETF's disclosure list refused automated access |
| pco | Apache-2.0 section 3 grants each contributor's own patents ([LICENSE][pco-licence]) | Patents of anyone who is not a contributor |
| JPEG XL | Google grants its patents for "this implementation", the works it distributes in the JPEG XL project ([PATENTS][jxl-patents]) | `zune-jpegxl` and `jxl-oxide` are other implementations, so the grant may not reach them |
| PNG | Developed under the W3C Patent Policy, with a public disclosure list ([PNG, third edition][png3]) | The list itself was not read |
| JPEG-LS | No primary source could be read | All of it [unverified] |
| Own prediction or Rice code | Nothing gathered | All of it |

pco's entropy coding is the table variant of asymmetric numeral systems, tANS ([format][pco-format]), and
RFC 8878 cites the paper on the same family for zstd. A Microsoft patent, US 11,234,023, concerns the
range variant. Google Patents refused automated access on 2026-12-28, so that patent's claims and status
are [unverified].

## Replacing a file safely on macOS

What the documentation says:

- **Rename:** `rename` replaces the target, and "guarantees that an instance of new will always exist, even
  if the system should crash in the middle of the operation". Both files must be on the same file system
  (macOS manual, `man 2 rename`). Rust's [`std::fs::rename`][rust-rename] calls it, and also replaces an
  existing file.
- **`fsync`:** after it, the drive may still hold the data in its own buffer and write it out of order.
  Apple points to `F_FULLFSYNC` for stronger guarantees ([fsync][apple-fsync]).
- **`F_FULLFSYNC`:** asks the drive to flush everything to permanent storage. It is implemented for APFS,
  HFS, FAT and UDF (macOS manual, `man 2 fcntl`). Apple advises using it only when an app strongly needs
  the data to last, and calls it best effort ([Reducing disk writes][apple-writes], written about iOS).
- **Rust:** [`File::sync_all`][rust-sync] promises to try to get data and metadata to disk. Its
  documentation does not mention `F_FULLFSYNC`, but the [Rust 1.90 source][rust-unix] uses it on Apple
  systems for both `sync_all` and `sync_data`.

The sequence these support:

1. Create a new file with a unique name in the same folder as the project.
2. Write everything, and check every error.
3. Call `sync_all`, so that the data is on disk before the name changes.
4. Rename it over the old project.
5. Optionally open the folder and sync it too. No Apple document I found requires or describes this.

A failure before step 4 leaves the old file untouched, plus perhaps a leftover temporary file. Writing
23 MB this way took 5 to 9 ms for `sync_all` and about 4 ms for the folder, on an internal APFS drive
[measured].

Limits to weigh:

- `sync_all` may return an error on file systems without `F_FULLFSYNC`, such as network drives
  [unverified].
- The new file does not take over the old one's permissions, Finder label or creation date. Apple's
  [`replaceItemAt`][apple-replace] keeps these by default, but needs macOS bindings, so a platform crate.
- Saving through a symbolic link is likely to replace the link, not the file it points to
  ([`atomic-write-file`][awf-docs] documents this for the same method).

| Option | Licence, minimum Rust | Crates added | Notes |
|---|---|---|---|
| Standard library | none | 0 | Unique names, cleanup after errors and tests are Cahun's work |
| [`tempfile`](https://crates.io/crates/tempfile) 3.27.0 | MIT or Apache-2.0, 1.63 | 8 | Replaces atomically, but [`persist`][tempfile-persist] does not sync; the caller must. New files are readable only by the owner unless set |
| [`atomic-write-file`](https://crates.io/crates/atomic-write-file) 0.3.1 | BSD-3-Clause, 1.85 | 9 | Syncs the file, renames, then calls plain `fsync` on the folder ([source][awf]). Can keep permissions, not extended attributes |

## Questions for the decision

- Should a project open in ordinary ZIP tools on macOS? If so, a zstd entry does not work in the two tried.
- Is a saving of roughly 6 MB per photo at low noise worth Cahun's own prediction code and its patent
  research, compared with splitting the bytes only?
- Must a save keep Finder labels and permissions? That decides between `rename` and Apple's call.
- Must saving work on network drives?

## How it was measured

- **Machine:** Apple M4 Pro, 12 cores, 48 GB, macOS 27.2.1. Built with Rust 1.90 in release mode, one
  thread. Best of three passes per run. Every result was decompressed and compared with the input.
- **Load:** other programs kept one to two cores or more busy throughout. Sizes are not affected; times
  between runs differed by up to about three times.
- **Data:** 6160 x 4032 values with the X-Trans layout, black level 1024 and white level 16382. The
  dimensions are my assumption, close to the 25 million values that `raw_import` states. The scene is
  nine layers of smooth random texture plus hard-edged shapes, with different levels for red, green and
  blue. The median value was about 1945 and the 99th percentile about 11,700.
- **Noise:** Gaussian, with variance = gain x signal + read noise squared. Low: gain 0.35, read noise 1.5.
  High: gain 5.6, read noise 12. These were picked to be plausible, not measured from an X-E3.
- **Settings:** `flate2` level 6 with the `zlib-rs` backend; `zstd` levels 3 and 9; `ruzstd` "fastest";
  `pco` level 8 with automatic choices; PNG "balanced"; TIFF deflate "balanced" with the horizontal
  predictor; `zune-jpegxl` effort 64, read back with `jxl-oxide`. With `flate2`'s default backend,
  `miniz_oxide`, deflate gave 21.1 and 27.9 MB after averaging, in 0.53 to 1.28 s.
- **Counts:** "crates added" comes from `cargo tree` for macOS on Apple silicon, build tools included.
  `unsafe` lines are a text count in each crate's own source, tests included, so only a rough guide.

[zip-readme]: https://github.com/zip-rs/zip2/blob/v9.10.1/README.md
[zip-toml]: https://docs.rs/crate/zip/9.10.1/source/Cargo.toml
[zip-rustsec]: https://rustsec.org/packages/zip.html
[zip-archive]: https://docs.rs/zip/9.10.1/zip/read/struct.ZipArchive.html
[zip-crc]: https://docs.rs/crate/zip/9.10.1/source/src/crc32.rs
[rawzip-readme]: https://docs.rs/crate/rawzip/0.5.3/source/README.md
[appnote]: https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT
[rustsec]: https://rustsec.org/advisories/
[ruzstd-bomb]: https://rustsec.org/advisories/RUSTSEC-2026-0344.html
[zstd-readme]: https://docs.rs/crate/zstd/0.14.6/source/README.md
[ruzstd-readme]: https://docs.rs/crate/ruzstd/0.9.1/source/Readme.md
[pco-format]: https://github.com/pcodec/pcodec/blob/main/docs/format.md
[pco-licence]: https://github.com/pcodec/pcodec/blob/main/LICENSE
[zune-readme]: https://docs.rs/crate/zune-jpegxl/0.5.5/source/README.md
[rfc1951]: https://www.rfc-editor.org/rfc/rfc1951.txt
[rfc8878]: https://www.rfc-editor.org/rfc/rfc8878.txt
[zstd-commit]: https://github.com/facebook/zstd/commit/4f73b3b55d83b082aad180816a5d336eff33a243
[zstd-131]: https://github.com/facebook/zstd/releases/tag/v1.3.1
[zstd-licence]: https://github.com/facebook/zstd/blob/dev/LICENSE
[jxl-patents]: https://github.com/libjxl/libjxl/blob/main/PATENTS
[png3]: https://www.w3.org/TR/png-3/
[rust-rename]: https://doc.rust-lang.org/std/fs/fn.rename.html
[rust-sync]: https://doc.rust-lang.org/std/fs/struct.File.html#method.sync_all
[rust-unix]: https://github.com/rust-lang/rust/blob/1.90.0/library/std/src/sys/fs/unix.rs#L1208-L1229
[apple-fsync]: https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/fsync.2.html
[apple-writes]: https://developer.apple.com/documentation/xcode/reducing-disk-writes
[apple-replace]: https://developer.apple.com/documentation/foundation/filemanager/replaceitemat(_:withitemat:backupitemname:options:)
[tempfile-persist]: https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html#method.persist
[awf]: https://docs.rs/crate/atomic-write-file/0.3.1/source/src/imp/unix/mod.rs
[awf-docs]: https://docs.rs/atomic-write-file/0.3.1/atomic_write_file/#notes-and-limitations
