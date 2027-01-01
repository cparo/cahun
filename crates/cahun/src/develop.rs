//! Turning a raw file into an image file.

use std::path::Path;

use anyhow::{Context, Result};
use editor_core::color::{encode_srgb, fit_to_srgb};
use editor_core::develop::{SensorStage, Warning};
use editor_core::edit::EditChain;
use editor_core::export::ExportSettings;

use crate::arguments::ExportOptions;

/// Develops the raw file at `raw` into an image file at `output`, which must not exist yet. Uses the
/// preset in the file at `preset`, or else the starting chain and default export settings. What `options`
/// says goes before the preset. Gives what to warn the user about, with the image created all the same.
pub fn develop(
    raw: &Path,
    preset: Option<&Path>,
    output: &Path,
    options: &ExportOptions,
) -> Result<Vec<Warning>> {
    // Read first, so that a mistake in it is reported without waiting for the photo.
    let preset = preset
        .map(|path| {
            edit_files::read_preset(path)
                .with_context(|| format!("cannot use the preset {}", path.display()))
        })
        .transpose()?;
    let sensor = raw_import::read_sensor_values(raw)
        .with_context(|| format!("cannot develop {}", raw.display()))?;
    let (sensor_stage, chain, export) = match preset {
        Some(preset) => (preset.sensor_stage, preset.chain, preset.export),
        None => (
            SensorStage::default(),
            EditChain::starting(sensor.calibration().highlight_room),
            ExportSettings::default(),
        ),
    };
    let developed = editor_core::develop::develop(&sensor, &sensor_stage);
    let edited = chain.apply(developed.image);
    let image = encode_srgb(fit_to_srgb(edited));
    image_export::write_new_file(output, &image, &options.apply_to(export))
        .with_context(|| format!("cannot create {}", output.display()))?;
    Ok(developed.warnings)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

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
