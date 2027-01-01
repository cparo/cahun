//! The export settings: the file format to offer first, and each format's own settings.

use crate::setting::WholeNumberSetting;

/// How a photo is exported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExportSettings {
    /// The format to write, or to offer first where the user can choose.
    pub format: ExportFormat,
    /// The settings of JPEG files, kept whatever the format is.
    pub jpeg: JpegSettings,
}

/// A file format that images can be exported in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportFormat {
    /// Small files with 8 bits for each color and some loss of quality.
    #[default]
    Jpeg,
    /// Large files with 16 bits for each color. It has no settings yet.
    Tiff,
}

/// The settings of JPEG files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct JpegSettings {
    /// How closely the file keeps to the image.
    pub quality: JpegQuality,
    /// How much detail the file keeps in colors.
    pub chroma_subsampling: ChromaSubsampling,
}

/// How closely a JPEG file keeps to the image, at the cost of a larger file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpegQuality(u8);

impl JpegQuality {
    /// The values it may have.
    pub const SETTING: WholeNumberSetting = WholeNumberSetting {
        min: 1,
        max: 100,
        default: 95,
    };

    /// This quality. `None` if it is out of range.
    pub fn new(quality: u8) -> Option<Self> {
        Self::SETTING.check(f64::from(quality)).map(Self)
    }

    /// The quality as a number.
    pub fn get(self) -> u8 {
        self.0
    }
}

impl Default for JpegQuality {
    fn default() -> Self {
        Self(Self::SETTING.default)
    }
}

/// How many pixels share one sample of color in a JPEG file, which has their average. Each keeps its own
/// brightness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChromaSubsampling {
    /// Every pixel has its own color.
    #[default]
    Ratio444,
    /// Two pixels side by side share a color.
    Ratio422,
    /// Each square of four pixels shares a color.
    Ratio420,
    /// Four pixels in a row share a color.
    Ratio411,
}

impl ChromaSubsampling {
    /// Every choice, from the most detail in colors to the least.
    pub const ALL: [Self; 4] = [
        Self::Ratio444,
        Self::Ratio422,
        Self::Ratio420,
        Self::Ratio411,
    ];

    /// The ratio it is known by.
    pub fn name(self) -> &'static str {
        match self {
            Self::Ratio444 => "4:4:4",
            Self::Ratio422 => "4:2:2",
            Self::Ratio420 => "4:2:0",
            Self::Ratio411 => "4:1:1",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_is_the_best_color_at_quality_95() {
        let settings = ExportSettings::default();
        assert_eq!(settings.format, ExportFormat::Jpeg);
        assert_eq!(settings.jpeg.quality.get(), 95);
        assert_eq!(settings.jpeg.chroma_subsampling.name(), "4:4:4");
    }

    #[test]
    fn test_new_accepts_only_the_range() {
        for quality in [1, 95, 100] {
            assert_eq!(
                JpegQuality::new(quality).map(JpegQuality::get),
                Some(quality)
            );
        }
        for quality in [0, 101, 255] {
            assert_eq!(JpegQuality::new(quality), None);
        }
    }
}
