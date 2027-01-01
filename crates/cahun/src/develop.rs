//! Turning a raw file into an image file.

use std::path::Path;

use anyhow::{Context, Result};
use editor_core::color::{encode_srgb, fit_to_srgb};
use editor_core::develop::SensorStage;
use editor_core::edit::EditChain;

/// Develops the raw file at `raw` into a TIFF file at `output`, which must not exist yet. Uses the
/// preset in the file at `preset`, or else the starting chain.
pub fn develop(raw: &Path, preset: Option<&Path>, output: &Path) -> Result<()> {
    let (sensor_stage, chain) = match preset {
        Some(path) => {
            let preset = edit_files::read_preset(path)
                .with_context(|| format!("cannot use the preset {}", path.display()))?;
            (preset.sensor_stage, preset.chain)
        }
        None => (SensorStage::default(), EditChain::starting()),
    };
    let sensor = raw_import::read_sensor_values(raw)
        .with_context(|| format!("cannot develop {}", raw.display()))?;
    let edited = chain.apply(editor_core::develop::develop(&sensor, &sensor_stage));
    image_export::write_tiff(output, &encode_srgb(fit_to_srgb(edited)))
        .with_context(|| format!("cannot create {}", output.display()))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use test_files::folder::TemporaryFolder;

    use super::*;

    /// What `develop` gave, and the content of the image if it created one.
    type Outcome = (Result<()>, Option<Vec<u8>>);

    /// Develops a made-up raw file with this preset, and checks that neither file changes.
    fn run(preset: Option<&str>) -> Result<Outcome, Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let file = |name| folder.path().join(name);
        let (raw, output) = (file("photo.raf"), file("photo.tif"));
        let original = test_files::raw::raf();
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
        let plain = image(None)?;
        assert!(image(Some("format_version = 1"))? == plain);
        assert!(image(Some(&exposure("0")))? == plain);
        let darker = image(Some(&exposure("-1")))?;
        assert!(darker != plain);
        let there_and_back = exposure("-2") + "[[edit]]\ntype = \"exposure\"\nstops = 1\n";
        assert!(image(Some(&there_and_back))? == darker);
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
