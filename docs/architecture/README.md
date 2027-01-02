# Architecture: Cahun

This is an overview of how this application is built.

For the reasons _behind_ our design choices, see our [ADRs](../adrs/README.md).

"Must", "should", and "may" are used according to the conventions defined by the Network Working
Group and IETF. In short:
* "Must" means an absolute requirement.
* "Should" means a recommendation which may be ignored - but only if discussed with or flagged for
  explicit review by a human.
* "May" means an option which can be exercised when it makes sense to do so.

Within this document, "module" refers to the general concept of an interface-bearing unit of
functionality as defined in the `codebase-design` skill. The phrase "Rust module" is used where
specifically describing Rust's own unit of organization below the level of a "crate".

Architecture is documented here down to the level of the application's crates and a _listing_ of
the modules present in each crate. All lower-level documentation (for Rust modules, functions,
methods, etc) belongs _only_ in the RustDoc commentary provided alongside the things being
documented.

## Design Principles

The principles every crate and module follows are in [Design Principles](principles.md).

## Modules

<!-- BEGIN GENERATED INDEX: run `cargo xtask generate-architecture-index` -->

- [Baselines](baselines.md)
  - [Comparison with baselines](baselines.md#comparison-with-baselines)
  - [How MS-SSIM is computed](baselines.md#how-ms-ssim-is-computed)
  - [Limits on the comparison](baselines.md#limits-on-the-comparison)
  - [Test images for baselines](baselines.md#test-images-for-baselines)
  - [Flagged changes](baselines.md#flagged-changes)
- [Safety and Quality Checks](checks.md)
  - [Mechanical checks](checks.md#mechanical-checks)
  - [Agent-followed checks](checks.md#agent-followed-checks)
  - [Instructions that overlap a check](checks.md#instructions-that-overlap-a-check)
- [Compose](compose.md)
  - [Orientation](compose.md#orientation)
  - [Compose edit](compose.md#compose-edit)
  - [Placed frame](compose.md#placed-frame)
  - [Placing the frame](compose.md#placing-the-frame)
  - [Fitting the frame](compose.md#fitting-the-frame)
  - [Angle](compose.md#angle)
  - [Ratios](compose.md#ratios)
  - [Compose in starting chains and presets](compose.md#compose-in-starting-chains-and-presets)
  - [Guides](compose.md#guides)
  - [Composing in the window](compose.md#composing-in-the-window)
  - [Straightening](compose.md#straightening)
  - [Compose overlays](compose.md#compose-overlays)
- [Domain Constraints](constraints.md)
  - [Rules every change must respect](constraints.md#rules-every-change-must-respect)
- [Crates](crates.md)
  - [Crate map](crates.md#crate-map)
  - [In-house and third-party code](crates.md#in-house-and-third-party-code)
  - [Edit settings](crates.md#edit-settings)
  - [Dependency rules](crates.md#dependency-rules)
- [Editing](editing.md)
  - [Edit chain](editing.md#edit-chain)
  - [Skipped edits](editing.md#skipped-edits)
  - [Edit versions](editing.md#edit-versions)
  - [Removing released edits](editing.md#removing-released-edits)
  - [Starting chain](editing.md#starting-chain)
  - [Exposure](editing.md#exposure)
  - [Tone curve](editing.md#tone-curve)
  - [Working color space](editing.md#working-color-space)
  - [Global and positioned edits](editing.md#global-and-positioned-edits)
  - [Sharpening](editing.md#sharpening)
- [Export](export.md)
  - [Export formats](export.md#export-formats)
  - [Export settings](export.md#export-settings)
  - [Exported color](export.md#exported-color)
  - [Exported metadata](export.md#exported-metadata)
  - [Existing files](export.md#existing-files)
  - [Exporting from the window](export.md#exporting-from-the-window)
- [Licensing](licensing.md)
  - [Project licence](licensing.md#project-licence)
  - [Dependency licences](licensing.md#dependency-licences)
- [Patents](patents.md)
  - [Patent policy](patents.md#patent-policy)
  - [Google Patents requests](patents.md#google-patents-requests)
  - [Patent claims](patents.md#patent-claims)
  - [Areas that need research](patents.md#areas-that-need-research)
- [Presets](presets.md)
  - [Preset file format](presets.md#preset-file-format)
  - [Preset layout](presets.md#preset-layout)
  - [Export settings in presets](presets.md#export-settings-in-presets)
  - [Mistakes in presets](presets.md#mistakes-in-presets)
  - [Fallbacks](presets.md#fallbacks)
  - [Presets folder](presets.md#presets-folder)
  - [Applying a preset to an open project](presets.md#applying-a-preset-to-an-open-project)
  - [Saving a preset](presets.md#saving-a-preset)
  - [Presets on the command line](presets.md#presets-on-the-command-line)
- [Preview](preview.md)
  - [Where processing runs](preview.md#where-processing-runs)
  - [Quick and exact previews](preview.md#quick-and-exact-previews)
  - [Shortcuts in the quick preview](preview.md#shortcuts-in-the-quick-preview)
  - [Benchmark](preview.md#benchmark)
  - [Zoom](preview.md#zoom)
  - [Frames](preview.md#frames)
  - [The photo while compose is in use](preview.md#the-photo-while-compose-is-in-use)
  - [Step pictures, histogram and wipe](preview.md#step-pictures-histogram-and-wipe)
  - [Memory](preview.md#memory)
- [Design Principles](principles.md)
  - [Crates map to a logical subsystem or collection of modules of a similar shape and purpose](principles.md#crates-map-to-a-logical-subsystem-or-collection-of-modules-of-a-similar-shape-and-purpose)
  - [Separating platform-dependent and platform-independent code](principles.md#separating-platform-dependent-and-platform-independent-code)
  - [Avoidance of cyclical dependencies](principles.md#avoidance-of-cyclical-dependencies)
  - [Give things in interfaces names that describe what they mean to end users](principles.md#give-things-in-interfaces-names-that-describe-what-they-mean-to-end-users)
  - [Give implementation details names that describe what they do](principles.md#give-implementation-details-names-that-describe-what-they-do)
- [Projects](projects.md)
  - [Project file](projects.md#project-file)
  - [Project layout](projects.md#project-layout)
  - [Project entries](projects.md#project-entries)
  - [Starting a project](projects.md#starting-a-project)
  - [Saving](projects.md#saving)
  - [Protecting the saved project](projects.md#protecting-the-saved-project)
  - [Snapshots](projects.md#snapshots)
  - [Mistakes in projects](projects.md#mistakes-in-projects)
  - [Projects on the command line](projects.md#projects-on-the-command-line)
- [Raw Import](raw-import.md)
  - [Metadata](raw-import.md#metadata)
  - [Sensor values](raw-import.md#sensor-values)
- [Releases](releases.md)
  - [Versions](releases.md#versions)
  - [Release artifacts](releases.md#release-artifacts)
  - [App bundle](releases.md#app-bundle)
  - [Licence notices](releases.md#licence-notices)
  - [Publishing](releases.md#publishing)
- [Sensor stage and its settings](sensor-stage.md)
  - [Sensor stage](sensor-stage.md#sensor-stage)
  - [White balance](sensor-stage.md#white-balance)
    - [White balance picker](sensor-stage.md#white-balance-picker)
  - [Hot pixels](sensor-stage.md#hot-pixels)
  - [Noise reduction](sensor-stage.md#noise-reduction)
- [Developer Tooling](tooling.md)
  - [Repository tasks (xtask)](tooling.md#repository-tasks-xtask)
  - [Onboarding markers](tooling.md#onboarding-markers)
  - [Commit gate](tooling.md#commit-gate)
  - [Continuous integration](tooling.md#continuous-integration)
  - [Repository settings](tooling.md#repository-settings)
  - [Target platforms and Rust versions](tooling.md#target-platforms-and-rust-versions)
  - [Pull request checks](tooling.md#pull-request-checks)
  - [Agent approval gates](tooling.md#agent-approval-gates)
  - [Agent pull requests](tooling.md#agent-pull-requests)
- [Window](window.md)
  - [Layout](window.md#layout)
  - [Controls of numbers](window.md#controls-of-numbers)
  - [Tone curve editor](window.md#tone-curve-editor)
  - [Opening a photo](window.md#opening-a-photo)
  - [Opening panel](window.md#opening-panel)
  - [Settings file](window.md#settings-file)
  - [Closing and quitting](window.md#closing-and-quitting)
  - [Files opened from the Finder](window.md#files-opened-from-the-finder)
  - [Strip](window.md#strip)
  - [Wipe](window.md#wipe)
  - [Undo](window.md#undo)
  - [Drawing and color](window.md#drawing-and-color)
  - [Menus and dialogs](window.md#menus-and-dialogs)
  - [Keyboard](window.md#keyboard)

<!-- END GENERATED INDEX -->
