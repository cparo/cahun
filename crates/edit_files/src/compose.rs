//! Reading and writing the settings of a compose edit.

use editor_core::EditError;
use editor_core::compose::{ChosenRatio, Compose, Direction, Guide, Quadrant, Ratio, Spiral};
use toml::de::DeValue;

use crate::table::{Mistakes, Table};
use crate::text::string;

/// The ratios that have a name.
const RATIOS: [Ratio; 3] = [Ratio::AsShot, Ratio::Free, Ratio::FullImage];

/// Every guide by its name, without a spiral.
const GUIDES: &[(&str, Guide)] = &[
    ("none", Guide::None),
    ("center lines", Guide::CenterLines),
    ("thirds", Guide::Thirds),
    ("golden ratio", Guide::GoldenRatio(None)),
    ("diagonals", Guide::Diagonals),
];

/// Every quadrant that the center of a spiral can lie in.
const QUADRANTS: &[(&str, Quadrant)] = &[
    ("upper left", Quadrant::UpperLeft),
    ("upper right", Quadrant::UpperRight),
    ("lower left", Quadrant::LowerLeft),
    ("lower right", Quadrant::LowerRight),
];

/// Every way that a spiral can wind inward.
const DIRECTIONS: &[(&str, Direction)] = &[
    ("clockwise", Direction::Clockwise),
    ("counterclockwise", Direction::Counterclockwise),
];

/// Reads the settings of a compose edit of this version.
///
/// # Errors
///
/// When there is no such version.
pub fn read_compose(
    table: &mut Table<'_>,
    mistakes: &mut Mistakes,
    version: u32,
) -> Result<Compose, EditError> {
    let ratio = read_ratio(table, mistakes);
    let before = mistakes.count();
    let guide = table.choice(mistakes, "guide", GUIDES, Guide::default());
    let is_known = mistakes.count() == before;
    let guide = match (guide, read_spiral(table, mistakes)) {
        (Guide::GoldenRatio(_), spiral) => Guide::GoldenRatio(spiral),
        (guide, None) => guide,
        (guide, Some(_)) => {
            // With a guide that is wrong, it may well have been the right one.
            if is_known {
                let problem = "\"spiral\" is only for the guide \"golden ratio\"";
                table.add_mistake(mistakes, problem);
            }
            guide
        }
    };
    Compose::new(version, ratio, guide)
}

/// Reads the ratio, or gives the default if there is none or it is wrong.
fn read_ratio(table: &mut Table<'_>, mistakes: &mut Mistakes) -> Ratio {
    const NAME: &str = "ratio";
    let Some(value) = table.get(NAME) else {
        return Ratio::default();
    };
    let allowed = format!(
        "\"as shot\", \"free\", \"full image\" or two whole numbers such as \"16:9\", each from 1 to {} and neither \
         more than {} times the other",
        ChosenRatio::MAX,
        ChosenRatio::MAX_STRETCH
    );
    let Some(text) = value.get_ref().as_str() else {
        table.add_wrong(mistakes, NAME, value, &allowed);
        return Ratio::default();
    };
    let named = RATIOS.iter().find(|ratio| ratio.to_string() == text);
    let found = named.copied();
    found
        .or_else(|| ChosenRatio::parse(text).map(Ratio::Of))
        .unwrap_or_else(|| {
            let has_letters = text.chars().any(char::is_alphabetic);
            if has_letters && !text.contains(':') {
                table.add_unknown(mistakes, NAME, value, &allowed);
            } else {
                table.add_wrong(mistakes, NAME, value, &allowed);
            }
            Ratio::default()
        })
}

/// Reads the spiral. `None` if there is none.
fn read_spiral(table: &mut Table<'_>, mistakes: &mut Mistakes) -> Option<Spiral> {
    const NAME: &str = "spiral";
    let value = table.get(NAME)?;
    let DeValue::Table(entries) = value.get_ref() else {
        let allowed = "a table such as { quadrant = \"lower right\", direction = \"clockwise\", \
                       stretched = true }";
        table.add_wrong(mistakes, NAME, value, allowed);
        return None;
    };
    let mut options = Table::new(entries, value.span(), format!("{}: {NAME}", table.place()));
    let default = Spiral::default();
    let spiral = Spiral {
        quadrant: options.choice(mistakes, "quadrant", QUADRANTS, default.quadrant),
        direction: options.choice(mistakes, "direction", DIRECTIONS, default.direction),
        stretched: options.switch(mistakes, "stretched", default.stretched),
    };
    options.finish(mistakes);
    Some(spiral)
}

/// The settings of a compose edit, each on a line of its own. The spiral is left out if there is none.
pub fn write_compose(compose: &Compose) -> String {
    let spiral = match compose.guide() {
        Guide::GoldenRatio(Some(spiral)) => format!(
            "spiral = {{ quadrant = {}, direction = {}, stretched = {} }}\n",
            string(name(QUADRANTS, spiral.quadrant)),
            string(name(DIRECTIONS, spiral.direction)),
            spiral.stretched
        ),
        _ => String::new(),
    };
    let guide = match compose.guide() {
        Guide::GoldenRatio(_) => Guide::GoldenRatio(None),
        other => other,
    };
    format!(
        "ratio = {}\nguide = {}\n{spiral}",
        string(&compose.ratio().to_string()),
        string(name(GUIDES, guide))
    )
}

/// The name of this value, which is in the list.
fn name<T: PartialEq>(names: &[(&'static str, T)], value: T) -> &'static str {
    let named = names.iter().find(|(_, other)| *other == value);
    named.map_or("", |(name, _)| name)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::edit::EditKind;

    use crate::preset::{Layout, parse_state};
    use crate::state::tests::x_trans;
    use crate::state::write_state;

    use super::*;

    /// Reads a preset or project state with one compose edit that has these settings.
    fn read(settings: &str, layout: Layout) -> Result<Compose, Box<dyn Error>> {
        let start = match layout {
            Layout::Preset => "format_version = 1\n",
            Layout::Project => "",
        };
        let text = format!("{start}[[edit]]\ntype = \"compose\"\nversion = 1\n{settings}\n");
        let state = parse_state(text.as_bytes(), layout)?;
        match state.chain.edits.as_slice() {
            [edit] => match edit.kind {
                EditKind::Compose(compose) => Ok(compose),
                _ => Err("another edit".into()),
            },
            edits => Err(format!("{} edits", edits.len()).into()),
        }
    }

    /// The only mistake in these settings of a compose edit in a preset.
    fn mistake(settings: &str) -> Result<String, Box<dyn Error>> {
        let found = read(settings, Layout::Preset);
        let error = found
            .err()
            .ok_or_else(|| format!("no mistake: {settings}"))?;
        let text = error.to_string();
        assert_eq!(text.matches("line ").count(), 1, "{text}");
        Ok(text)
    }

    #[test]
    fn test_read_compose_has_defaults() -> Result<(), Box<dyn Error>> {
        assert_eq!(read("", Layout::Preset)?, Compose::default());
        let found = read("guide = \"golden ratio\"\nspiral = {}", Layout::Preset)?;
        let guide = Guide::GoldenRatio(Some(Spiral::default()));
        assert_eq!(found.guide(), guide);
        Ok(())
    }

    #[test]
    fn test_every_ratio_and_guide_comes_back_from_a_project() -> Result<(), Box<dyn Error>> {
        let mut guides: Vec<Guide> = GUIDES.iter().map(|(_, guide)| *guide).collect();
        for (_, quadrant) in QUADRANTS {
            for (_, direction) in DIRECTIONS {
                for stretched in [true, false] {
                    guides.push(Guide::GoldenRatio(Some(Spiral {
                        quadrant: *quadrant,
                        direction: *direction,
                        stretched,
                    })));
                }
            }
        }
        let typed = ["1:1", "5:4", "4:3", "3:2", "16:9", "7:5"].map(ChosenRatio::parse);
        let typed = typed.into_iter().flatten().map(Ratio::Of);
        let ratios: Vec<Ratio> = RATIOS.into_iter().chain(typed).collect();
        assert_eq!(ratios.len(), 9);
        for ratio in ratios {
            for guide in &guides {
                let compose = Compose::new(1, ratio, *guide)?;
                let text = write_compose(&compose);
                for layout in [Layout::Preset, Layout::Project] {
                    assert_eq!(read(&text, layout)?, compose, "{text}");
                }
                let has_spiral = matches!(guide, Guide::GoldenRatio(Some(_)));
                assert_eq!(text.contains("spiral"), has_spiral);
            }
        }
        Ok(())
    }

    #[test]
    fn test_write_compose_writes_the_agreed_names() -> Result<(), Box<dyn Error>> {
        let guide = Guide::GoldenRatio(Some(Spiral::default()));
        let compose = Compose::new(1, Ratio::AsShot, guide)?;
        assert_eq!(
            write_compose(&compose),
            "ratio = \"as shot\"\nguide = \"golden ratio\"\nspiral = { quadrant = \"lower right\", \
             direction = \"clockwise\", stretched = true }\n"
        );
        Ok(())
    }

    #[test]
    fn test_read_compose_rejects_bad_ratios() -> Result<(), Box<dyn Error>> {
        for ratio in [
            "\"0:5\"",
            "\"5:0\"",
            "\"-7:5\"",
            "\"101:1\"",
            "\"99999999999999999999:1\"",
            "\"nan:1\"",
            "\"7\"",
            "\"\"",
            "1.5",
            "16",
            "nan",
            "-1",
            "true",
            "[16, 9]",
        ] {
            let found = mistake(&format!("ratio = {ratio}"))?;
            assert!(found.contains("\"ratio\" is"), "{found}");
            assert!(found.contains("such as \"16:9\""), "{found}");
            assert!(!found.contains("newer"), "{found}");
        }
        let found = mistake("ratio = \"cinema\"")?;
        assert!(found.contains("newer Cahun"), "{found}");
        Ok(())
    }

    #[test]
    fn test_an_angle_or_a_frame_is_a_mistake_in_a_preset() -> Result<(), Box<dyn Error>> {
        for setting in ["angle = 0", "center = [3000, 2000]", "size = [600, 400]"] {
            let found = mistake(setting)?;
            let name = setting.split(' ').next().unwrap_or_default();
            assert!(
                found.contains(&format!("{name:?} is not allowed")),
                "{found}"
            );
            assert!(!found.contains("newer"), "{found}");
            // A project can only have one from a newer Cahun.
            let found = read(setting, Layout::Project).err().ok_or("no mistake")?;
            assert!(found.to_string().contains("newer Cahun"), "{found}");
        }
        Ok(())
    }

    #[test]
    fn test_read_compose_rejects_bad_guides() -> Result<(), Box<dyn Error>> {
        for (settings, expected) in [
            ("guide = \"fifths\"", "\"guide\" is"),
            ("guide = 3", "\"guide\" is"),
            ("guide = \"thirds\"\nspiral = {}", "\"spiral\" is only for"),
            ("guide = \"fifths\"\nspiral = {}", "\"guide\" is"),
            ("spiral = true", "\"spiral\" is true"),
            (
                "spiral = { quadrant = \"middle\" }",
                "spiral: \"quadrant\" is",
            ),
            ("spiral = { direction = 1 }", "spiral: \"direction\" is"),
            ("spiral = { stretched = 1 }", "spiral: \"stretched\" is"),
            ("spiral = { size = 1 }", "spiral: \"size\" is unknown"),
            ("crop = 2", "\"crop\" is unknown"),
        ] {
            let found = mistake(settings)?;
            assert!(found.contains(expected), "{found}");
        }
        Ok(())
    }

    #[test]
    fn test_a_saved_state_keeps_a_skipped_compose_edit() -> Result<(), Box<dyn Error>> {
        let text = "[[edit]]\ntype = \"compose\"\nenabled = false\nratio = \"3:2\"\n";
        let state = parse_state(text.as_bytes(), Layout::Project)?;
        let again = parse_state(write_state(&state, &x_trans()?).as_bytes(), Layout::Project)?;
        assert_eq!(again.chain, state.chain);
        assert!(!again.chain.edits[0].enabled);
        Ok(())
    }
}
