//! Writing the settings and edits that a project or a preset keeps, in the tables that both have.

use editor_core::develop::{Demosaicing, SensorStage, WhiteBalanceSetting};
use editor_core::edit::{Edit, EditKind};
use editor_core::export::ExportFormat;
use editor_core::sensor::FilterLayout;
use editor_core::state::State;
use editor_core::tone_curve::{CurvePoint, Position};

use crate::compose::{write_compose, write_guide};
use crate::preset::{FORMAT_VERSION, Layout};
use crate::text::{list, number, string};

/// The state in a project as TOML, with every setting. Where no demosaicing method was chosen, the default for this
/// layout is written, so that the photo looks the same in a later version with another default.
pub fn write_state(state: &State, layout: &FilterLayout) -> String {
    write(state, layout, Layout::Project)
}

/// A preset that gives other photos this state, as TOML like that of [`write_state`]. It has only the edits that
/// [`goes_in_preset`] says.
pub fn write_preset_text(state: &State, layout: &FilterLayout) -> String {
    let tables = write(state, layout, Layout::Preset);
    format!("format_version = {FORMAT_VERSION}\n\n{tables}")
}

/// The tables with the state, for this kind of file. The photo has the filters `layout`.
fn write(state: &State, layout: &FilterLayout, file: Layout) -> String {
    let SensorStage {
        hot_pixel_fix,
        noise_reduction,
        white_balance,
        demosaicing,
    } = &state.sensor_stage;
    let white_balance = match white_balance {
        WhiteBalanceSetting::AsShot => string("as shot"),
        WhiteBalanceSetting::Light(chosen) => {
            let light = chosen.light();
            let (temperature, tint) = (number(light.temperature), number(light.tint));
            format!("{{ temperature = {temperature}, tint = {tint} }}")
        }
    };
    let mut out = format!(
        "[sensor_stage]\n\
         white_balance = {white_balance}\n\
         fix_hot_pixels = {{ version = {}, enabled = {} }}\n\
         noise_reduction = {{ version = {}, amount = {} }}\n",
        hot_pixel_fix.version(),
        hot_pixel_fix.enabled(),
        noise_reduction.version(),
        number(noise_reduction.amount()),
    );
    // The default for other layouts has no name, and is the only method there is for them.
    if let Some(method) = demosaicing.or_else(|| Demosaicing::default_for(layout)) {
        let (method, version) = match method {
            Demosaicing::Markesteijn1 => ("markesteijn", 1),
        };
        out.push_str(&format!(
            "demosaicing = {{ method = {}, version = {version} }}\n",
            string(method)
        ));
    }
    let format = match state.export.format {
        ExportFormat::Jpeg => "jpeg",
        ExportFormat::Tiff => "tiff",
    };
    out.push_str(&format!(
        "\n[export]\nformat = {}\n\n[jpeg_export]\nquality = {}\nchroma_subsampling = {}\n\n\
         [tiff_export]\n",
        string(format),
        state.export.jpeg.quality.get(),
        string(state.export.jpeg.chroma_subsampling.name()),
    ));
    // It belongs to one photo, and so is never in a preset.
    if let (Layout::Project, Some(guide)) = (file, state.last_guide) {
        out.push_str(&format!("\n[last_guide]\n{}", write_guide(guide)));
    }
    let edits = state.chain.edits.iter();
    let edits = edits.filter(|edit| file == Layout::Project || goes_in_preset(edit));
    out.extend(edits.map(|edit| write_edit(edit, file)));
    out
}

/// Whether a saved preset has this edit. Only skipped ones are left out.
pub fn goes_in_preset(edit: &Edit) -> bool {
    edit.enabled
}

/// One edit as an `[[edit]]` block, for this kind of file.
fn write_edit(edit: &Edit, file: Layout) -> String {
    let (name, version, settings) = match &edit.kind {
        EditKind::Exposure(exposure) => {
            let stops = format!("stops = {}\n", number(exposure.stops()));
            ("exposure", exposure.version(), stops)
        }
        EditKind::ToneCurve(curve) => {
            let points: String = curve.points().iter().map(write_point).collect();
            let settings = format!(
                "chroma = {}\nallow_falling = {}\npoints = [\n{points}]\n",
                number(curve.chroma()),
                curve.allow_falling()
            );
            ("tone curve", curve.version(), settings)
        }
        EditKind::Sharpening(sharpening) => {
            let settings = sharpening.settings();
            let settings = format!(
                "amount = {}\ndetail_size = {}\nnoise_threshold = {}\ndetail_limit = {}\n",
                number(settings.amount),
                number(settings.detail_size),
                number(settings.noise_threshold),
                number(settings.detail_limit),
            );
            ("sharpening", sharpening.version(), settings)
        }
        EditKind::Compose(compose) => ("compose", compose.version(), write_compose(compose, file)),
    };
    // A preset has only edits that are enabled, and no such switch.
    let switch = match file {
        Layout::Preset => String::new(),
        Layout::Project => format!("enabled = {}\n", edit.enabled),
    };
    let name = string(name);
    format!("\n[[edit]]\ntype = {name}\nversion = {version}\n{switch}{settings}")
}

/// One point of a tone curve, on a line of its own.
fn write_point(point: &CurvePoint) -> String {
    let position = |at: Position| list([number(at.input), number(at.output)]);
    let mut out = format!("  {{ at = {}", position(point.at));
    for (name, handle) in [("left", point.left), ("right", point.right)] {
        if let Some(handle) = handle {
            out.push_str(&format!(", {name} = {}", position(handle)));
        }
    }
    if point.split {
        out.push_str(", split = true");
    }
    out.push_str(" },\n");
    out
}

#[cfg(test)]
pub mod tests {
    use std::error::Error;

    use editor_core::compose::{
        ChosenRatio, Compose, Direction, Guide, Placed, Quadrant, Ratio, Spiral,
    };
    use editor_core::edit::EditChain;
    use editor_core::export::{ChromaSubsampling, ExportSettings, JpegQuality, JpegSettings};
    use editor_core::exposure::Exposure;
    use editor_core::hot_pixels::HotPixelFix;
    use editor_core::noise_reduction::NoiseReduction;
    use editor_core::sensor::{FilterColor, TILE};
    use editor_core::sharpening::{Sharpening, SharpeningSettings};
    use editor_core::tone_curve::ToneCurve;
    use editor_core::white_balance::ChosenLight;

    use super::*;
    use crate::error::PresetError;
    use crate::preset::{Layout, parse_state};

    /// A state in which nothing has its default.
    pub fn changed() -> Result<State, Box<dyn Error>> {
        let sharpening = SharpeningSettings {
            amount: 1.1,
            detail_size: 1.7,
            noise_threshold: 0.3,
            detail_limit: 12.3,
        };
        let points = vec![
            CurvePoint {
                at: Position::new(-12.0, -11.9),
                left: None,
                right: Some(Position::new(-7.9, -11.0)),
                split: false,
            },
            CurvePoint {
                at: Position::new(0.1, -0.2),
                left: Some(Position::new(-1.3, -0.7)),
                right: Some(Position::new(1.0, 1.0)),
                split: true,
            },
            CurvePoint {
                at: Position::new(4.0, 0.9),
                left: Some(Position::new(3.0, 1.1)),
                right: None,
                split: false,
            },
        ];
        let ratio = Ratio::Of(ChosenRatio::new(7, 5).ok_or("no ratio")?);
        let guide = Guide::GoldenRatio(Some(Spiral {
            quadrant: Quadrant::UpperLeft,
            direction: Direction::Counterclockwise,
            stretched: false,
        }));
        let placed = Placed::new([12.5, -7.25], [0.1, 3000.0])?;
        let compose = Compose::new(1, ratio, guide)?.with_angle(-12.3)?;
        let compose = compose.with_placed(Some(placed));
        let kinds = [
            EditKind::ToneCurve(ToneCurve::new(1, points, true, 0.7)?),
            EditKind::Exposure(Exposure::new(1, -0.1)?),
            EditKind::Sharpening(Sharpening::new(1, sharpening)?),
            EditKind::Exposure(Exposure::new(1, 1.0 / 3.0)?),
            EditKind::Compose(compose),
        ];
        let edits = (0..).zip(kinds).map(|(place, kind)| Edit {
            kind,
            enabled: place % 2 == 0,
        });
        Ok(State {
            sensor_stage: SensorStage {
                hot_pixel_fix: HotPixelFix::new(1, false)?,
                noise_reduction: NoiseReduction::new(1, 0.45)?,
                white_balance: WhiteBalanceSetting::Light(ChosenLight::new(5601.3, -7.7)?),
                demosaicing: Some(Demosaicing::Markesteijn1),
            },
            chain: EditChain {
                edits: edits.collect(),
            },
            export: ExportSettings {
                format: ExportFormat::Tiff,
                jpeg: JpegSettings {
                    quality: JpegQuality::new(81).ok_or("no quality")?,
                    chroma_subsampling: ChromaSubsampling::Ratio422,
                },
            },
            last_guide: Some(Guide::GoldenRatio(Some(Spiral {
                quadrant: Quadrant::LowerLeft,
                direction: Direction::Counterclockwise,
                stretched: true,
            }))),
        })
    }

    /// A layout of this tile.
    fn layout(tile: [&str; TILE]) -> Result<FilterLayout, Box<dyn Error>> {
        let color = |row: usize, column: usize| match tile[row].as_bytes()[column] {
            b'R' => FilterColor::Red,
            b'B' => FilterColor::Blue,
            _ => FilterColor::Green,
        };
        let tile = std::array::from_fn(|row| std::array::from_fn(|column| color(row, column)));
        Ok(FilterLayout::new(tile)?)
    }

    /// The layout of an X-Trans sensor.
    pub fn x_trans() -> Result<FilterLayout, Box<dyn Error>> {
        layout(["RBGBRG", "GGRGGB", "GGBGGR", "BRGRBG", "GGBGGR", "GGRGGB"])
    }

    fn read(text: &str) -> Result<State, PresetError> {
        parse_state(text.as_bytes(), Layout::Project)
    }

    #[test]
    fn test_write_state_reads_back_the_same() -> Result<(), Box<dyn Error>> {
        let changed = changed()?;
        assert_eq!(read(&write_state(&changed, &x_trans()?))?, changed);
        for highlight_room in [0.72, 1.72] {
            let starting = State {
                sensor_stage: SensorStage {
                    demosaicing: Some(Demosaicing::Markesteijn1),
                    ..SensorStage::default()
                },
                chain: EditChain::starting(highlight_room),
                ..State::default()
            };
            assert_eq!(read(&write_state(&starting, &x_trans()?))?, starting);
        }
        Ok(())
    }

    #[test]
    fn test_write_state_names_the_default_demosaicing_method() -> Result<(), Box<dyn Error>> {
        let text = write_state(&State::default(), &x_trans()?);
        let method = read(&text)?.sensor_stage.demosaicing;
        assert_eq!(method, Some(Demosaicing::Markesteijn1));
        let bayer = layout(["RGRGRG", "GBGBGB", "RGRGRG", "GBGBGB", "RGRGRG", "GBGBGB"])?;
        let text = write_state(&State::default(), &bayer);
        assert_eq!(read(&text)?, State::default());
        Ok(())
    }

    #[test]
    fn test_write_state_leaves_out_no_setting() -> Result<(), Box<dyn Error>> {
        let text = write_state(&changed()?, &x_trans()?);
        for (index, line) in text.lines().enumerate() {
            let Some((name, _)) = line.split_once(" = ") else {
                continue;
            };
            // Renaming any setting is a mistake, so each one is a setting that is read.
            let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
            lines[index] = line.replacen(name, "x", 1);
            assert!(read(&lines.join("\n")).is_err(), "{line}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_state_reads_the_last_guide_and_a_preset_refuses_it() -> Result<(), Box<dyn Error>>
    {
        let text =
            "[last_guide]\nguide = \"golden ratio\"\nspiral = { quadrant = \"upper right\" }\n";
        let spiral = Spiral {
            quadrant: Quadrant::UpperRight,
            ..Spiral::default()
        };
        let expected = Some(Guide::GoldenRatio(Some(spiral)));
        assert_eq!(read(text)?.last_guide, expected);
        assert_eq!(read("")?.last_guide, None);
        assert!(!write_state(&State::default(), &x_trans()?).contains("last_guide"));
        for wrong in [
            "[last_guide]\nguide = \"fourths\"\n",
            "[last_guide]\nguide = \"thirds\"\nspiral = {}\n",
            "[last_guide]\nguide = \"thirds\"\nangle = 1\n",
            "last_guide = \"thirds\"\n",
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        let preset = format!("format_version = 1\n{text}");
        let preset = parse_state(preset.as_bytes(), Layout::Preset);
        let Err(PresetError::Mistakes(found)) = preset else {
            return Err(format!("{preset:?}").into());
        };
        let found: Vec<String> = found.iter().map(ToString::to_string).collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("\"last_guide\" is not allowed here, as it belongs to one photo")
        );
        Ok(())
    }

    #[test]
    fn test_parse_state_differs_from_a_preset_in_two_names() -> Result<(), Box<dyn Error>> {
        let edit = "[[edit]]\ntype = \"exposure\"\n";
        assert!(read(edit)?.chain.edits[0].enabled);
        let skipped = format!("{edit}enabled = false\n");
        assert!(!read(&skipped)?.chain.edits[0].enabled);
        let versioned = format!("format_version = 1\n{skipped}");
        assert!(read(&versioned).is_err());
        let preset = parse_state(versioned.as_bytes(), Layout::Preset);
        assert!(matches!(preset, Err(PresetError::Mistakes(found)) if found.len() == 1));
        Ok(())
    }

    #[test]
    fn test_write_preset_text_leaves_out_skipped_edits_and_what_belongs_to_one_photo()
    -> Result<(), Box<dyn Error>> {
        let text = write_preset_text(&changed()?, &x_trans()?);
        let expected = "format_version = 1

[sensor_stage]
white_balance = { temperature = 5601.3, tint = -7.7 }
fix_hot_pixels = { version = 1, enabled = false }
noise_reduction = { version = 1, amount = 0.45 }
demosaicing = { method = \"markesteijn\", version = 1 }

[export]
format = \"tiff\"

[jpeg_export]
quality = 81
chroma_subsampling = \"4:2:2\"

[tiff_export]

[[edit]]
type = \"tone curve\"
version = 1
chroma = 0.7
allow_falling = true
points = [
  { at = [-12.0, -11.9], right = [-7.9, -11.0] },
  { at = [0.1, -0.2], left = [-1.3, -0.7], right = [1.0, 1.0], split = true },
  { at = [4.0, 0.9], left = [3.0, 1.1] },
]

[[edit]]
type = \"sharpening\"
version = 1
amount = 1.1
detail_size = 1.7
noise_threshold = 0.3
detail_limit = 12.3

[[edit]]
type = \"compose\"
version = 1
ratio = \"7:5\"
guide = \"golden ratio\"
spiral = { quadrant = \"upper left\", direction = \"counterclockwise\", stretched = false }
";
        assert_eq!(text, expected);
        // The user's own white balance is the only one that is written as numbers.
        let text = write_preset_text(&State::default(), &x_trans()?);
        assert!(text.contains("\nwhite_balance = \"as shot\"\n"));
        Ok(())
    }
}
