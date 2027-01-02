//! The application bundle that a release for macOS holds: a folder with the program and a description of it,
//! `Info.plist`, signed ad hoc. An ad hoc signature names nobody, and needs no certificate. See
//! docs/architecture/releases.md "App bundle".

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

use crate::dist::run;

/// What an application bundle says about itself.
#[derive(Debug, Clone, Copy)]
pub struct Bundle {
    /// The application's name, which the bundle's folder has too.
    pub name: &'static str,
    /// What macOS tells the application from others by.
    pub identifier: &'static str,
    /// The files that it opens.
    pub file_types: &'static [FileType],
}

/// A kind of file that an application opens.
#[derive(Debug, Clone, Copy)]
pub enum FileType {
    /// The application's own. It opens these by default.
    Own {
        /// What the Finder calls it.
        name: &'static str,
        /// What macOS tells the type from others by.
        identifier: &'static str,
        /// How the files' names end, without the dot.
        extension: &'static str,
    },
    /// One that macOS knows already. The application is offered under "Open With", after those that
    /// open it by default.
    Offered {
        /// What the Finder calls it, where macOS has no name for it.
        name: &'static str,
        /// The type's identifier. An application that names a more specific type than the others do
        /// becomes the default for it, so this should be as general as theirs.
        identifier: &'static str,
    },
}

/// Writes `<name>.app` into `folder`, with the program at `program`, and signs it. Returns its path. Needs macOS.
pub fn assemble(bundle: &Bundle, version: &str, program: &Path, folder: &Path) -> Result<PathBuf> {
    let app = folder.join(format!("{}.app", bundle.name));
    let contents = app.join("Contents");
    let programs = contents.join("MacOS");
    fs::create_dir_all(&programs).with_context(|| format!("creating {}", programs.display()))?;
    let name = program.file_name().context("the program has no name")?;
    fs::copy(program, programs.join(name))
        .with_context(|| format!("copying {}", program.display()))?;
    let info = info_plist(bundle, version, &name.to_string_lossy());
    fs::write(contents.join("Info.plist"), info).context("writing Info.plist")?;
    // "-" is the ad hoc identity: no certificate is looked for.
    run(
        Command::new("/usr/bin/codesign")
            .args(["--force", "--sign", "-"])
            .arg(&app),
        "codesign --sign",
    )?;
    run(
        Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict"])
            .arg(&app),
        "codesign --verify",
    )?;
    Ok(app)
}

/// The text of the bundle's `Info.plist`, for the program named `program`.
fn info_plist(bundle: &Bundle, version: &str, program: &str) -> String {
    let documents: String = bundle.file_types.iter().map(document_type).collect();
    let declared: String = bundle.file_types.iter().filter_map(declaration).collect();
    let Bundle {
        name, identifier, ..
    } = bundle;
    format!(
        "\
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">
<plist version=\"1.0\">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleDocumentTypes</key>
    <array>
{documents}    </array>
    <key>CFBundleExecutable</key><string>{program}</string>
    <key>CFBundleIdentifier</key><string>{identifier}</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>{name}</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>{version}</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>UTExportedTypeDeclarations</key>
    <array>
{declared}    </array>
</dict>
</plist>
"
    )
}

/// The entry that says how the application opens files of this type.
fn document_type(file_type: &FileType) -> String {
    let (name, identifier, role, rank) = match file_type {
        FileType::Own {
            name, identifier, ..
        } => (name, identifier, "Editor", "Owner"),
        // It never changes them.
        FileType::Offered { name, identifier } => (name, identifier, "Viewer", "Alternate"),
    };
    format!(
        "        <dict>
            <key>CFBundleTypeName</key><string>{name}</string>
            <key>CFBundleTypeRole</key><string>{role}</string>
            <key>LSHandlerRank</key><string>{rank}</string>
            <key>LSItemContentTypes</key><array><string>{identifier}</string></array>
        </dict>
"
    )
}

/// The entry that tells macOS about a type of the application's own. `None` for one that it knows.
fn declaration(file_type: &FileType) -> Option<String> {
    let FileType::Own {
        name,
        identifier,
        extension,
    } = file_type
    else {
        return None;
    };
    Some(format!(
        "        <dict>
            <key>UTTypeConformsTo</key><array><string>public.data</string></array>
            <key>UTTypeDescription</key><string>{name}</string>
            <key>UTTypeIdentifier</key><string>{identifier}</string>
            <key>UTTypeTagSpecification</key>
            <dict><key>public.filename-extension</key><array><string>{extension}</string></array></dict>
        </dict>
"
    ))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use crate::project::BUNDLE;

    #[test]
    fn test_info_plist_owns_projects_and_only_offers_raw_files() -> Result<(), Box<dyn Error>> {
        let info = info_plist(&BUNDLE, "1.2.3", "cahun");
        for (key, value) in [
            ("CFBundleIdentifier", "io.github.cparo.cahun"),
            ("CFBundleExecutable", "cahun"),
            ("CFBundleShortVersionString", "1.2.3"),
            ("UTTypeIdentifier", "io.github.cparo.cahun.project"),
        ] {
            let line = format!("<key>{key}</key><string>{value}</string>");
            assert!(info.contains(&line), "{line}");
        }
        let (documents, declared) = info
            .split_once("UTExportedTypeDeclarations")
            .ok_or("declares no type")?;
        let entries: Vec<&str> = documents.split("CFBundleTypeName").skip(1).collect();
        let [project, raw] = entries[..] else {
            return Err(format!("{} kinds of file", entries.len()).into());
        };
        assert!(project.contains("io.github.cparo.cahun.project") && project.contains(">Owner<"));
        assert!(
            raw.contains("<string>public.camera-raw-image</string>") && raw.contains(">Alternate<")
        );
        // Only the type of its own is declared.
        assert!(declared.contains("<string>cahun</string>") && !declared.contains("raw-image"));
        // This would take raw files from the application that opens them now.
        assert!(!info.contains("com.fuji.raw-image"));
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn test_assemble_gives_a_signed_bundle_whose_program_runs() -> Result<(), Box<dyn Error>> {
        let tree = crate::repo::testing::TempTree::new()?;
        // This test program stands in for the real one.
        let program = std::env::current_exe()?;
        let app = assemble(&BUNDLE, "1.2.3", &program, tree.path())?;
        assert_eq!(app, tree.path().join("Cahun.app"));
        let succeeds = |command: &mut Command| -> std::io::Result<bool> {
            Ok(command.output()?.status.success())
        };
        let info = app.join("Contents/Info.plist");
        assert!(succeeds(Command::new("plutil").arg("-lint").arg(&info))?);
        let verify = || {
            succeeds(
                Command::new("codesign")
                    .args(["--verify", "--strict"])
                    .arg(&app),
            )
        };
        assert!(verify()?);
        let name = program.file_name().ok_or("no name")?;
        let inside = app.join("Contents/MacOS").join(name);
        assert!(succeeds(Command::new(inside).arg("--list"))?);
        // The signature covers the description too.
        fs::write(info, info_plist(&BUNDLE, "1.2.4", "cahun"))?;
        assert!(!verify()?);
        Ok(())
    }
}
