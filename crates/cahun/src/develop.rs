//! Turning a raw file or a project into an image file.

use std::fmt;
use std::path::Path;

use anyhow::{Context, Result, bail};
use editor_core::color::{encode_srgb, fit_to_srgb};
use editor_core::develop::Warning;
use editor_core::edit::Need;
use editor_core::frame::Framing;
use editor_core::sensor::SensorValues;
use editor_core::state::State;
use editor_core::workers::Workers;
use image_export::Existing;

use crate::arguments::ExportOptions;

/// Something to tell the user about an image that was created all the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// A setting did not suit the photo.
    Warning(Warning),
    /// The edit with this number in the chain, counted from 1, waits for something that only the user can give.
    Waiting(usize, Need),
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Warning(warning) => warning.fmt(f),
            Self::Waiting(number, Need::Frame(ratio)) => write!(
                f,
                "edit {number} (compose) was skipped, as it needs a frame to be placed for its ratio, {ratio}; the \
                 photo keeps its frame as shot"
            ),
        }
    }
}

/// Whether the file's name is that of a Cahun project.
pub fn is_project(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|extension| extension.eq_ignore_ascii_case("cahun"))
}

/// Develops the photo at `photo` into an image file at `output`, which must not exist yet. Gives what to tell the
/// user, with the image created all the same.
///
/// A project is developed with its own edits and export settings, and takes no preset. A raw file uses the preset
/// in the file at `preset`, or else the starting chain and default export settings. What `options` says goes before
/// either.
pub fn develop(
    photo: &Path,
    preset: Option<&Path>,
    output: &Path,
    options: &ExportOptions,
) -> Result<Vec<Note>> {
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
        Some(preset) => State::from(preset).suited_to(&Framing::of(&sensor)),
        None => State::opening(&sensor),
    };
    create_new(&sensor, state, output, options)
}

/// Creates the image file of a photo in this state, with what the options say first. Never replaces a file.
fn create_new(
    sensor: &SensorValues,
    mut state: State,
    output: &Path,
    options: &ExportOptions,
) -> Result<Vec<Note>> {
    state.export = options.apply_to(state.export);
    let warnings = create(sensor, &state, output, Existing::Keep, &Workers::all())
        .with_context(|| format!("cannot create {}", output.display()))?;
    let waiting = state.chain.waiting();
    let waiting = waiting.map(|(at, need)| Note::Waiting(at + 1, need));
    Ok(warnings
        .into_iter()
        .map(Note::Warning)
        .chain(waiting)
        .collect())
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
    let picture = edited.cut(workers)?;
    let image = encode_srgb(fit_to_srgb(picture, workers)?, workers)?;
    image_export::write_file(output, &image, &state.export, existing, workers)?;
    Ok(developed.warnings)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use edit_files::Project;
    use editor_core::compose::{Compose, Direction, Guide, Placed, Quadrant, Spiral};
    use editor_core::develop::LeftOut;
    use editor_core::edit::{Edit, EditKind};
    use editor_core::export::{ChromaSubsampling, ExportFormat, JpegQuality};
    use editor_core::sharpening::Sharpening;
    use test_files::folder::TemporaryFolder;
    use test_files::project::altered;

    use super::*;

    /// What `develop` gave, and the content of the image if it created one.
    type Outcome = (Result<Vec<Note>>, Option<Vec<u8>>);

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
        let warnings: Vec<String> = result?.iter().map(Note::to_string).collect();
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
            let warnings: Vec<String> = result?.iter().map(Note::to_string).collect();
            let expected = format!("the noise in this photo could not be measured, so {steps}");
            assert_eq!(warnings, [expected]);
            assert!(image.is_some());
            assert!(image == unchanged);
        }
        // The fix is on without a preset too.
        let (result, _) = run(None)?;
        let warning = Warning::UnknownNoise(LeftOut::HotPixelFix);
        assert_eq!(result?, [Note::Warning(warning)]);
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
            Some(preset) => State::from(preset).suited_to(&Framing::of(&sensor)),
            None => State::opening(&sensor),
        };
        project_in(raw, state)
    }

    /// The project of a made-up photo in this state.
    fn project_in(raw: &Path, state: State) -> Result<Vec<u8>, Box<dyn Error>> {
        let project = Project {
            sensor: raw_import::read_sensor_values(raw)?.into(),
            metadata: raw_import::read_metadata(raw)?,
            snapshots: Default::default(),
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

    /// The width and height of a TIFF file, which has one directory with the two in it.
    fn tiff_size(file: &[u8]) -> Result<(u32, u32), Box<dyn Error>> {
        let number = |at: usize, length: usize| -> Result<usize, Box<dyn Error>> {
            let bytes = file.get(at..at + length).ok_or("too short")?;
            Ok(bytes
                .iter()
                .rev()
                .fold(0, |sum, byte| sum << 8 | usize::from(*byte)))
        };
        assert!(file.starts_with(b"II"));
        let directory = number(4, 4)?;
        let entries = (0..number(directory, 2)?).map(|entry| directory + 2 + 12 * entry);
        let (mut width, mut height) = (None, None);
        for entry in entries {
            let length = if number(entry + 2, 2)? == 3 { 2 } else { 4 };
            let value = || number(entry + 8, length).map(|value| value as u32);
            match number(entry, 2)? {
                256 => width = Some(value()?),
                257 => height = Some(value()?),
                _ => {}
            }
        }
        Ok((width.ok_or("no width")?, height.ok_or("no height")?))
    }

    #[test]
    fn test_develop_keeps_the_crop_of_the_camera() -> Result<(), Box<dyn Error>> {
        let size = |preset| -> Result<(u32, u32), Box<dyn Error>> {
            let (result, image) = run(preset)?;
            result?;
            tiff_size(&image.ok_or("no image")?)
        };
        // The made-up photo has 4 x 3 pixels, and was taken at 16:9.
        assert_eq!(size(None)?, (4, 2));
        assert_eq!(size(Some("format_version = 1"))?, (4, 2));
        let sharpened = "format_version = 1\n[[edit]]\ntype = \"compose\"\n\
            [[edit]]\ntype = \"sharpening\"\n";
        assert_eq!(size(Some(sharpened))?, (4, 2));
        // A project without a compose edit shows the full image, as does one where it is skipped.
        let folder = TemporaryFolder::new()?;
        let file = |name: &str| folder.path().join(name);
        let raw = file("a.raf");
        std::fs::write(&raw, test_files::raw::raf())?;
        let sensor = raw_import::read_sensor_values(&raw)?;
        let opening = State::opening(&sensor);
        let mut skipped = opening.clone();
        for edit in &mut skipped.chain.edits {
            edit.enabled = !matches!(edit.kind, EditKind::Compose(_));
        }
        let before = State::starting(sensor.calibration().highlight_room);
        let mut images = Vec::new();
        for (name, state, expected) in [
            ("opening", opening, (4, 2)),
            ("skipped", skipped, (4, 3)),
            ("before", before, (4, 3)),
        ] {
            let project = file(&format!("{name}.cahun"));
            std::fs::write(&project, project_in(&raw, state)?)?;
            let output = file(name);
            assert_eq!(develop(&project, None, &output, &tiff())?.len(), 1);
            let image = std::fs::read(&output)?;
            assert_eq!(tiff_size(&image)?, expected, "{name}");
            images.push(image);
        }
        assert!(images[1] == images[2]);
        Ok(())
    }

    /// A TIFF file of a made-up photo with these compose edits, each as its angle, center and size, before sharpening.
    fn composed(edits: &[(f32, [f64; 2], [f64; 2])]) -> Result<Vec<u8>, Box<dyn Error>> {
        composed_with(edits, Guide::None)
    }

    /// The same with this guide in every edit, which is also the one last used.
    fn composed_with(
        edits: &[(f32, [f64; 2], [f64; 2])],
        guide: Guide,
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let file = |name: &str| folder.path().join(name);
        let (raw, project, output) = (file("a.raf"), file("a.cahun"), file("a"));
        std::fs::write(&raw, test_files::raw::raf())?;
        let mut state = State {
            last_guide: Some(guide),
            ..State::starting(0.72)
        };
        for (angle, center, size) in edits {
            let compose = Compose::default().with_guide(guide).with_angle(*angle)?;
            let compose = compose.with_placed(Some(Placed::new(*center, *size)?));
            let compose = EditKind::Compose(compose);
            state.chain.edits.push(Edit::new(compose));
        }
        let sharpening = EditKind::Sharpening(Sharpening::default());
        state.chain.edits.push(Edit::new(sharpening));
        std::fs::write(&project, project_in(&raw, state)?)?;
        // All that it says is about the noise of so small a photo.
        assert_eq!(develop(&project, None, &output, &tiff())?.len(), 1);
        Ok(std::fs::read(&output)?)
    }

    #[test]
    fn test_develop_turns_and_frames_the_photo_of_a_project() -> Result<(), Box<dyn Error>> {
        // The made-up photo has 4 x 3 pixels.
        let whole = ([2.0, 1.5], [4.0, 3.0]);
        let plain = composed(&[])?;
        assert!(composed(&[(0.0, whole.0, whole.1)])? == plain);
        let quarter = composed(&[(90.0, whole.0, [3.0, 4.0])])?;
        assert_eq!(tiff_size(&quarter)?, (3, 4));
        // Frames are in pixels of the upright photo, whatever it was turned by.
        let quarters: Vec<_> = (0..4)
            .map(|at| (90.0, whole.0, [[3.0, 4.0], [4.0, 3.0]][at % 2]))
            .collect();
        assert!(composed(&quarters)? == plain);
        // Two pixels each way would fit, but not on whole pixels.
        let small = composed(&[(45.0, whole.0, [2.0, 2.0])])?;
        assert_eq!(tiff_size(&small)?, (1, 1));
        let inside = composed(&[(0.0, [1.0, 1.0], [2.0, 2.0]), (0.0, [9.0, 9.0], [1.0, 2.0])])?;
        assert_eq!(tiff_size(&inside)?, (1, 2));
        Ok(())
    }

    #[test]
    fn test_develop_gives_the_same_file_with_every_guide() -> Result<(), Box<dyn Error>> {
        let edits = [(20.0, [2.0, 1.5], [2.0, 1.0])];
        let expected = composed_with(&edits, Guide::None)?;
        let spiral = Spiral {
            quadrant: Quadrant::UpperLeft,
            direction: Direction::Counterclockwise,
            stretched: false,
        };
        for guide in [
            Guide::CenterLines,
            Guide::Thirds,
            Guide::GoldenRatio(None),
            Guide::GoldenRatio(Some(Spiral::default())),
            Guide::GoldenRatio(Some(spiral)),
            Guide::Diagonals,
        ] {
            assert!(composed_with(&edits, guide)? == expected, "{guide:?}");
        }
        Ok(())
    }

    #[test]
    fn test_develop_survives_extreme_angles_and_frames() -> Result<(), Box<dyn Error>> {
        let numbers = [f64::MIN_POSITIVE, 1e-9, 0.49, 1.0, 1e9, f64::MAX];
        for angle in [0.0, f32::MIN_POSITIVE, 1e-6, -44.999_996, 90.000_01, -180.0] {
            for center in [[0.0, 0.0], [-f64::MAX, f64::MAX], [1e-300, 1.5]] {
                for size in numbers.iter().zip(numbers.iter().rev()) {
                    let size = [*size.0, *size.1];
                    let image = composed(&[(angle, center, size), (-angle, center, size)])?;
                    let (width, height) = tiff_size(&image)?;
                    assert!((1..=4).contains(&width) && (1..=4).contains(&height));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn test_develop_says_that_a_compose_edit_waits_and_keeps_the_frame_as_shot()
    -> Result<(), Box<dyn Error>> {
        let settings = "[sensor_stage]\nfix_hot_pixels = { enabled = false }\n";
        let start = format!("format_version = 1\n{settings}");
        let exposure = "[[edit]]\ntype = \"exposure\"\nstops = 1\n";
        let (result, as_shot) = run(Some(&format!("{start}{exposure}")))?;
        assert_eq!(result?, []);
        for ratio in ["3:2", "free", "full image"] {
            let compose = format!("[[edit]]\ntype = \"compose\"\nratio = \"{ratio}\"\n");
            let preset = format!("{start}{exposure}{compose}");
            let expected = format!(
                "edit 2 (compose) was skipped, as it needs a frame to be placed for its ratio, {ratio}; the photo keeps \
                 its frame as shot"
            );
            let (result, image) = run(Some(&preset))?;
            let notes: Vec<String> = result?.iter().map(Note::to_string).collect();
            assert_eq!(notes, [expected.as_str()]);
            assert!(image == as_shot);
            // A project says the same.
            let folder = TemporaryFolder::new()?;
            let file = |name: &str| folder.path().join(name);
            let (raw, look, project) = (file("a.raf"), file("look.toml"), file("a.cahun"));
            std::fs::write(&raw, test_files::raw::raf())?;
            std::fs::write(&look, &preset)?;
            std::fs::write(&project, project_file(&raw, Some(&look))?)?;
            let notes = develop(&project, None, &file("a"), &tiff())?;
            let notes: Vec<String> = notes.iter().map(Note::to_string).collect();
            assert_eq!(notes, [expected]);
            assert!(Some(std::fs::read(file("a"))?) == as_shot);
        }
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
        // An edit that this Cahun does not know. Only the window can go on without it.
        let (known, unknown) = ("\"exposure\"", "\"magical!\"");
        let changed = altered(&whole, "edits.toml", known, unknown).ok_or("no edit")?;
        let message = refusal(&changed, None)?;
        assert!(message.contains("magical!"), "{message}");
        Ok(())
    }

    #[test]
    fn test_develop_does_not_mind_faulty_snapshots() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let file = |name: &str| folder.path().join(name);
        let (raw, path) = (file("a.raf"), file("a.cahun"));
        std::fs::write(&raw, test_files::raw::raf())?;
        std::fs::write(&path, project_file(&raw, None)?)?;
        let mut project = edit_files::read_project(&path)?;
        let state = project.state.clone();
        project.snapshots.add("", Default::default(), state);
        let mut whole = Vec::new();
        edit_files::write_project(&project, &mut whole)?;
        let (known, unknown) = ("\"exposure\"", "\"magical!\"");
        let faulty = altered(&whole, "snapshots/0001.toml", known, unknown).ok_or("no edit")?;
        let options = ExportOptions::default();
        let mut images = Vec::new();
        for (content, name) in [(whole, "whole.jpg"), (faulty, "faulty.jpg")] {
            std::fs::write(&path, &content)?;
            develop(&path, None, &file(name), &options)?;
            assert!(std::fs::read(&path)? == content);
            images.push(std::fs::read(file(name))?);
        }
        assert!(images[0] == images[1]);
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
