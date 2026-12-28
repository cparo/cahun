# Interface toolkits for Cahun's window

Research note, 2026-12-28, for [issue 26](https://github.com/cparo/cahun/issues/26). Findings and a
shortlist only: choosing a toolkit, and settling the questions at the end, is a person's decision.

"Probe" marks something run for this note: throwaway projects outside the repository, on an Apple
silicon Mac with macOS 27.2.1, checked with this repository's `deny.toml`. Everything else links to its
source. Versions, dates, licences and minimum Rust versions come from the
crates.io API, `https://crates.io/api/v1/crates/<name>`, on the date above.

## Short answer

- **egui is the only candidate found that meets nearly every criterion without a licence exception or
  `unsafe`.** Its two gaps: the latest release needs Rust 1.95, and it shows sRGB color correctly but
  cannot use a wide-gamut display's extra colors.
- **Three others are worth keeping in view, each blocked by one decision:** Slint (licence), native
  AppKit (needs `unsafe`, macOS only) and GPUI (MPL-2.0 crates, no Rust version promise).
- **iced and Xilem/Masonry are weaker today:** iced has no screen reader support, and Xilem calls
  itself alpha.
- **No toolkit's ordinary image widget keeps more than 8 bits per channel**, as far as checked. Cahun
  would convert its 32-bit preview for display itself, or draw it with its own GPU code, which egui
  and iced allow.

## Comparison

| | [egui (eframe)](https://crates.io/crates/eframe/0.38.1) | [iced](https://crates.io/crates/iced/0.14.0) | [Slint](https://crates.io/crates/slint/1.19.1) | [GPUI](https://crates.io/crates/gpui/0.3.0) | [Xilem/Masonry](https://crates.io/crates/xilem/0.5.0) | [AppKit (objc2)](https://crates.io/crates/objc2-app-kit/0.3.2) |
|---|---|---|---|---|---|---|
| Latest release | 0.38.1, 2026-12-15 | 0.14.0, 2025-12-07 | 1.19.1, 2026-11-24 | 0.3.0, 2026-12-09 | 0.5.0, 2026-12-03 | app-kit 0.3.2, 2025-10-04 |
| Rust it declares | 1.95 | 1.88 | 1.95 | none | 1.100 | 1.71 |
| Newest that builds on 1.90 (probe) | 0.33.3, 2025-12-11 | 0.14.0 | 1.16.1, 2026-04-23 | not 0.3.0; older not tried | 0.4.0, 2025-10-29 | 0.3.2 |
| Crates on macOS (probe) | 139 | 230 | 253 | 295 | 223 | 17 |
| Licences pass (probe) | yes, without the default fonts | yes | **no** | **no** (MPL-2.0) | yes | yes |
| Advisories pass, macOS only (probe) | yes | no | no | no | no | yes |
| Custom GPU drawing | yes | yes | 8-bit textures | none found | not established | yes, Metal |
| Display color | sRGB | sRGB | sRGB assumed | sRGB or Display P3 | sRGB | any |
| Trackpad pinch | yes | **no** | yes | yes | yes | yes |
| Native macOS menu | with `muda` | with `muda` | built in | built in | with `muda` | built in |
| VoiceOver | through AccessKit | **none** | through AccessKit | through AccessKit, gaps | through AccessKit | native |
| `unsafe` in Cahun | none (probe) | not needed | not needed | not needed | not needed | **needed** |
| Linux and Windows | yes | yes | yes | yes | yes | **no** |
| Stability, in its own words | "interfaces are still in flux" | "experimental" | "stable 1.x API" | "pre-1.0" | "alpha state" | not stated |

Crate counts are the unique crates `cargo tree` lists for `aarch64-apple-darwin`, build tools
included. They depend on features: egui without default features but with `accesskit` and `wgpu`, iced
with `image`, `canvas` and `advanced`, the others with defaults. GPUI's includes `gpui_platform`,
which it needs to [open a window](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/README.md).
"With `muda`" was only run for egui; for iced and Masonry it is expected, as both use winit.

Stability quotes: [egui](https://github.com/emilk/egui/blob/0.38.1/README.md),
[iced](https://github.com/iced-rs/iced/blob/0.14.0/README.md),
[Slint](https://github.com/slint-ui/slint/blob/v1.19.1/README.md),
[GPUI](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/README.md),
[Xilem](https://github.com/linebender/xilem/blob/v0.5.0/xilem/README.md).

## Findings that apply to several toolkits

**Rust 1.90 is already behind.** Current egui, Slint and Xilem refuse to build on it, and iced's
development branch [declares 1.93](https://github.com/iced-rs/iced/blob/master/Cargo.toml). Staying on
1.90 means starting on versions from late 2025 or early 2026. The repository's development toolchain is
1.101.0, new enough for all of them; `CLAUDE.md` allows raising the minimum when a wanted dependency
needs it, with an ADR.

**CI would reject most of them today.** CI runs `cargo deny check`, which fails on crates marked
unmaintained, and `deny.toml` audits Linux and Windows as well as macOS (probe):

- `zvariant`, `zvariant_derive` and `zbus_names` fail for each toolkit tested except bare AppKit. They
  are used only on Linux
  ([RUSTSEC-2026-0370](https://rustsec.org/advisories/RUSTSEC-2026-0370.html)). Limiting the window's
  dependencies to macOS until Linux is supported should avoid this; that was tested only by checking
  the macOS target alone.
- `ttf-parser` ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html)) or `paste`
  ([RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html)) also fail on macOS for
  most of the others. egui 0.38.1 has neither.

These say "unmaintained", not "vulnerable". Ignoring one needs human review and an ADR.

**Wide-gamut color.** A window is accurate on a wide-gamut Mac if macOS is told which color space its
pixels are in. Showing colors outside sRGB also needs a wider space, such as Display P3.

- wgpu, the graphics layer under egui, iced and Masonry, has let programs
  [choose the window's color space](https://github.com/gfx-rs/wgpu/pull/9658) since version 30, and
  supports [Display P3 on Metal](https://github.com/gfx-rs/wgpu/blob/v31.0.1/wgpu-hal/src/metal/adapter.rs#L513).
- wgpu 30.0.0 and 30.0.1 showed oversaturated color on such displays;
  [30.0.2 fixed it](https://github.com/gfx-rs/wgpu/pull/10286), and an egui user
  [confirmed the fix](https://github.com/emilk/egui/issues/2712).
- wgpu 27, under egui 0.33.3 and iced 0.14.0, sets no color space, but macOS then applies sRGB itself to
  the 8-bit formats they use (probe: reading the layer's color space after setting its format).
- Neither [egui 0.38.1](https://github.com/emilk/egui/blob/0.38.1/crates/egui-wgpu/src/winit.rs#L353)
  nor [Masonry 0.5.0](https://github.com/linebender/xilem/blob/v0.5.0/masonry_winit/src/vello_util.rs#L181)
  passes the choice on. An egui [HDR option](https://github.com/emilk/egui/pull/8703) is still open.

**File dialogs.** [`rfd`](https://github.com/PolyMeilex/rfd) opens native ones and
[`muda`](https://github.com/tauri-apps/muda) makes native menus. Both passed the licence check. Their
latest releases need Rust 1.92; `rfd` 0.17.2 and `muda` 0.21.2 built on 1.90 (probe). GPUI has
[its own dialogs](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/crates/gpui/src/app.rs#L2242).

**The command line without a display.** A toolkit linked into `cahun` does nothing until the program
starts it. The egui probe took its command-line path before opening any window. It ran on a Mac with a
display, so a machine without one is untested. GTK and Qt differ: their system libraries must be
installed for the program to start (inferred from dynamic linking).

## Shortlist

### egui

A probe on 0.33.3 (Rust 1.90) and 0.38.1 (Rust 1.101) compiled under `#![forbid(unsafe_code)]`, opened a
window and drew one frame with a 16-bit float image, a custom GPU callback, a drag-to-reorder list and
a `muda` menu. It also compiled a call to an `rfd` file dialog, which was not opened. With those
crates, 0.38.1 passed every `cargo deny` check for macOS.

- **Image:** [`register_native_texture`](https://github.com/emilk/egui/blob/0.38.1/crates/egui-wgpu/src/renderer.rs#L870)
  shows a float texture, though the window itself is 8-bit. Uploading 2560 x 1600 pixels of 16-bit
  float took about 4 ms once warm, and up to 10 ms at first (probe). That leaves nearly all of the 100 ms
  for Cahun's processing, which was not measured. 32-bit float textures need wgpu's
  [`FLOAT32_FILTERABLE`](https://github.com/gfx-rs/wgpu/blob/v31.0.1/wgpu-types/src/features.rs#L1501).
- **Staying responsive:** another thread can ask for a redraw when a preview is ready (compiled and
  called in the probe).
- **Controls:** [pinch](https://github.com/emilk/egui/blob/0.38.1/crates/egui-winit/src/lib.rs#L604) and
  [drag and drop](https://github.com/emilk/egui/blob/0.38.1/crates/egui/src/ui.rs#L2904) are built in; a
  tone curve or crop overlay would be drawn by hand. It does not look native: "If you want a GUI that
  looks native, egui is not for you."
- **Accessibility:** on by default in eframe. Custom widgets
  [must describe themselves](https://github.com/emilk/egui/blob/0.38.1/docs/accessibility.md).
- **Licence:** the default fonts are under OFL-1.1 and Ubuntu-font-1.0, which `deny.toml` does not allow.
  Turning off `default_fonts` removes them; Cahun must then supply a font.
- **Upkeep:** five releases between August and December 2026, with breaking changes. The probe needed
  code changes to move from 0.33 to 0.38, because the main `App` method changed.
- **Beyond sRGB:** Cahun could use egui's parts with its own window and color space, instead of eframe.
  This is inferred from the wgpu support above and was not built.

### Slint: blocked by its licence

Slint offers [three licences](https://github.com/slint-ui/slint/blob/v1.19.1/LICENSE.md): GPL-3.0, a
royalty-free one, and a paid one. None is in `deny.toml`.

- Under the GPL, Cahun's own files could stay MIT or Apache-2.0, but
  [the product as a whole is GPL](https://github.com/slint-ui/slint/blob/v1.19.1/FAQ.md).
- The [royalty-free licence](https://github.com/slint-ui/slint/blob/v1.19.1/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md)
  permits desktop programs that credit Slint in an About screen or on a public web page. It excludes
  embedded systems, distributing Slint alone, and programs that expose Slint's API. Those limits make
  it something other than a permissive open-source licence.

Otherwise it is strong: a stable API, native menus,
[drag and drop](https://github.com/slint-ui/slint/blob/v1.19.1/docs/astro/src/content/docs/guide/development/drag-and-drop.mdx)
and pinch. Imported GPU images must be
[8-bit](https://github.com/slint-ui/slint/blob/v1.19.1/internal/core/graphics/wgpu_30.rs#L124), through a
feature named `unstable-wgpu-30`. No color space setting was found.

### Native AppKit through objc2: blocked by `unsafe` and portability

It has the fewest crates, native controls and accessibility, and full control of color. But:

- 1,140 of the 8,784 methods in `objc2-app-kit` 0.3.2 are `unsafe` (probe: counted in its source),
  including setting a button's action. Creating a custom view failed to compile under
  `forbid(unsafe_code)` (probe).
- Linux and Windows would each need another interface.

`docs/architecture/crates.md` can allow `unsafe` in a platform crate, so this conflicts with the
ticket's criterion rather than with the architecture.

### GPUI: the only one with Display P3 built in

- **Color:** a [`use_display_p3`](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/crates/gpui/src/platform.rs#L3154)
  window option, but an [8-bit window](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/crates/gpui_renderer_metal/src/metal_renderer.rs#L186).
  No public way to add a shader was found; its
  [`surface` element](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/crates/gpui/src/elements/surface.rs)
  takes only a macOS video buffer.
- **Licence:** `gpui` passes, but `gpui_platform` brings in MPL-2.0 crates: `cbindgen` (build only) and
  `option-ext` on macOS, and `dwrote` in the wider check.
- **Rust version:** it "makes no guarantees" and
  [tracks the latest stable release](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/README.md);
  0.3.0 failed on 1.90 (probe).
- **Building** needs [full Xcode](https://github.com/zed-industries/gpui/blob/65540dc32469966a7504550f8c730b05b355ec56/docs/src/platforms/macos.md)
  unless shaders are compiled at start-up.
- **Accessibility** has [open correctness work](https://github.com/zed-industries/gpui/issues/679),
  including keyboard focus on macOS and editable text.
- The fork `gpui-ce` 0.3.0 declares Rust 1.95. It was not assessed further.

## Weaker today

- **iced:** the release has no screen reader support; a
  [draft change](https://github.com/iced-rs/iced/pull/3111) is open. Most controls
  [cannot take keyboard focus](https://github.com/iced-rs/iced/issues/489), and pinch
  [is not passed on](https://github.com/iced-rs/iced/pull/3377). It does support custom GPU drawing and
  builds on 1.90. The only stable release in the past two years is 0.14.0.
- **Xilem/Masonry:** the accessibility and pinch foundations are there, but it is self-described alpha,
  has no reorderable list among
  [its widgets](https://github.com/linebender/xilem/tree/v0.5.0/masonry/src/widgets), and its image type
  is [8-bit only](https://docs.rs/peniko/latest/peniko/enum.ImageFormat.html).

## Dropped quickly

| Toolkit | Reason |
|---|---|
| Tauri 2.13.1, Dioxus desktop 0.7.10 | Both bring in MPL-2.0 crates (probe). The interface runs in the system's web view, so each preview must be [sent across to it](https://v2.tauri.app/develop/calling-rust/#returning-array-buffers) |
| Dioxus native 0.7.10 | 15 MPL-2.0 crates and 398 crates in all (probe) |
| GTK 4 (`gtk4` 0.11.5) | Needs the GTK C libraries, under the [LGPL](https://github.com/GNOME/gtk/blob/main/COPYING), which `cargo deny` cannot see; the probe did not build without them. The latest needs Rust 1.92 |
| Qt (`cxx-qt` 0.10.0) | Needs [Qt itself](https://github.com/KDAB/cxx-qt#readme), a large C++ dependency with its own licence |
| FLTK 1.5.24 | [Builds C++ with CMake](https://github.com/fltk-rs/fltk-rs#readme), or downloads prebuilt libraries |
| Vizia 0.5.0, Floem 0.3.0 | MPL-2.0 crates (probe). They need Rust 1.95 and 1.96 |
| Freya 0.5.4 | Draws with Skia, a large C++ library. Licences pass (probe); not assessed further |
| Makepad, Ribir, Azul, Cacao | Last stable release in May 2025, 2024, 2018 and 2022 |

## Not verified

- VoiceOver and keyboard use were not tried in any toolkit. The table reports what each documents or
  has in its source.
- Color was not measured on a wide-gamut display. The wgpu fix rests on its authors' and a user's reports.
- Preview speed was measured only for egui's image upload, not for a full update of a real photo.
- Trackpad pinch was read in source, not tried.
- When iced will next release, and whether egui will add a color space choice, is not known.

## Questions for a person

1. May the minimum Rust version rise to 1.95 for the window? If not, egui means 0.33.3, a year old, with
   two unmaintained crates on macOS to accept.
2. Is accurate sRGB enough on a wide-gamut display for the first release, or must Cahun show colors
   beyond sRGB? The second points to GPUI, AppKit, or egui with Cahun's own window code.
3. Is Slint's royalty-free licence, or MPL-2.0, acceptable? If neither, Slint and GPUI are out.
4. May a macOS platform crate contain `unsafe`? If not, AppKit is out.
5. May the window's dependencies be limited to macOS for now, so that Linux-only advisories do not fail
   CI?
