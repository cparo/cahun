//! The difference between two outputs, and when it is flagged.
//!
//! Patent conditions (ADR-0103): this gives numbers for whole images only. It must not save or show a
//! difference image, highlight or mask regions, or search for the best alignment. Nothing may be flagged by
//! comparing single pixels or small tiles.

use std::fmt;

use crate::error::BaselineError;
use crate::ms_ssim::{Plane, ms_ssim};
use crate::output::Output;

/// How one Oklab channel is compared.
struct Channel {
    /// What is added to its values, so that neutral gray is not near 0.
    offset: f64,
    /// Its dynamic range.
    range: f64,
    /// Its weight in the difference.
    ///
    /// Patent condition (ADR-0103): a fixed number, never learned from people's judgments.
    weight: f64,
}

/// Lightness, a and b.
const CHANNELS: [Channel; 3] = [
    Channel {
        offset: 0.0,
        range: 1.0,
        weight: 4.0,
    },
    Channel {
        offset: 0.5,
        range: 0.5,
        weight: 1.0,
    },
    Channel {
        offset: 0.5,
        range: 0.5,
        weight: 1.0,
    },
];

/// How far apart two outputs are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Difference {
    /// The MS-SSIM of lightness, a and b.
    pub ms_ssim: [f64; 3],
    /// The weighted mean of 1 minus each of them. 0 for identical outputs. Not a number when MS-SSIM is not.
    pub value: f64,
    /// The peak signal-to-noise ratio in decibels, over all three channels with a peak of 1. Infinite for
    /// identical outputs. For information only: it must not decide anything.
    pub psnr: f64,
}

impl Difference {
    /// The difference of `new` from `old`.
    ///
    /// # Errors
    ///
    /// When the two have another size or kind, or are too small.
    pub fn between(old: &Output, new: &Output) -> Result<Self, BaselineError> {
        if !old.same_shape(new) {
            return Err(BaselineError::OtherShape);
        }
        let width = old.width();
        let [old, new] = [old, new].map(Output::oklab);
        let mut ms_ssims = [0.0; 3];
        let (mut sum, mut weights) = (0.0, 0.0);
        for (at, channel) in CHANNELS.iter().enumerate() {
            let [old, new] = [&old, &new].map(|pixels| {
                // No value is limited.
                let values = pixels.iter().map(|pixel| pixel[at] + channel.offset);
                Plane::new(width, values.collect())
            });
            let similarity = ms_ssim(&old, &new, channel.range).ok_or(BaselineError::TooSmall)?;
            ms_ssims[at] = similarity;
            sum += channel.weight * (1.0 - similarity);
            weights += channel.weight;
        }
        Ok(Self {
            ms_ssim: ms_ssims,
            value: sum / weights,
            psnr: psnr(&old, &new),
        })
    }
}

/// The peak signal-to-noise ratio of two images of the same size in Oklab, for a peak of 1.
fn psnr(old: &[[f64; 3]], new: &[[f64; 3]]) -> f64 {
    let pairs = old.iter().flatten().zip(new.iter().flatten());
    let squares: f64 = pairs.map(|(old, new)| (old - new) * (old - new)).sum();
    -10.0 * (squares / (3 * old.len()) as f64).log10()
}

/// What the allowance is where nobody has measured one.
const NOT_MEASURED: f64 = 0.0;

/// The allowance on Linux, on x86-64. Not measured yet.
const LINUX_ALLOWANCE: f64 = NOT_MEASURED;

/// The allowance on Windows, on x86-64. Not measured yet.
const WINDOWS_ALLOWANCE: f64 = NOT_MEASURED;

/// What is added to every difference threshold on this system: nothing on macOS on Apple silicon, and
/// elsewhere the largest difference that unchanged code gave there, rounded up.
pub fn allowance() -> f64 {
    allowance_on(std::env::consts::OS, std::env::consts::ARCH)
}

/// The allowance on this operating system and processor.
fn allowance_on(system: &str, processor: &str) -> f64 {
    match (system, processor) {
        ("linux", "x86_64") => LINUX_ALLOWANCE,
        ("windows", "x86_64") => WINDOWS_ALLOWANCE,
        _ => 0.0,
    }
}

/// Whether this is the system on which unchanged code must give a difference of exactly 0.
pub fn is_reference_system() -> bool {
    (std::env::consts::OS, std::env::consts::ARCH) == ("macos", "aarch64")
}

/// The new output of one case, compared with its baseline.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    /// The name of the baseline.
    pub name: &'static str,
    /// How far apart the two are.
    pub difference: Difference,
    /// The baseline's own difference threshold.
    pub threshold: f64,
    /// What is added to it on this system.
    pub allowance: f64,
}

impl Comparison {
    /// Whether a person must decide on the change. A difference that is not a number always needs one.
    pub fn is_flagged(&self) -> bool {
        // Written so that NaN is flagged.
        let within = self.difference.value <= self.threshold + self.allowance;
        !within
    }
}

impl fmt::Display for Comparison {
    /// One line, with the same parts in the same order for every baseline.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Difference {
            ms_ssim: [lightness, a, b],
            value,
            psnr,
        } = self.difference;
        write!(
            f,
            "{:<32} difference {value:<9.3e} threshold {:.3e} + {:.3e} allowance, \
             MS-SSIM L {lightness:.9} a {a:.9} b {b:.9}, PSNR {psnr:.1} dB, {}",
            self.name,
            self.threshold,
            self.allowance,
            if self.is_flagged() { "FLAGGED" } else { "ok" }
        )?;
        if value.is_nan() {
            f.write_str(
                ": the difference is not a number, since average values have opposite signs or an output \
                 holds values that are not numbers",
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::image::Image;

    use super::*;
    use crate::scenes::random;

    /// An output of 176 x 176 pixels with this color at each row and column.
    fn output(color: impl Fn(usize, usize) -> [f32; 3]) -> Result<Output, Box<dyn Error>> {
        let pixels = (0..176 * 176).map(|at| color(at / 176, at % 176)).collect();
        Ok(Output::from_oklab(
            &Image::new(176, pixels).ok_or("no image")?,
        ))
    }

    /// Lightness with a texture, and no color.
    fn textured(row: usize, column: usize) -> [f32; 3] {
        let texture = random(row / 2, column / 2, 0) - 0.5;
        [0.5 + 0.17 * texture, 0.0, 0.0]
    }

    fn comparison(value: f64, threshold: f64, allowance: f64) -> Comparison {
        Comparison {
            name: "name",
            difference: Difference {
                ms_ssim: [1.0 - value; 3],
                value,
                psnr: 40.0,
            },
            threshold,
            allowance,
        }
    }

    #[test]
    fn test_between_gives_exactly_0_for_identical_outputs() -> Result<(), Box<dyn Error>> {
        // Values far outside normal colors too.
        let wild = output(|r, c| [0, 1, 2].map(|number| 4.0 * random(r, c, number) - 1.0))?;
        for output in [wild, output(textured)?] {
            let difference = Difference::between(&output, &output)?;
            assert_eq!(difference.ms_ssim, [1.0; 3]);
            assert_eq!((difference.value, difference.psnr), (0.0, f64::INFINITY));
        }
        Ok(())
    }

    #[test]
    fn test_between_gives_about_the_differences_of_adr_0103() -> Result<(), Box<dyn Error>> {
        let old = output(textured)?;
        let noisy = output(|r, c| {
            let uniform: f32 = (1..13).map(|number| random(r, c, number)).sum();
            let [lightness, a, b] = textured(r, c);
            [lightness + 0.001 * (uniform - 6.0), a, b]
        })?;
        let noise = Difference::between(&old, &noisy)?.value;
        // The ADR's texture was not kept, and the result depends on how strong it is.
        assert!((noise / 0.000_019 - 1.0).abs() < 0.3, "{noise}");

        // The other two examples, for one channel, are tested with MS-SSIM itself.
        for channel in [1, 2] {
            let tinted = output(|r, c| {
                let mut color = textured(r, c);
                color[channel] += 0.02;
                color
            })?;
            let tint = Difference::between(&old, &tinted)?.value;
            assert!((tint - 0.000_017).abs() < 0.000_000_5, "{tint}");
        }
        Ok(())
    }

    #[test]
    fn test_between_weighs_lightness_four_times() -> Result<(), Box<dyn Error>> {
        let old = output(|_, _| [0.5, 0.0, 0.0])?;
        let changed = output(|r, c| {
            [0, 1, 2].map(|number| if number == 0 { 0.5 } else { 0.0 } + 0.1 * random(r, c, number))
        })?;
        let Difference {
            ms_ssim: [lightness, a, b],
            value,
            ..
        } = Difference::between(&old, &changed)?;
        assert!(lightness < 0.9 && a < lightness && b < lightness);
        let expected = (4.0 * (1.0 - lightness) + (1.0 - a) + (1.0 - b)) / 6.0;
        assert!((value - expected).abs() < 1e-15);
        Ok(())
    }

    #[test]
    fn test_between_rejects_other_shapes() -> Result<(), Box<dyn Error>> {
        let old = output(textured)?;
        let wider = Image::new(352, vec![[0.5; 3]; 176 * 88]).ok_or("no image")?;
        let result = Difference::between(&old, &Output::from_oklab(&wider));
        assert!(matches!(result, Err(BaselineError::OtherShape)));
        let small = Output::from_oklab(&Image::new(8, vec![[0.5; 3]; 64]).ok_or("no image")?);
        let result = Difference::between(&small, &small);
        assert!(matches!(result, Err(BaselineError::TooSmall)));
        Ok(())
    }

    #[test]
    fn test_psnr_of_a_known_error() {
        let psnr = psnr(&[[0.5; 3]; 4], &[[0.51; 3]; 4]);
        assert!((psnr - 40.0).abs() < 1e-9, "{psnr}");
    }

    #[test]
    fn test_is_flagged_only_above_threshold_and_allowance() {
        for (value, threshold, allowance, flagged) in [
            (0.0, 0.0, 0.0, false),
            (1e-16, 0.0, 0.0, true),
            (2e-9, 1e-9, 0.0, true),
            (2e-9, 1e-9, 1e-9, false),
            (1e-9, 1e-9, 0.0, false),
        ] {
            let comparison = comparison(value, threshold, allowance);
            assert_eq!(comparison.is_flagged(), flagged, "{comparison}");
        }
    }

    #[test]
    fn test_a_result_that_is_not_a_number_is_flagged_and_says_why() -> Result<(), Box<dyn Error>> {
        let [bright, negative] = [5.0, -5.0].map(|lightness| output(|_, _| [lightness, 0.0, 0.0]));
        let difference = Difference::between(&bright?, &negative?)?;
        let comparison = Comparison {
            difference,
            ..comparison(0.0, f64::MAX, f64::MAX)
        };
        assert!(comparison.is_flagged());
        assert!(
            comparison
                .to_string()
                .contains("FLAGGED: the difference is not a number")
        );
        Ok(())
    }

    #[test]
    fn test_allowance_on_macos_on_apple_silicon_is_0() {
        assert_eq!(allowance_on("macos", "aarch64"), 0.0);
        assert_eq!(allowance_on("linux", "x86_64"), LINUX_ALLOWANCE);
        assert_eq!(allowance_on("windows", "x86_64"), WINDOWS_ALLOWANCE);
    }
}
