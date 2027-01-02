# Crates

## Crate map

Every crate lives at `crates/<name>/`. Modules within each crate are listed in that crate's
RustDoc, not here. Each crate's kind is also set in `crates/xtask/src/project.rs`, which
`cargo xtask check` reads.

| Crate | Kind | Holds |
|---|---|---|
| `editor_core` | core | The sensor stage and edit chain, and the processing that turns a raw image and a chain into a finished image: demosaicing, white balance, exposure, tone curve, crop, sharpening, the hot pixel fix and noise reduction. Also the types that describe a photo's metadata and sensor values |
| `raw_import` | I/O | Reading camera raw files and their metadata |
| `image_export` | I/O | Writing JPEG and TIFF files |
| `edit_files` | I/O | Reading and writing presets, projects and the [settings file](window.md#settings-file) ([ADR-0079](../adrs/0079-one-crate-reads-and-writes-both-presets-and.md)) |
| `macos_platform` | platform | Receiving files from the Finder, holding back quitting until the window agrees, what macOS knows a file by, where Cahun keeps its own files, and showing a folder in the Finder |
| `editor_ui` | UI | The window, drawn with `iced` |
| `cahun` | binary | The program, for both editing in a window and applying a preset from the command line |
| `test_files` | test support | Made-up raw files, and temporary folders, for the tests of other crates |
| `baselines` | test support | The comparison of rendered output with [baselines](baselines.md#comparison-with-baselines), and the baselines themselves |
| `xtask` | tooling | Repository tasks (see `docs/architecture/tooling.md` "Repository tasks (xtask)") |

`cahun` is the only program; its window and its command line must apply edits through the same
`editor_core` code ([ADR-0015](../adrs/0015-cahun-is-one-program-over-a-core-crate-and-three.md)).

The kinds, in tier order:

| Kind | Holds |
|---|---|
| core | Logic with no I/O and no platform-specific code |
| I/O | Files, network, storage and codecs, through `std` or portable crates |
| platform | Everything specific to one operating system or the hardware the program runs on |
| UI | The user interface |
| binary | The executable, which wires the other crates together |
| test support | Helpers used only by tests |
| tooling | Repository tasks, which no crate depends on |

## In-house and third-party code

`editor_core` and `raw_import` are built in-house, with no third-party crates by default. Writing image
files, reading and writing presets, parsing the command line and drawing the interface use third-party
crates by default. CLAUDE.md "Dependency Policy" says what an exception needs.

`cahun` must parse its command line with `lexopt`
([ADR-0031](../adrs/0031-the-command-line-is-parsed-with-lexopt.md)).

`image_export` must write TIFF files with `tiff`, without its default features
([ADR-0033](../adrs/0033-tiff-files-are-written-with-the-tiff-crate.md)).
It must write JPEG files with `jpeg-encoder`, without its `simd` feature
([ADR-0037](../adrs/0037-jpeg-files-are-written-with-the-jpeg-encoder-crate.md)).

`edit_files` must read and write ZIP archives with `rawzip` ([ADR-0080](../adrs/0080-projects-are-read-and-written-as-zip-archives-with.md)). `cahun` must get the local date and time
with `jiff`, with only the features needed to read the system's time zone ([ADR-0088](../adrs/0088-the-local-date-and-time-come-from-jiff.md)). Each crate is added with the first code that needs it.

The window must be drawn with `iced` 0.14, in a UI crate named `editor_ui`, the only crate that may depend on it
([ADR-0063](../adrs/0063-the-window-is-built-with-iced-and-shows-srgb.md)). `cahun` must open file dialogs with `rfd`
([ADR-0065](../adrs/0065-menus-are-drawn-in-the-window-and-file-dialogs-use.md)). Both are without their default features. `iced`
may have only the features `wgpu`, `thread-pool` and `x11`, and `rfd` only `xdg-portal`
([ADR-0126](../adrs/0126-iced-and-rfd-are-built-with-as-few-features-as.md)).

Opening files from the Finder and holding back Cmd+Q must be in a platform crate named `macos_platform`. It may use `unsafe` in one module only, and only for these two, through `objc2` 0.6,
`objc2-foundation` 0.3, `objc2-app-kit` 0.3 and `block2` 0.6 ([ADR-0098](../adrs/0098-cahun-app-and-a-small-macos-crate-connect-cahun-to.md)).
Asking macOS what it knows a file by must be there too, through the standard library ([ADR-0144](../adrs/0144-an-export-replaces-only-the-file-that-was-there.md)).
It may start no program but `/usr/bin/open`, and that only to show the presets folder in the Finder, with the folder's full path and no shell
([ADR-0149](../adrs/0149-the-list-of-presets-has-limits-and-the-finder.md)).

`raw_import` reads uncompressed Fujifilm RAF files first, then losslessly compressed ones once loading
the uncompressed files is verified ([ADR-0017](../adrs/0017-image-processing-and-raw-file-reading-are-built-in.md)).

## Edit settings

`editor_core` must define the range and default of every edit setting, once. The window, the command line
and preset checking must use that definition ([ADR-0024](../adrs/0024-each-edit-setting-s-range-and-default-is-defined.md)).

## Dependency rules

- A crate may depend only on crates of its own kind or of a kind above it in this order: core,
  I/O, platform and UI, binary. Within a kind, dependencies must not form a cycle. Test support
  and tooling crates are outside the order.
- Only platform crates may contain code for one operating system or host hardware, or depend on a
  system's bindings. Each platform crate's bindings are listed in `crates/xtask/src/project.rs`,
  and no other crate may depend on them.
- Code for an input format specific to the device or software family that produced a file belongs in
  the I/O crate that reads it ([ADR-0020](../adrs/0020-agents-also-ask-before-changing-rendered-output.md)).
- I/O crates must not depend on each other; they share only types defined in core crates
  ([ADR-0016](../adrs/0016-file-crates-stay-independent-and-third-party-types.md)).
- No crate's public interface may show a type from a third-party crate
  ([ADR-0016](../adrs/0016-file-crates-stay-independent-and-third-party-types.md)).
- The platform crates must not depend on each other, and no type of a system's bindings may cross
  their interfaces.
- Only the binary crate may depend on a platform crate: on each for its own target only, named in
  one module, `src/platform.rs`, that picks by target.
- A UI crate must not depend on I/O or platform crates; it reaches them through interfaces that
  the binary crate supplies.
- A test support crate may be used only as a dev-dependency.
- Every crate sets `#![forbid(unsafe_code)]` in its root, unless `crates/xtask/src/project.rs`
  allows it `unsafe` code. A crate allowed `unsafe` in one module only sets `#![deny(unsafe_code)]`,
  and only that module allows it.
- Every crate inherits the workspace version, licence and lints.
