//! The export settings while their panel is shown, and the export that is running. Like `state`, it does nothing itself.

use editor_core::export::{
    ChromaSubsampling, ExportFormat, ExportSettings, JpegQuality, JpegSettings,
};
use editor_core::workers::AbandonSwitch;

use crate::editing::parse_number;
use crate::files::PresetFile;
use crate::numbers::Number;
use crate::state::PhotoId;

/// The export panel, which has one number: [`Number::JpegQuality`].
#[derive(Debug)]
pub struct ExportPanel {
    /// What the controls show, which changes while the slider moves.
    settings: ExportSettings,
    /// What the user has typed for the quality and not entered yet.
    typed: Option<String>,
    /// Whether that was entered and is not allowed.
    is_typed_wrong: bool,
}

impl ExportPanel {
    /// The panel of a photo with these settings.
    pub fn new(settings: ExportSettings) -> Self {
        Self {
            settings,
            typed: None,
            is_typed_wrong: false,
        }
    }

    /// The settings that the controls show.
    pub fn settings(&self) -> &ExportSettings {
        &self.settings
    }

    /// The quality as a number.
    pub fn quality(&self) -> f32 {
        f32::from(self.settings.jpeg.quality.get())
    }

    /// What the field for the quality shows.
    pub fn text(&self) -> String {
        let typed = self.typed.clone();
        typed.unwrap_or_else(|| Number::JpegQuality.text(self.quality()))
    }

    /// What is wrong with what the user entered for the quality, if anything.
    pub fn problem(&self) -> Option<String> {
        self.is_typed_wrong
            .then(|| format!("Enter {}.", JpegQuality::SETTING))
    }

    /// Writes this format. The settings of the others stay as they are.
    pub fn choose_format(&mut self, format: ExportFormat) {
        self.enter_typed();
        self.clear_typed();
        self.settings.format = format;
    }

    /// Writes JPEG files with this chroma subsampling.
    pub fn choose_subsampling(&mut self, chroma_subsampling: ChromaSubsampling) {
        self.settings.jpeg.chroma_subsampling = chroma_subsampling;
    }

    /// The slider for the quality moved to this place.
    pub fn move_quality(&mut self, place: f32) {
        self.clear_typed();
        self.set_quality(Number::JpegQuality.value_at(place));
    }

    /// The field for the quality now holds this.
    pub fn type_quality(&mut self, text: String) {
        self.typed = Some(text);
        self.is_typed_wrong = false;
    }

    /// Takes the quality that was typed, if it is allowed. Gives whether nothing is left that is not.
    pub fn enter_typed(&mut self) -> bool {
        if let Some(text) = self.typed.take()
            && parse_number(&text)
                .and_then(|value| self.set_quality(value))
                .is_none()
        {
            self.is_typed_wrong = true;
            self.typed = Some(text);
        }
        !self.is_typed_wrong
    }

    /// Forgets what was typed and not entered. Gives whether there was anything.
    pub fn clear_typed(&mut self) -> bool {
        self.is_typed_wrong = false;
        self.typed.take().is_some()
    }

    /// `None` if the quality may not be this. Nothing changes then.
    fn set_quality(&mut self, value: f32) -> Option<()> {
        let quality = JpegQuality::SETTING.check(f64::from(value))?;
        self.settings.jpeg = JpegSettings {
            quality: JpegQuality::new(quality)?,
            ..self.settings.jpeg
        };
        Some(())
    }
}

/// An export that is running.
#[derive(Debug)]
pub struct Exporting {
    /// The photo that it was started for, which may have been closed without saving meanwhile.
    pub photo: PhotoId,
    /// The name of the image file.
    pub name: String,
    /// Abandons it.
    pub switch: AbandonSwitch,
    /// What the preset selector showed then, which counts as used once there is an image file. `None` for a project.
    pub preset: Option<Option<PresetFile>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quality(panel: &ExportPanel) -> u8 {
        panel.settings().jpeg.quality.get()
    }

    #[test]
    fn test_enter_typed_takes_only_whole_numbers_in_the_range() {
        let mut panel = ExportPanel::new(ExportSettings::default());
        assert_eq!(panel.text(), "95");
        for (text, expected) in [("1", 1), (" 100 ", 100), ("80,0", 80)] {
            panel.type_quality(text.to_owned());
            assert_eq!(panel.text(), text);
            assert!(panel.enter_typed());
            assert_eq!(quality(&panel), expected);
        }
        for text in ["", "x", "0", "101", "80.5", "NaN"] {
            panel.type_quality(text.to_owned());
            assert!(panel.problem().is_none());
            assert!(!panel.enter_typed(), "{text}");
            let problem = panel.problem();
            assert_eq!(
                problem.as_deref(),
                Some("Enter a whole number from 1 to 100.")
            );
            assert_eq!((quality(&panel), panel.text().as_str()), (80, text));
            // It stays wrong until something else is typed or it is dropped.
            assert!(!panel.enter_typed());
        }
        assert!(panel.clear_typed() && !panel.clear_typed());
        assert!(panel.problem().is_none());
        assert_eq!(panel.text(), "80");
    }

    #[test]
    fn test_move_quality_gives_every_whole_number() {
        let mut panel = ExportPanel::new(ExportSettings::default());
        assert_eq!(Number::JpegQuality.places(), 1.0..=100.0);
        for expected in 1..=100 {
            panel.type_quality("x".to_owned());
            panel.move_quality(f32::from(expected));
            assert_eq!(quality(&panel), expected);
            assert_eq!(panel.text(), expected.to_string());
        }
    }

    #[test]
    fn test_choose_format_keeps_the_settings_of_the_other() {
        let mut panel = ExportPanel::new(ExportSettings::default());
        panel.choose_subsampling(ChromaSubsampling::Ratio420);
        panel.type_quality("70".to_owned());
        panel.choose_format(ExportFormat::Tiff);
        assert_eq!(panel.settings().format, ExportFormat::Tiff);
        // Typed for a format that is not shown any more, and not allowed.
        panel.choose_format(ExportFormat::Jpeg);
        panel.type_quality("700".to_owned());
        panel.choose_format(ExportFormat::Tiff);
        assert!(panel.enter_typed());
        panel.choose_format(ExportFormat::Jpeg);
        assert_eq!(quality(&panel), 70);
        let subsampling = panel.settings().jpeg.chroma_subsampling;
        assert_eq!(subsampling, ChromaSubsampling::Ratio420);
    }
}
