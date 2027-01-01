//! Turning a raw file into an image file.

use std::path::Path;

use anyhow::{Context, Result};
use editor_core::color::{encode_srgb, fit_to_srgb};
use editor_core::develop::{SensorStage, Warning};
use editor_core::edit::EditChain;

/// Develops the raw file at `raw` into a TIFF file at `output`, which must not exist yet. Uses the
/// preset in the file at `preset`, or else the starting chain. Gives what to warn the user about, with the
/// image created all the same.
pub fn develop(raw: &Path, preset: Option<&Path>, output: &Path) -> Result<Vec<Warning>> {
    // Read first, so that a mistake in it is reported without waiting for the photo.
    let preset = preset
        .map(|path| {
            edit_files::read_preset(path)
                .with_context(|| format!("cannot use the preset {}", path.display()))
        })
        .transpose()?;
    let sensor = raw_import::read_sensor_values(raw)
        .with_context(|| format!("cannot develop {}", raw.display()))?;
    let (sensor_stage, chain) = match preset {
        Some(preset) => (preset.sensor_stage, preset.chain),
        None => (
            SensorStage::default(),
            EditChain::starting(sensor.calibration().highlight_room),
        ),
    };
    let developed = editor_core::develop::develop(&sensor, &sensor_stage);
    let edited = chain.apply(developed.image);
    image_export::write_tiff(output, &encode_srgb(fit_to_srgb(edited)))
        .with_context(|| format!("cannot create {}", output.display()))?;
    Ok(developed.warnings)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use test_files::folder::TemporaryFolder;

    use super::*;

    /// What `develop` gave, and the content of the image if it created one.
    type Outcome = (Result<Vec<Warning>>, Option<Vec<u8>>);

    /// Develops a made-up raw file with this preset, and checks that neither file changes.
    fn run(preset: Option<&str>) -> Result<Outcome, Box<dyn Error>> {
        run_on(test_files::raw::raf(), preset)
    }

    /// The same for a raw file with this content.
    fn run_on(original: Vec<u8>, preset: Option<&str>) -> Result<Outcome, Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let file = |name| folder.path().join(name);
        let (raw, output) = (file("photo.raf"), file("photo.tif"));
        std::fs::write(&raw, &original)?;
        let result = match preset {
            Some(contents) => {
                let path = file("look.toml");
                std::fs::write(&path, contents)?;
                let result = develop(&raw, Some(&path), &output);
                assert_eq!(std::fs::read(&path)?, contents.as_bytes());
                result
            }
            None => develop(&raw, None, &output),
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
        let (result, image) = run_on(other, Some(preset))?;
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
