//! Turning a raw file or a project into an image file.

use std::path::Path;

use anyhow::{Context, Result, bail};
use editor_core::color::{encode_srgb, fit_to_srgb};
use editor_core::develop::Warning;
use editor_core::sensor::SensorValues;
use editor_core::state::State;
use editor_core::workers::Workers;
use image_export::Existing;

use crate::arguments::ExportOptions;

/// Whether the file's name is that of a Cahun project.
pub fn is_project(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|extension| extension.eq_ignore_ascii_case("cahun"))
}

/// Develops the photo at `photo` into an image file at `output`, which must not exist yet. Gives what to warn the
/// user about, with the image created all the same.
///
/// A project is developed with its own edits and export settings, and takes no preset. A raw file uses the preset
/// in the file at `preset`, or else the starting chain and default export settings. What `options` says goes before
/// either.
pub fn develop(
    photo: &Path,
    preset: Option<&Path>,
    output: &Path,
    options: &ExportOptions,
) -> Result<Vec<Warning>> {
    let cannot_develop = || format!("cannot develop {}", photo.display());
    if is_project(photo) {
        if preset.is_some() {
            bail!("a preset cannot be applied to a project, which has its own edits");
        }
        let project = edit_files::read_project(photo).with_context(cannot_develop)?;
        let state = project.state.clone();
        return create_new(&project.sensor, state, output, options);
    }
    // Read first, so that a mistake in it is reported without waiting for the photo.
    let preset = preset
        .map(|path| {
            edit_files::read_preset(path)
                .with_context(|| format!("cannot use the preset {}", path.display()))
        })
        .transpose()?;
    let sensor = raw_import::read_sensor_values(photo).with_context(cannot_develop)?;
    let state = match preset {
        Some(preset) => State {
            sensor_stage: preset.sensor_stage,
            chain: preset.chain,
            export: preset.export,
        },
        None => State::starting(sensor.calibration().highlight_room),
    };
    create_new(&sensor, state, output, options)
}

/// Creates the image file of a photo in this state, with what the options say first. Never replaces a file.
fn create_new(
    sensor: &SensorValues,
    mut state: State,
    output: &Path,
    options: &ExportOptions,
) -> Result<Vec<Warning>> {
    state.export = options.apply_to(state.export);
    create(sensor, &state, output, Existing::Keep, &Workers::all())
        .with_context(|| format!("cannot create {}", output.display()))
}

/// Creates the image file of a photo in this state, with the export settings in it. Gives what to warn the user about.
///
/// The window and the command line both create images with this function only, so that they are the same. It starts
/// from the sensor values, and takes no image that was made for a preview.
///
/// # Errors
///
/// When the work was abandoned, or the file cannot be written. What was at `output` is then as it was.
pub fn create(
    sensor: &SensorValues,
    state: &State,
    output: &Path,
    existing: Existing<'_>,
    workers: &Workers,
) -> Result<Vec<Warning>> {
    let developed = editor_core::develop::develop(sensor, &state.sensor_stage, workers)?;
    let edited = state.chain.apply(developed.image, workers)?;
    let image = encode_srgb(fit_to_srgb(edited, workers)?, workers)?;
    image_export::write_file(output, &image, &state.export, existing, workers)?;
    Ok(developed.warnings)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use edit_files::Project;
    use editor_core::develop::LeftOut;
    use editor_core::export::{ChromaSubsampling, ExportFormat, JpegQuality};
    use test_files::folder::TemporaryFolder;

    use super::*;

    /// What `develop` gave, and the content of the image if it created one.
    type Outcome = (Result<Vec<Warning>>, Option<Vec<u8>>);

    /// Develops a made-up raw file into a TIFF file with this preset.
    fn run(preset: Option<&str>) -> Result<Outcome, Box<dyn Error>> {
        run_on(test_files::raw::raf(), preset, &tiff())
    }

    /// Options for a TIFF file.
    fn tiff() -> ExportOptions {
        ExportOptions {
            format: ExportFormat::Tiff,
            ..ExportOptions::default()
        }
    }

    /// Develops a made-up raw file with this preset and these options.
    fn run_with(preset: Option<&str>, options: &ExportOptions) -> Result<Outcome, Box<dyn Error>> {
        run_on(test_files::raw::raf(), preset, options)
    }

    /// Develops a raw file with this content, and checks that neither it nor the preset changes.
    fn run_on(
        original: Vec<u8>,
        preset: Option<&str>,
        options: &ExportOptions,
    ) -> Result<Outcome, Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let file = |name| folder.path().join(name);
        let (raw, output) = (file("photo.raf"), file("photo"));
        std::fs::write(&raw, &original)?;
        let result = match preset {
            Some(contents) => {
                let path = file("look.toml");
                std::fs::write(&path, contents)?;
                let result = develop(&raw, Some(&path), &output, options);
                assert_eq!(std::fs::read(&path)?, contents.as_bytes());
                result
            }
            None => develop(&raw, None, &output, options),
        };
        assert_eq!(std::fs::read(&raw)?, original);
        let image = output.exists().then(|| std::fs::read(&output));
        Ok((result, image.transpose()?))
    }

    #[test]
    fn test_develop_applies_the_preset() -> Result<(), Box<dyn Error>> {
        let image = |preset: Option<&str>| -> Result<Vec<u8>, Box<dyn Error>> {
            let (result, image) = run(preset)?;
            result?;
            Ok(image.ok_or("no image")?)
        };
        let exposure =
            |stops| format!("format_version = 1\n[[edit]]\ntype = \"exposure\"\nstops = {stops}\n");
        let plain = image(Some("format_version = 1"))?;
        assert!(image(Some(&exposure("0")))? == plain);
        let darker = image(Some(&exposure("-1")))?;
        assert!(darker != plain);
        let there_and_back = exposure("-2") + "[[edit]]\ntype = \"exposure\"\nstops = 1\n";
        assert!(image(Some(&there_and_back))? == darker);
        Ok(())
    }

    #[test]
    fn test_develop_without_a_preset_uses_the_starting_curve_for_the_highlight_room()
    -> Result<(), Box<dyn Error>> {
        // The made-up file can record 1.72 stops above white.
        let curve = "format_version = 1\n[[edit]]\ntype = \"tone curve\"\npoints = [\n\
            { at = [-12, -12], right = [-8.20, -12] },\n\
            { at = [-4.45, -5.43], left = [-7.33, -12], right = [-2.55, -1.10] },\n\
            { at = [1.72, 0], left = [-0.28, 0], right = [2.72, 0] },\n\
            { at = [4, 0], left = [3, 0] },\n]\n";
        let image = |preset| -> Result<Vec<u8>, Box<dyn Error>> {
            let (result, image) = run(preset)?;
            result?;
            Ok(image.ok_or("no image")?)
        };
        assert!(image(None)? == image(Some(curve))?);
        assert!(image(None)? != image(Some("format_version = 1"))?);
        Ok(())
    }

    #[test]
    fn test_develop_warns_about_a_method_for_another_sensor_and_goes_on()
    -> Result<(), Box<dyn Error>> {
        let preset = "format_version = 1\n[sensor_stage]\n\
            fix_hot_pixels = { enabled = false }\n\
            demosaicing = { method = \"markesteijn\", version = 1 }\n";
        let (result, image) = run(Some(preset))?;
        assert_eq!(result?, []);
        assert!(image.is_some());

        // The field with the filter layout, filled with red, green and blue in turn along every row.
        let mut other = test_files::raw::raf();
        let field = [0x01, 0x31, 0, 36];
        let at = other.windows(4).position(|bytes| bytes == field);
        let layout = at.ok_or("no layout")? + 4;
        for place in 0..36 {
            other[layout + place] = ((place / 6 + place) % 3) as u8;
        }
        let (result, image) = run_on(other, Some(preset), &tiff())?;
        let warnings: Vec<String> = result?.iter().map(Warning::to_string).collect();
        assert_eq!(
            warnings,
            [
                "the demosaicing method \"markesteijn\" is only for X-Trans sensors, so the default for \
                 this photo's sensor was used"
            ]
        );
        assert!(image.is_some());
        Ok(())
    }

    #[test]
    fn test_develop_warns_when_noise_cannot_be_measured_and_goes_on() -> Result<(), Box<dyn Error>>
    {
        let preset = |enabled, amount| {
            format!(
                "format_version = 1\n[sensor_stage]\nfix_hot_pixels = {{ enabled = {enabled} }}\n\
                 noise_reduction = {{ amount = {amount} }}\n"
            )
        };
        let (result, unchanged) = run(Some(&preset(false, 0.0)))?;
        assert_eq!(result?, []);
        // The made-up file is too small to measure.
        for (enabled, amount, steps) in [
            (true, 0.0, "hot pixels were not fixed"),
            (false, 0.4, "noise reduction was left out"),
            (
                true,
                0.4,
                "hot pixels were not fixed and noise reduction was left out",
            ),
        ] {
            let (result, image) = run(Some(&preset(enabled, amount)))?;
            let warnings: Vec<String> = result?.iter().map(Warning::to_string).collect();
            let expected = format!("the noise in this photo could not be measured, so {steps}");
            assert_eq!(warnings, [expected]);
            assert!(image.is_some());
            assert!(image == unchanged);
        }
        // The fix is on without a preset too.
        let (result, _) = run(None)?;
        assert_eq!(result?, [Warning::UnknownNoise(LeftOut::HotPixelFix)]);
        Ok(())
    }

    #[test]
    fn test_develop_takes_export_settings_from_the_options_then_the_preset()
    -> Result<(), Box<dyn Error>> {
        let image = |preset, options: &ExportOptions| -> Result<Vec<u8>, Box<dyn Error>> {
            let (result, image) = run_with(Some(preset), options)?;
            result?;
            Ok(image.ok_or("no image")?)
        };
        let small = "format_version = 1\n[export]\nformat = \"tiff\"\n\
            [jpeg_export]\nquality = 30\nchroma_subsampling = \"4:1:1\"\n";
        let plain = "format_version = 1";
        let given = |quality, ratio| ExportOptions {
            format: ExportFormat::Jpeg,
            quality: JpegQuality::new(quality),
            chroma_subsampling: Some(ratio),
        };
        let none = ExportOptions::default();
        // The preset's settings, in the format that the file's name asks for.
        let expected = image(plain, &given(30, ChromaSubsampling::Ratio411))?;
        assert!(expected.starts_with(b"\xff\xd8"));
        assert!(image(small, &none)? == expected);
        // One option replaces only its own setting.
        let quality = ExportOptions {
            quality: JpegQuality::new(80),
            ..none
        };
        let expected = image(plain, &given(80, ChromaSubsampling::Ratio411))?;
        assert!(image(small, &quality)? == expected);
        // The defaults.
        let expected = image(plain, &given(95, ChromaSubsampling::Ratio444))?;
        assert!(image(plain, &none)? == expected);
        // A preset's JPEG settings do not matter to a TIFF file.
        let tiff = ExportOptions {
            format: ExportFormat::Tiff,
            ..none
        };
        assert!(image(small, &tiff)? == image(plain, &tiff)?);
        Ok(())
    }

    /// The project of a made-up photo with this preset, as the window will make it.
    fn project_file(raw: &Path, preset: Option<&Path>) -> Result<Vec<u8>, Box<dyn Error>> {
        let sensor = raw_import::read_sensor_values(raw)?;
        let state = match preset.map(edit_files::read_preset).transpose()? {
            Some(preset) => State {
                sensor_stage: preset.sensor_stage,
                chain: preset.chain,
                export: preset.export,
            },
            None => State::starting(sensor.calibration().highlight_room),
        };
        let project = Project {
            sensor: sensor.into(),
            metadata: raw_import::read_metadata(raw)?,
            snapshots: Vec::new(),
            state,
        };
        let mut file = Vec::new();
        edit_files::write_project(&project, &mut file)?;
        Ok(file)
    }

    #[test]
    fn test_develop_gives_the_same_image_for_a_raw_file_and_its_project()
    -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let file = |name: &str| folder.path().join(name);
        let (raw, look) = (file("photo.raf"), file("look.toml"));
        std::fs::write(&raw, test_files::raw::raf())?;
        let preset = "format_version = 1\n[sensor_stage]\n\
            white_balance = { temperature = 4321, tint = 9.1 }\n[jpeg_export]\nquality = 31\n\
            [[edit]]\ntype = \"exposure\"\nstops = -0.37\n\
            [[edit]]\ntype = \"sharpening\"\namount = 2.1\n";
        std::fs::write(&look, preset)?;
        for (number, preset) in (0..).zip([None, Some(look.as_path())]) {
            let project = file(&format!("photo {number}.Cahun"));
            let content = project_file(&raw, preset)?;
            std::fs::write(&project, &content)?;
            for format in [ExportFormat::Tiff, ExportFormat::Jpeg] {
                let options = ExportOptions {
                    format,
                    ..ExportOptions::default()
                };
                let [from_raw, from_project] =
                    ["raw", "project"].map(|source| file(&format!("{number} {format:?} {source}")));
                let warnings = develop(&raw, preset, &from_raw, &options)?;
                assert_eq!(develop(&project, None, &from_project, &options)?, warnings);
                assert!(std::fs::read(&from_raw)? == std::fs::read(&from_project)?);
            }
            assert!(std::fs::read(&project)? == content);
        }
        assert!(std::fs::read(file("0 Tiff raw"))? != std::fs::read(file("1 Tiff raw"))?);
        Ok(())
    }

    #[test]
    fn test_develop_keeps_all_metadata_in_a_project() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let (raw, path) = (folder.path().join("a.raf"), folder.path().join("a.cahun"));
        let mut file = test_files::raw::raf();
        // More than was once kept of bytes that no header accounts for.
        file.extend(vec![7; 100_000]);
        std::fs::write(&raw, file)?;
        std::fs::write(&path, project_file(&raw, None)?)?;
        let metadata = raw_import::read_metadata(&raw)?;
        let found = edit_files::read_project(&path)?.metadata;
        assert_eq!(found, metadata);
        let has = |identifier: &str| found.fields.iter().any(|f| f.identifier == identifier);
        assert!(has("tag 0xc000") && has("GPS tag 0x0002") && has("JPEG segment 0xe2"));
        Ok(())
    }

    #[test]
    fn test_develop_needs_no_preview_picture_in_a_project() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let raw = folder.path().join("a.raf");
        let mut preview = test_files::raw::jpeg(&[], &[]);
        let end = preview.split_off(preview.len() - 2);
        preview.extend([b'P'; 5000]);
        preview.extend(end);
        std::fs::write(&raw, test_files::raw::raf_with_preview(&preview))?;
        // Neither as it is nor in hexadecimal digits.
        let holds = |file: &[u8]| {
            [&b"PPPPPPPP"[..], b"5050505050505050"]
                .iter()
                .any(|picture| file.windows(picture.len()).any(|bytes| bytes == *picture))
        };
        assert!(holds(&std::fs::read(&raw)?));
        assert!(!holds(&project_file(&raw, None)?));
        Ok(())
    }

    #[test]
    fn test_develop_creates_nothing_from_a_project_with_mistakes() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let file = |name: &str| folder.path().join(name);
        let (raw, path, output) = (file("a.raf"), file("a.cahun"), file("a.jpg"));
        std::fs::write(&raw, test_files::raw::raf())?;
        let whole = project_file(&raw, None)?;
        let options = ExportOptions::default();
        let refusal = |content: &[u8], preset| -> Result<String, Box<dyn Error>> {
            std::fs::write(&path, content)?;
            let error = develop(&path, preset, &output, &options).err();
            assert!(std::fs::read(&path)? == content && !output.exists());
            Ok(format!("{:?}", error.ok_or("accepted")?))
        };
        let message = refusal(&whole, Some(Path::new("any.toml")))?;
        assert!(message.contains("a preset cannot be applied"), "{message}");
        let message = refusal(&whole[..whole.len() - 1], None)?;
        assert!(message.contains("not a Cahun project"), "{message}");
        let mut changed = whole.clone();
        let edit = b"stops = 0.0";
        let at = changed.windows(edit.len()).position(|bytes| bytes == edit);
        changed[at.ok_or("no edit")?] = b'x';
        let message = refusal(&changed, None)?;
        assert!(message.contains("\"edits.toml\""), "{message}");
        Ok(())
    }

    #[test]
    fn test_develop_leaves_an_existing_file_alone() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let (raw, output) = (folder.path().join("a.raf"), folder.path().join("a.jpg"));
        std::fs::write(&raw, test_files::raw::raf())?;
        std::fs::write(&output, "mine")?;
        for output in [&output, &raw] {
            let before = std::fs::read(output)?;
            let result = develop(&raw, None, output, &ExportOptions::default());
            let message = format!("{:?}", result.err().ok_or("no error")?);
            assert!(
                message.contains("there is already a file with that name"),
                "{message}"
            );
            assert_eq!(std::fs::read(output)?, before);
        }
        assert_eq!(std::fs::read_dir(folder.path())?.count(), 2);
        Ok(())
    }

    #[test]
    fn test_develop_creates_nothing_when_the_preset_has_mistakes() -> Result<(), Box<dyn Error>> {
        let preset = "format_version = 1\n[[edit]]\ntype = \"exposure\"\nstops = 6\nstop = 1\n";
        let (result, image) = run(Some(preset))?;
        let error = result.err().ok_or("no error")?;
        let message = format!("{error:?}");
        assert!(message.contains("line 4: "), "{message}");
        assert!(message.contains("line 5: "), "{message}");
        assert!(image.is_none());
        Ok(())
    }
}
