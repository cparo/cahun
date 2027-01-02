# Architectural Decision Records

This directory records **why** a concrete architectural decision was made: the alternatives
considered, the trade-offs accepted, and the findings that forced a choice. It complements, and is
deliberately separate from, the [architectural specs](../architecture/README.md) which answer
**how** the system is built and link back to these ADRs rather than restating their reasoning.

## Conventions

- **One file per decision**, at `NNNN-slug.md`, numbered zero-padded and monotonically increasing.
  Numbers are **never reused**. New records append to the end of the sequence regardless of which
  architecture section they support.
- Start new records with `cargo xtask new-adr "<decision>" --decided-by <value>`, which fills
  [`0000-template.md`](0000-template.md), takes the next number, and adds the index row.
- **Decided by** is the name of the person who decided, `agent, ratified by <who>`,
  or `agent, unratified`: so it is clear who signed off on each decision.
  `cargo xtask new-adr --decided-by human` fills in the name from `git config user.name`.
- **Status** is `Accepted` or `Superseded by ADR-NNNN`. A record is never deleted or edited to
  reverse its own decision — write a new record and mark the old one superseded.
- Link related records with `[ADR-NNNN](NNNN-slug.md)`; link back to the section under
  [`docs/architecture/`](../architecture/README.md) that the decision supports.

## Index

| ADR | Title | Status | Architecture section |
|---|---|---|---|
| [ADR-0001](0001-the-project-is-licensed-mit-or-apache-2-0-and.md) | The project is licensed MIT OR Apache-2.0 and accepts only permissively licensed dependencies | Accepted | [Project licence](../architecture/licensing.md#project-licence) |
| [ADR-0002](0002-repository-tasks-are-built-in-house-on-std-and.md) | Repository tasks are built in-house on std and anyhow | Accepted | [Repository tasks (xtask)](../architecture/tooling.md#repository-tasks-xtask) |
| [ADR-0003](0003-the-commit-guard-parses-shell-commands-with-python.md) | The commit guard parses shell commands with Python's standard library | Accepted | [Commit gate](../architecture/tooling.md#commit-gate) |
| [ADR-0004](0004-github-actions-are-pinned-to-commit-shas-and.md) | GitHub Actions are pinned to commit SHAs and updated by Dependabot | Accepted | [Continuous integration](../architecture/tooling.md#continuous-integration) |
| [ADR-0005](0005-expired-or-royalty-free-patents-may-be-implemented.md) | Expired or royalty-free patents may be implemented; others need a licensing SDK or review | Accepted | [Patent policy](../architecture/patents.md#patent-policy) |
| [ADR-0006](0006-release-licence-notices-are-generated-in-xtask.md) | Release licence notices are generated in xtask | Accepted | [Licence notices](../architecture/releases.md#licence-notices) |
| [ADR-0007](0007-one-job-publishes-a-release-once-every-system-s.md) | One job publishes a release once every system's build passes | Accepted | [Publishing](../architecture/releases.md#publishing) |
| [ADR-0008](0008-pull-request-descriptions-must-name-xtask-and.md) | Pull request descriptions must name xtask and existing-test changes | Accepted | [Pull request checks](../architecture/tooling.md#pull-request-checks) |
| [ADR-0009](0009-the-checks-inventory-is-hand-written-with-its.md) | The checks inventory is hand-written, with its paths link-checked | Accepted | [Safety and Quality Checks](../architecture/checks.md#safety-and-quality-checks) |
| [ADR-0010](0010-the-agent-reads-patent-status-from-google-patents.md) | The agent reads patent status from Google Patents and a human checks only when that fails | Accepted | [Patent policy](../architecture/patents.md#patent-policy) |
| [ADR-0011](0011-agent-instructions-do-not-repeat-what-mechanical.md) | Agent instructions do not repeat what mechanical checks enforce | Accepted | [Instructions that overlap a check](../architecture/checks.md#instructions-that-overlap-a-check) |
| [ADR-0012](0012-coding-agents-open-a-pull-request-when-done-and-a.md) | Coding agents open a pull request when done and a person merges it | Accepted | [Agent pull requests](../architecture/tooling.md#agent-pull-requests) |
| [ADR-0013](0013-a-request-that-names-a-gated-action-is-its.md) | A request that names a gated action is its approval | Accepted | [Agent approval gates](../architecture/tooling.md#agent-approval-gates) |
| [ADR-0014](0014-cahun-targets-macos-on-apple-silicon-first-and.md) | Cahun targets macOS on Apple silicon first and keeps an MSRV of 1.90 | Accepted | [Target platforms and Rust versions](../architecture/tooling.md#target-platforms-and-rust-versions) |
| [ADR-0015](0015-cahun-is-one-program-over-a-core-crate-and-three.md) | Cahun is one program over a core crate and three file crates | Accepted | [Crate map](../architecture/crates.md#crate-map) |
| [ADR-0016](0016-file-crates-stay-independent-and-third-party-types.md) | File crates stay independent and third-party types stay inside their crate | Accepted | [Dependency rules](../architecture/crates.md#dependency-rules) |
| [ADR-0017](0017-image-processing-and-raw-file-reading-are-built-in.md) | Image processing and raw file reading are built in-house | Accepted | [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code) |
| [ADR-0018](0018-presets-are-toml-files-read-and-written-with-toml.md) | Presets are TOML files read and written with toml and serde | Accepted | [Preset file format](../architecture/presets.md#preset-file-format) |
| [ADR-0019](0019-six-domain-constraints-govern-every-change.md) | Six domain constraints govern every change | Accepted | [Rules every change must respect](../architecture/constraints.md#rules-every-change-must-respect) |
| [ADR-0020](0020-agents-also-ask-before-changing-rendered-output.md) | Agents also ask before changing rendered output, relaxing a constraint or adding a photo | Accepted | [Agent approval gates](../architecture/tooling.md#agent-approval-gates) |
| [ADR-0021](0021-raw-import-reads-and-displays-metadata-from-the.md) | Raw import reads and displays metadata from the start | Accepted | [Metadata](../architecture/raw-import.md#metadata) |
| [ADR-0022](0022-patent-research-covers-named-imaging-areas-and.md) | Patent research covers named imaging areas and skips textbook methods | Accepted | [Areas that need research](../architecture/patents.md#areas-that-need-research) |
| [ADR-0023](0023-releases-are-an-unsigned-zip-for-apple-silicon.md) | Releases are an unsigned zip for Apple silicon Macs until signing is asked for | Accepted | [Release artifacts](../architecture/releases.md#release-artifacts) |
| [ADR-0024](0024-each-edit-setting-s-range-and-default-is-defined.md) | Each edit setting's range and default is defined once in the core | Accepted | [Edit settings](../architecture/crates.md#edit-settings) |
| [ADR-0025](0025-editing-is-a-non-destructive-ordered-chain-of.md) | Editing is a non-destructive ordered chain of edits | Accepted | [Edit chain](../architecture/editing.md#edit-chain) |
| [ADR-0026](0026-presets-keep-global-edits-whole-and-positioned.md) | Presets keep global edits whole and positioned edits without their positions | Accepted | [Global and positioned edits](../architecture/editing.md#global-and-positioned-edits) |
| [ADR-0027](0027-processing-has-a-fixed-sensor-stage-before-the.md) | Processing has a fixed sensor stage before the free edit chain | Accepted | [Sensor stage](../architecture/sensor-stage.md#sensor-stage) |
| [ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md) | A project file holds the sensor values with the edits | Accepted | [Project file](../architecture/projects.md#project-file) |
| [ADR-0029](0029-the-main-branch-accepts-only-pull-requests-that.md) | The main branch accepts only pull requests that pass every check | Accepted | [Repository settings](../architecture/tooling.md#repository-settings) |
| [ADR-0030](0030-x-trans-files-are-demosaiced-with-markesteijn-s.md) | X-Trans files are demosaiced with Markesteijn's algorithm | Accepted | [Sensor stage](../architecture/sensor-stage.md#sensor-stage) |
| [ADR-0031](0031-the-command-line-is-parsed-with-lexopt.md) | The command line is parsed with lexopt | Accepted | [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code) |
| [ADR-0032](0032-photo-metadata-is-a-list-of-named-fields-defined.md) | Photo metadata is a list of named fields defined in the core | Accepted | [Metadata](../architecture/raw-import.md#metadata) |
| [ADR-0033](0033-tiff-files-are-written-with-the-tiff-crate.md) | TIFF files are written with the tiff crate | Accepted | [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code) |
| [ADR-0034](0034-the-x-e3-s-colors-are-converted-with-dcraw-s.md) | The X-E3's colors are converted with dcraw's published matrix | Accepted | [Sensor values](../architecture/raw-import.md#sensor-values) |
| [ADR-0035](0035-the-first-image-is-linear-srgb-with-limited.md) | The first image is linear sRGB with limited highlights and the recorded exposure bias | Accepted | [Sensor stage](../architecture/sensor-stage.md#sensor-stage) |
| [ADR-0036](0036-a-local-prototype-of-trous-wavelet-sharpening-may.md) | A local prototype of à trous wavelet sharpening may be built despite open patent questions | Accepted | [Patent policy](../architecture/patents.md#patent-policy) |
| [ADR-0037](0037-jpeg-files-are-written-with-the-jpeg-encoder-crate.md) | JPEG files are written with the jpeg-encoder crate | Accepted | [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code) |
| [ADR-0038](0038-sharpening-uses-trous-wavelets-on-luminance-only.md) | Sharpening uses à trous wavelets on luminance only, with a noise threshold and a detail limit | Accepted | [Sharpening](../architecture/editing.md#sharpening) |
| [ADR-0039](0039-noise-reduction-is-a-sensor-stage-step-with-one.md) | Noise reduction is a sensor stage step with one amount | Accepted | [Noise reduction](../architecture/sensor-stage.md#noise-reduction) |
| [ADR-0040](0040-a-local-prototype-of-same-color-averaging-for.md) | A local prototype of same-color averaging for noise reduction may be built despite open patent questions | Accepted | [Patent policy](../architecture/patents.md#patent-policy) |
| [ADR-0041](0041-noise-reduction-averages-nearby-sensor-values-of.md) | Noise reduction averages nearby sensor values of the same color, and the amount scales the noise level | Accepted | [Noise reduction](../architecture/sensor-stage.md#noise-reduction) |
| [ADR-0042](0042-cahun-may-include-same-color-noise-reduction-with.md) | Cahun may include same-color noise reduction, with the noise level set by each pixel's own value | Accepted | [Noise reduction](../architecture/sensor-stage.md#noise-reduction) |
| [ADR-0043](0043-edits-work-in-oklab-and-light-is-mixed-in-linear.md) | Edits work in Oklab, and light is mixed in linear RGB | Accepted | [Working color space](../architecture/editing.md#working-color-space) |
| [ADR-0044](0044-a-photo-opens-with-a-visible-tone-curve-and-the.md) | A photo opens with a visible tone curve, and the dynamic range push is built in | Accepted | [Starting chain](../architecture/editing.md#starting-chain) |
| [ADR-0045](0045-sharpening-works-on-oklab-lightness.md) | Sharpening works on Oklab lightness | Accepted | [Sharpening](../architecture/editing.md#sharpening) |
| [ADR-0046](0046-white-balance-is-a-temperature-and-a-tint-that.md) | White balance is a temperature and a tint that start as shot | Accepted | [White balance](../architecture/sensor-stage.md#white-balance) |
| [ADR-0047](0047-a-photo-opens-with-exposure-and-then-a-tone-curve.md) | A photo opens with exposure and then a tone curve, and new edits go at the end | Accepted | [Starting chain](../architecture/editing.md#starting-chain) |
| [ADR-0048](0048-the-tone-curve-is-a-bezier-curve-in-stops-with-a.md) | The tone curve is a Bezier curve in stops, with a setting for how far saturation follows its slope | Accepted | [Tone curve](../architecture/editing.md#tone-curve) |
| [ADR-0049](0049-the-starting-tone-curve-is-chosen-by-how-far-above.md) | The starting tone curve is chosen by how far above white the file can record | Accepted | [Starting chain](../architecture/editing.md#starting-chain) |
| [ADR-0050](0050-photos-are-turned-upright-at-the-end-of-the-sensor.md) | Photos are turned upright at the end of the sensor stage | Accepted | [Orientation](../architecture/compose.md#orientation) |
| [ADR-0051](0051-cropping-and-straightening-are-one-edit-compose.md) | Cropping and straightening are one edit, compose, that sets a frame without discarding pixels | Accepted | [Compose edit](../architecture/compose.md#compose-edit) |
| [ADR-0052](0052-a-photo-cropped-in-the-camera-opens-with-that-crop.md) | A photo cropped in the camera opens with that crop, and presets keep it as shot | Accepted | [Compose in starting chains and presets](../architecture/compose.md#compose-in-starting-chains-and-presets) |
| [ADR-0053](0053-a-compose-edit-keeps-its-guide-and-the-default-is.md) | A compose edit keeps its guide, and the default is the golden ratio | Accepted | [Guides](../architecture/compose.md#guides) |
| [ADR-0054](0054-a-preset-lists-the-sensor-stage-settings-and-then.md) | A preset lists the sensor stage settings and then one TOML block per edit | Accepted | [Preset file format](../architecture/presets.md#preset-file-format) |
| [ADR-0055](0055-a-mistake-in-a-preset-stops-the-command-line-and.md) | A mistake in a preset stops the command line, and the window offers to skip the faulty edit | Accepted | [Preset file format](../architecture/presets.md#preset-file-format) |
| [ADR-0056](0056-a-preset-is-applied-with-an-option-of-the-develop.md) | A preset is applied with an option of the develop command | Accepted | [Preset file format](../architecture/presets.md#preset-file-format) |
| [ADR-0057](0057-each-edit-has-a-version-that-goes-up-when-its.md) | Each edit has a version that goes up when its output changes beyond tolerance | Accepted | [Edit chain](../architecture/editing.md#edit-chain) |
| [ADR-0058](0058-a-released-edit-setting-or-version-may-be-removed.md) | A released edit, setting or version may be removed, and using it is then an error | Accepted | [Edit chain](../architecture/editing.md#edit-chain) |
| [ADR-0059](0059-the-window-shows-the-edit-chain-as-a-strip-of.md) | The window shows the edit chain as a strip of steps under the photo | Accepted | [Layout](../architecture/window.md#layout) |
| [ADR-0060](0060-a-wipe-compares-the-image-at-the-selected-step.md) | A wipe compares the image at the selected step with the finished one | Accepted | [Wipe](../architecture/window.md#wipe) |
| [ADR-0061](0061-undo-covers-each-finished-adjustment-until-the.md) | Undo covers each finished adjustment until the photo is closed | Accepted | [Undo](../architecture/window.md#undo) |
| [ADR-0062](0062-an-edit-can-be-skipped-without-removing-it-and.md) | An edit can be skipped without removing it, and presets leave it out | Accepted | [Skipped edits](../architecture/editing.md#skipped-edits) |
| [ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md) | The window is built with iced and shows sRGB | Accepted | [Drawing and color](../architecture/window.md#drawing-and-color) |
| [ADR-0064](0064-three-outdated-crates-under-iced-are-accepted.md) | Three outdated crates under iced are accepted until iced drops them | Accepted | [Dependency licences](../architecture/licensing.md#dependency-licences) |
| [ADR-0065](0065-menus-are-drawn-in-the-window-and-file-dialogs-use.md) | Menus are drawn in the window and file dialogs use rfd | Accepted | [Menus and dialogs](../architecture/window.md#menus-and-dialogs) |
| [ADR-0066](0066-common-actions-have-shortcuts-but-full-keyboard.md) | Common actions have shortcuts but full keyboard control is not promised | Accepted | [Keyboard](../architecture/window.md#keyboard) |
| [ADR-0067](0067-all-image-processing-runs-on-the-processor.md) | All image processing runs on the processor | Accepted | [Where processing runs](../architecture/preview.md#where-processing-runs) |
| [ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md) | The preview is quick while a control moves and exact once it is released | Accepted | [Quick and exact previews](../architecture/preview.md#quick-and-exact-previews) |
| [ADR-0069](0069-white-balance-is-previewed-by-re-tinting-and-noise.md) | White balance is previewed by re-tinting and noise reduction comes before it | Accepted | [Shortcuts in the quick preview](../architecture/preview.md#shortcuts-in-the-quick-preview) |
| [ADR-0070](0070-the-100-ms-rule-allows-an-approximate-preview-and.md) | The 100 ms rule allows an approximate preview and exempts noise reduction | Accepted | [Rules every change must respect](../architecture/constraints.md#rules-every-change-must-respect) |
| [ADR-0071](0071-exports-are-srgb-with-a-color-profile-that-cahun.md) | Exports are sRGB with a color profile that Cahun builds | Accepted | [Exported color](../architecture/export.md#exported-color) |
| [ADR-0072](0072-an-export-holds-only-the-metadata-flagged-for.md) | An export holds only the metadata flagged for inclusion | Accepted | [Exported metadata](../architecture/export.md#exported-metadata) |
| [ADR-0073](0073-export-settings-are-kept-for-each-format-and-saved.md) | Export settings are kept for each format and saved in presets and projects | Accepted | [Export settings](../architecture/export.md#export-settings) |
| [ADR-0074](0074-only-the-window-may-replace-a-file-and-only-after.md) | Only the window may replace a file and only after confirmation | Accepted | [Existing files](../architecture/export.md#existing-files) |
| [ADR-0075](0075-rendered-output-is-compared-with-baselines-by.md) | Rendered output is compared with baselines by weighted MS-SSIM | Accepted | [Comparison with baselines](../architecture/baselines.md#comparison-with-baselines) |
| [ADR-0076](0076-baselines-use-small-test-images-and-mostly-cover.md) | Baselines use small test images and mostly cover one edit version each | Accepted | [Test images for baselines](../architecture/baselines.md#test-images-for-baselines) |
| [ADR-0077](0077-a-person-settles-each-flagged-rendering-change-in.md) | A person settles each flagged rendering change in one of four ways | Accepted | [Flagged changes](../architecture/baselines.md#flagged-changes) |
| [ADR-0078](0078-projects-store-sensor-values-uncompressed.md) | Projects store sensor values uncompressed | Accepted | [Project layout](../architecture/projects.md#project-layout) |
| [ADR-0079](0079-one-crate-reads-and-writes-both-presets-and.md) | One crate reads and writes both presets and projects | Accepted | [Crate map](../architecture/crates.md#crate-map) |
| [ADR-0080](0080-projects-are-read-and-written-as-zip-archives-with.md) | Projects are read and written as ZIP archives with rawzip | Accepted | [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code) |
| [ADR-0081](0081-a-project-puts-what-never-changes-first-and-keeps.md) | A project puts what never changes first and keeps each field's own identifier | Accepted | [Project layout](../architecture/projects.md#project-layout) |
| [ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md) | The window asks to start a project and then saves it by itself | Accepted | [Starting a project](../architecture/projects.md#starting-a-project) |
| [ADR-0083](0083-a-save-changes-a-copy-of-the-project-and-renames.md) | A save changes a copy of the project and renames it over the old one | Accepted | [Protecting the saved project](../architecture/projects.md#protecting-the-saved-project) |
| [ADR-0084](0084-a-snapshot-keeps-a-named-state-inside-the-project.md) | A snapshot keeps a named state inside the project | Accepted | [Snapshots](../architecture/projects.md#snapshots) |
| [ADR-0085](0085-a-project-with-edits-cahun-cannot-use-opens-after.md) | A project with edits Cahun cannot use opens after a snapshot is taken | Accepted | [Mistakes in projects](../architecture/projects.md#mistakes-in-projects) |
| [ADR-0086](0086-the-develop-command-accepts-a-project.md) | The develop command accepts a project | Accepted | [Projects on the command line](../architecture/projects.md#projects-on-the-command-line) |
| [ADR-0087](0087-the-export-panel-shows-which-metadata-is-included.md) | The export panel shows which metadata is included and marks what may identify someone | Accepted | [Exported metadata](../architecture/export.md#exported-metadata) |
| [ADR-0088](0088-the-local-date-and-time-come-from-jiff.md) | The local date and time come from jiff | Accepted | [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code) |
| [ADR-0089](0089-the-interface-is-in-english-only.md) | The interface is in English only | Accepted | [Menus and dialogs](../architecture/window.md#menus-and-dialogs) |
| [ADR-0090](0090-cahun-may-include-trous-sharpening-under-three.md) | Cahun may include à trous sharpening under three rules, with patent questions left open | Accepted | [Sharpening](../architecture/editing.md#sharpening) |
| [ADR-0091](0091-hot-pixels-are-found-in-each-photo-and-fixed.md) | Hot pixels are found in each photo and fixed before noise reduction | Accepted | [Hot pixels](../architecture/sensor-stage.md#hot-pixels) |
| [ADR-0092](0092-chroma-follows-the-tone-curve-s-slope-with-patent.md) | Chroma follows the tone curve's slope, with patent questions left open | Accepted | [Tone curve](../architecture/editing.md#tone-curve) |
| [ADR-0093](0093-the-window-holds-one-photo-and-opens-files-four.md) | The window holds one photo and opens files four ways | Accepted | [Opening a photo](../architecture/window.md#opening-a-photo) |
| [ADR-0094](0094-an-opening-panel-offers-the-last-used-preset-and-a.md) | An opening panel offers the last-used preset and a project | Accepted | [Opening panel](../architecture/window.md#opening-panel) |
| [ADR-0095](0095-presets-are-listed-from-one-folder.md) | Presets are listed from one folder | Accepted | [Presets folder](../architecture/presets.md#presets-folder) |
| [ADR-0096](0096-applying-a-preset-to-an-open-project-is-one-undo.md) | Applying a preset to an open project is one undo step | Accepted | [Applying a preset to an open project](../architecture/presets.md#applying-a-preset-to-an-open-project) |
| [ADR-0097](0097-closing-and-quitting-wait-for-saves-and-exports.md) | Closing and quitting wait for saves and exports | Accepted | [Closing and quitting](../architecture/window.md#closing-and-quitting) |
| [ADR-0098](0098-cahun-app-and-a-small-macos-crate-connect-cahun-to.md) | Cahun.app and a small macOS crate connect Cahun to the Finder | Accepted | [App bundle](../architecture/releases.md#app-bundle) |
| [ADR-0099](0099-requests-to-google-patents-are-paced-by-a-hook-and.md) | Requests to Google Patents are paced by a hook and stop when it refuses | Accepted | [Google Patents requests](../architecture/patents.md#google-patents-requests) |
| [ADR-0100](0100-patent-claims-are-read-from-each-patent-s-pdf.md) | Patent claims are read from each patent's PDF | Accepted | [Patent claims](../architecture/patents.md#patent-claims) |
| [ADR-0101](0101-noise-reduction-stays-approved-with-noise-measured.md) | Noise reduction stays approved, with noise measured from spread, no cutoff and no use of ISO | Accepted | [Noise reduction](../architecture/sensor-stage.md#noise-reduction) |
| [ADR-0102](0102-cahun-may-include-the-hot-pixel-fix-with-the.md) | Cahun may include the hot pixel fix, with the detail check first and noise taken from neighbors | Accepted | [Hot pixels](../architecture/sensor-stage.md#hot-pixels) |
| [ADR-0103](0103-cahun-builds-its-own-ms-ssim-for-tests-only.md) | Cahun builds its own MS-SSIM, for tests only | Accepted | [Comparison with baselines](../architecture/baselines.md#comparison-with-baselines) |
| [ADR-0104](0104-one-step-of-tint-is-1-3000-in-cie-1960-uv.md) | One step of tint is 1/3000 in CIE 1960 uv | Accepted | [White balance](../architecture/sensor-stage.md#white-balance) |
| [ADR-0105](0105-markesteijn-s-algorithm-runs-with-three-passes.md) | Markesteijn's algorithm runs with three passes | Accepted | [Sensor stage](../architecture/sensor-stage.md#sensor-stage) |
| [ADR-0106](0106-sharpening-settings-start-from-the-prototype-s.md) | Sharpening settings start from the prototype's ranges and defaults | Accepted | [Sharpening](../architecture/editing.md#sharpening) |
| [ADR-0107](0107-the-first-controls-wait-for-projects.md) | The first controls wait for projects | Accepted | [Starting a project](../architecture/projects.md#starting-a-project) |
| [ADR-0108](0108-the-last-preset-used-is-kept-in-a-toml-settings.md) | The last preset used is kept in a TOML settings file | Accepted | [Settings file](../architecture/window.md#settings-file) |
| [ADR-0109](0109-a-project-keeps-the-frame-as-the-user-placed-it.md) | A project keeps the frame as the user placed it | Accepted | [Placed frame](../architecture/compose.md#placed-frame) |
| [ADR-0110](0110-compose-is-in-use-while-its-step-is-selected-and.md) | Compose is in use while its step is selected, and straightening is a mode | Accepted | [Composing in the window](../architecture/compose.md#composing-in-the-window) |
| [ADR-0111](0111-a-ratio-from-a-preset-takes-effect-once-the-user.md) | A ratio from a preset takes effect once the user accepts a frame | Accepted | [Compose in starting chains and presets](../architecture/compose.md#compose-in-starting-chains-and-presets) |
| [ADR-0112](0112-presets-are-read-setting-by-setting-without-serde.md) | Presets are read setting by setting, without serde, to find every mistake | Accepted | [Mistakes in presets](../architecture/presets.md#mistakes-in-presets) |
| [ADR-0113](0113-close-to-black-a-tone-curve-changes-lightness.md) | Close to black, a tone curve changes lightness alone and without a jump | Accepted | [Tone curve](../architecture/editing.md#tone-curve) |
| [ADR-0114](0114-markesteijn-s-algorithm-matches-dcraw-except-for.md) | Markesteijn's algorithm matches dcraw except for precision, limits, borders and blocks | Accepted | [Sensor stage](../architecture/sensor-stage.md#sensor-stage) |
| [ADR-0115](0115-the-color-profile-is-icc-version-4-4-with-srgb-s.md) | The color profile is ICC version 4.4 with sRGB's curve as a formula | Accepted | [Exported color](../architecture/export.md#exported-color) |
| [ADR-0116](0116-noise-is-measured-with-a-correction-for-chance-and.md) | Noise is measured with a correction for chance and for detail, and weights fade close to an exponential | Accepted | [Noise reduction](../architecture/sensor-stage.md#noise-reduction) |
| [ADR-0117](0117-a-light-s-temperature-and-tint-follow-krystek-s.md) | A light's temperature and tint follow Krystek's blackbody formula | Accepted | [White balance](../architecture/sensor-stage.md#white-balance) |
| [ADR-0118](0118-a-hot-pixel-is-above-1-5-times-its-brightest.md) | A hot pixel is above 1.5 times its brightest neighbor plus 6 times the noise | Accepted | [Hot pixels](../architecture/sensor-stage.md#hot-pixels) |
| [ADR-0119](0119-both-steps-that-compare-with-the-noise-share-one.md) | Both steps that compare with the noise share one measurement and one warning | Accepted | [Hot pixels](../architecture/sensor-stage.md#hot-pixels) |
| [ADR-0120](0120-close-to-black-sharpening-changes-lightness-alone.md) | Close to black, sharpening changes lightness alone, and it never reverses a hue | Accepted | [Sharpening](../architecture/editing.md#sharpening) |
| [ADR-0121](0121-baselines-are-kept-uncompressed-in-a-test-support.md) | Baselines are kept uncompressed in a test support crate | Accepted | [Comparison with baselines](../architecture/baselines.md#comparison-with-baselines) |
| [ADR-0122](0122-steps-on-sensor-values-are-compared-by-the-sensor.md) | Steps on sensor values are compared by the sensor stage's image | Accepted | [Test images for baselines](../architecture/baselines.md#test-images-for-baselines) |
| [ADR-0123](0123-flagged-changes-are-settled-one-at-a-time-as-they.md) | Flagged changes are settled one at a time, as they were shown | Accepted | [Flagged changes](../architecture/baselines.md#flagged-changes) |
| [ADR-0124](0124-the-window-fits-a-photo-to-srgb-first-and-then.md) | The window fits a photo to sRGB first and then reduces it | Accepted | [Drawing and color](../architecture/window.md#drawing-and-color) |
| [ADR-0125](0125-the-window-relies-on-macos-to-mark-its-surface-as.md) | The window relies on macOS to mark its surface as sRGB | Accepted | [Drawing and color](../architecture/window.md#drawing-and-color) |
| [ADR-0126](0126-iced-and-rfd-are-built-with-as-few-features-as.md) | iced and rfd are built with as few features as possible | Accepted | [In-house and third-party code](../architecture/crates.md#in-house-and-third-party-code) |
| [ADR-0127](0127-cahun-is-offered-for-all-camera-raw-files-so-that.md) | Cahun is offered for all camera raw files so that it does not take over RAF files | Accepted | [App bundle](../architecture/releases.md#app-bundle) |
| [ADR-0128](0128-quitting-waits-by-extending-the-application.md) | Quitting waits by extending the application delegate that winit sets | Accepted | [Closing and quitting](../architecture/window.md#closing-and-quitting) |
| [ADR-0129](0129-a-project-names-every-part-of-its-entries-and.md) | A project names every part of its entries and refuses what it does not know | Accepted | [Project entries](../architecture/projects.md#project-entries) |
| [ADR-0130](0130-each-step-starts-its-own-threads-and-can-be.md) | Each step starts its own threads and can be abandoned | Accepted | [Where processing runs](../architecture/preview.md#where-processing-runs) |
| [ADR-0131](0131-a-save-writes-only-what-differs-in-a-copy-that-is.md) | A save writes only what differs in a copy that is made under a name unlikely to result in a collision | Accepted | [Protecting the saved project](../architecture/projects.md#protecting-the-saved-project) |
| [ADR-0132](0132-after-a-failed-save-the-system-is-told-not-to-quit.md) | After a failed save the system is told not to quit and the window ends the program itself | Accepted | [Closing and quitting](../architecture/window.md#closing-and-quitting) |
| [ADR-0133](0133-a-quick-preview-is-reduced-before-anything-else.md) | A quick preview is reduced before anything else and sharpening's scales are matched to it | Accepted | [Shortcuts in the quick preview](../architecture/preview.md#shortcuts-in-the-quick-preview) |
| [ADR-0134](0134-the-newest-edits-are-previewed-next-and-no-older.md) | The newest edits are previewed next and no older picture replaces a newer one | Accepted | [Quick and exact previews](../architecture/preview.md#quick-and-exact-previews) |
| [ADR-0135](0135-the-strip-s-pictures-are-averaged-before-colors.md) | The strip's pictures are averaged before colors are limited and drawn with Cahun's own GPU code | Accepted | [Step pictures, histogram and wipe](../architecture/preview.md#step-pictures-histogram-and-wipe) |
| [ADR-0136](0136-undo-first-finishes-a-movement-or-drops-typing-and.md) | Undo first finishes a movement or drops typing and never changes the chain from a field | Accepted | [Undo](../architecture/window.md#undo) |
| [ADR-0137](0137-a-zoomed-quick-preview-calculates-only-the-visible.md) | A zoomed quick preview calculates only the visible part with the margin that each edit states | Accepted | [Zoom](../architecture/preview.md#zoom) |
| [ADR-0138](0138-the-whole-photo-is-kept-as-shown-and-only-its.md) | The whole photo is kept as shown and only its visible part is on the graphics processor | Accepted | [Zoom](../architecture/preview.md#zoom) |
| [ADR-0139](0139-the-picker-averages-a-fixed-square-of-camera.md) | The picker averages a fixed square of camera colors and refuses what it cannot make neutral | Accepted | [White balance](../architecture/sensor-stage.md#white-balance) |
| [ADR-0140](0140-every-number-has-one-kind-of-control-and-the.md) | Every number has one kind of control and the temperature slider is even in mired | Accepted | [Controls of numbers](../architecture/window.md#controls-of-numbers) |
| [ADR-0141](0141-a-drag-on-a-tone-curve-slides-along-its-limits-and.md) | A drag on a tone curve slides along its limits and changes no other point | Accepted | [Tone curve editor](../architecture/window.md#tone-curve-editor) |
| [ADR-0142](0142-a-histogram-of-256-bars-is-only-shown-and-no-curve.md) | A histogram of 256 bars is only shown and no curve comes from it | Accepted | [Step pictures, histogram and wipe](../architecture/preview.md#step-pictures-histogram-and-wipe) |
| [ADR-0143](0143-both-sides-of-the-wipe-are-always-made-from-the.md) | Both sides of the wipe are always made from the same edits | Accepted | [Step pictures, histogram and wipe](../architecture/preview.md#step-pictures-histogram-and-wipe) |
| [ADR-0144](0144-an-export-replaces-only-the-file-that-was-there.md) | An export replaces only the file that was there when the save dialog closed | Accepted | [Existing files](../architecture/export.md#existing-files) |
| [ADR-0145](0145-an-export-starts-from-the-sensor-values-on-half-of.md) | An export starts from the sensor values on half of the cores | Accepted | [Exporting from the window](../architecture/export.md#exporting-from-the-window) |
| [ADR-0146](0146-a-failed-export-stops-closing-and-quitting.md) | A failed export stops closing and quitting | Accepted | [Closing and quitting](../architecture/window.md#closing-and-quitting) |
| [ADR-0147](0147-the-last-preset-used-is-written-once-a-project-or.md) | The last preset used is written once a project or export exists | Accepted | [Settings file](../architecture/window.md#settings-file) |
| [ADR-0148](0148-skipping-a-preset-s-mistakes-drops-faulty-edits.md) | Skipping a preset's mistakes drops faulty edits whole and resets faulty settings | Accepted | [Mistakes in presets](../architecture/presets.md#mistakes-in-presets) |
| [ADR-0149](0149-the-list-of-presets-has-limits-and-the-finder.md) | The list of presets has limits and the Finder shows their folder | Accepted | [Presets folder](../architecture/presets.md#presets-folder) |
| [ADR-0150](0150-cahun-asks-before-a-saved-preset-replaces-a-file.md) | Cahun asks before a saved preset replaces a file that may have comments | Accepted | [Saving a preset](../architecture/presets.md#saving-a-preset) |
| [ADR-0151](0151-frames-are-on-whole-pixels-and-impossible-ratios.md) | Frames are on whole pixels, and impossible ratios are refused or ignored | Accepted | [Ratios](../architecture/compose.md#ratios) |
| [ADR-0152](0152-a-strip-picture-shows-the-frame-of-its-step-and-a.md) | A strip picture shows the frame of its step, and a histogram counts the whole photo | Accepted | [Step pictures, histogram and wipe](../architecture/preview.md#step-pictures-histogram-and-wipe) |
| [ADR-0153](0153-saved-presets-leave-out-compose-until-its-controls.md) | Saved presets leave out compose until its controls exist | Superseded by ADR-0163 | [Saving a preset](../architecture/presets.md#saving-a-preset) |
| [ADR-0154](0154-a-frame-shifts-before-it-shrinks-and-beyond-a.md) | A frame shifts before it shrinks, and beyond a turned photo lies its mirror image | Accepted | [Fitting the frame](../architecture/compose.md#fitting-the-frame) |
| [ADR-0155](0155-an-action-starts-from-the-frame-it-changes-a-drag.md) | An action starts from the frame it changes: a drag from the one seen, a ratio from the one placed | Accepted | [Placing the frame](../architecture/compose.md#placing-the-frame) |
| [ADR-0156](0156-while-compose-is-in-use-the-preview-leaves-out-its.md) | While compose is in use, the preview leaves out its frame | Accepted | [The photo while compose is in use](../architecture/preview.md#the-photo-while-compose-is-in-use) |
| [ADR-0157](0157-turning-around-a-pivot-turns-the-placed-frame-and.md) | Turning around a pivot turns the placed frame, and holds the view | Accepted | [Straightening](../architecture/compose.md#straightening) |
| [ADR-0158](0158-a-project-remembers-the-guide-last-chosen-which.md) | A project remembers the guide last chosen, which changes no image | Accepted | [Guides](../architecture/compose.md#guides) |
| [ADR-0159](0159-the-golden-spiral-is-made-of-quarter-ellipses-and.md) | The golden spiral is made of quarter ellipses, and guides stay while straightening | Accepted | [Guides](../architecture/compose.md#guides) |
| [ADR-0160](0160-snapshots-stay-whole-in-memory-and-are-compared-as.md) | Snapshots stay whole in memory and are compared as they would be written | Accepted | [Snapshots](../architecture/projects.md#snapshots) |
| [ADR-0161](0161-save-as-takes-unsaved-changes-along-and-a-failed.md) | Save As takes unsaved changes along and a failed copy changes nothing | Accepted | [Saving](../architecture/projects.md#saving) |
| [ADR-0162](0162-a-project-with-faulty-edits-is-kept-whole-before.md) | A project with faulty edits is kept whole before it goes on | Accepted | [Mistakes in projects](../architecture/projects.md#mistakes-in-projects) |
| [ADR-0163](0163-saved-presets-keep-the-ratio-and-guide-of-each.md) | Saved presets keep the ratio and guide of each compose edit | Accepted | [Saving a preset](../architecture/presets.md#saving-a-preset) |
| [ADR-0164](0164-an-edit-that-needs-input-has-a-mark-on-its-picture.md) | An edit that needs input has a mark on its picture and a button beside the strip | Accepted | [Strip](../architecture/window.md#strip) |
