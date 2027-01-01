//! The project-specific facts the repository tasks need, kept in this one file so the rest of
//! `xtask` stays generic. Each table mirrors a section of the architecture documents; change both
//! together.

use crate::bundle::{Bundle, FileType};
use crate::crate_rules::{Kind, Platform};
use crate::dist::ReleaseTarget;

/// The product's display name, used in release artifact names and the licence notices' heading.
pub const DISPLAY_NAME: &str = "Cahun";

/// The workspace crate whose executable a release ships, and the only crate that may depend on a
/// platform crate (docs/architecture/crates.md "Dependency rules").
pub const BINARY_CRATE: Option<&str> = Some("cahun");

/// The only file of [`BINARY_CRATE`] that may name a platform crate.
pub const BINARY_PLATFORM_MODULE: &str = "src/platform.rs";

/// Every workspace crate and its kind, as in docs/architecture/crates.md "Crate map". A new crate
/// gets a row when it is created.
pub const CRATES: &[(&str, Kind)] = &[
    ("editor_core", Kind::Core),
    ("raw_import", Kind::Io),
    ("image_export", Kind::Io),
    ("edit_files", Kind::Io),
    ("macos_platform", Kind::Platform),
    ("editor_ui", Kind::Ui),
    ("cahun", Kind::Binary),
    ("test_files", Kind::TestSupport),
    ("baselines", Kind::TestSupport),
    ("xtask", Kind::Tooling),
];

/// The crate with the baselines of rendered output (docs/architecture/baselines.md).
pub const BASELINES_CRATE: &str = "baselines";

/// Its example program that shows and settles flagged changes.
pub const BASELINES_PROGRAM: &str = "flagged_changes";

/// The folder of the baselines, each in a file `<name>.baseline`.
pub const BASELINES_DIR: &str = "crates/baselines/approved/";

/// The list of difference thresholds: a name, a space and a number on each line.
pub const THRESHOLDS_FILE: &str = "crates/baselines/thresholds.txt";

/// Every crate of [`Kind::Platform`]. Only these crates may hold platform-specific code.
pub const PLATFORMS: &[Platform] = &[Platform {
    name: "macos_platform",
    target: "cfg(target_os = \"macos\")",
    bindings: &["objc2", "block2"],
}];

/// Crates allowed to contain `unsafe` code anywhere.
pub const UNSAFE_ALLOWED: &[&str] = &[];

/// Crates allowed `unsafe` in one module and its submodules only, and that module's path without
/// `.rs`, as `("crate", "src/sys")`.
pub const SCOPED_UNSAFE: &[(&str, &str)] = &[("macos_platform", "src/delegate")];

/// The systems a release ships for. Each is built on a host of that system and processor, by a row
/// of the build matrix in `.github/workflows/release.yml`.
pub const RELEASE_TARGETS: &[ReleaseTarget] = &[ReleaseTarget {
    os: "macos",
    arch: "aarch64",
    triple: "aarch64-apple-darwin",
    label: "macos-arm64",
}];

/// The application bundle that a release for macOS holds in place of the bare program, as in
/// docs/architecture/releases.md "App bundle". The identifiers must never change: files would lose
/// the application that opens them.
pub const BUNDLE: Bundle = Bundle {
    name: DISPLAY_NAME,
    identifier: "io.github.cparo.cahun",
    file_types: &[
        FileType::Own {
            name: "Cahun Project",
            identifier: "io.github.cparo.cahun.project",
            extension: "cahun",
        },
        FileType::Offered {
            name: "Camera Raw Image",
            // What macOS counts `.RAF` files among. Naming their own type, com.fuji.raw-image, would
            // make Cahun their default application (ADR-0127).
            identifier: "public.camera-raw-image",
        },
    ],
};

/// Crates whose licence ships no file and needs no text, by name, with the reason. Such a crate
/// gets a header and the reason in the notices, but no text.
pub const NOTICE_OVERRIDES: &[(&str, &str)] = &[(
    "hexf-parse",
    "CC0-1.0, which gives up all rights and asks for no notice.",
)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crates_table_has_no_duplicates() {
        for (i, (name, _)) in CRATES.iter().enumerate() {
            assert!(
                !CRATES[i + 1..].iter().any(|(n, _)| n == name),
                "{name} listed twice"
            );
        }
    }

    #[test]
    fn test_platforms_are_the_platform_crates() {
        let listed: Vec<&str> = CRATES
            .iter()
            .filter(|(_, kind)| *kind == Kind::Platform)
            .map(|(name, _)| *name)
            .collect();
        let described: Vec<&str> = PLATFORMS.iter().map(|p| p.name).collect();
        assert_eq!(listed, described);
    }

    #[test]
    fn test_release_targets_have_distinct_labels() {
        for (i, target) in RELEASE_TARGETS.iter().enumerate() {
            assert!(
                !RELEASE_TARGETS[i + 1..]
                    .iter()
                    .any(|t| t.label == target.label || (t.os, t.arch) == (target.os, target.arch)),
                "{} listed twice",
                target.label
            );
        }
    }
}
