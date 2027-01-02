//! Reading and writing the settings of a compose edit.

use editor_core::EditError;
use editor_core::compose::{
    ChosenRatio, Compose, Direction, Guide, Placed, Quadrant, Ratio, Spiral,
};
use toml::de::DeValue;

use crate::preset::Layout;
use crate::table::{Mistakes, Table, to_number};
use crate::text::{list, long_number, number, string};

/// The settings that belong to one photo, and so are only in a project.
pub const PHOTO_SETTINGS: &[&str] = &["angle", "center", "size"];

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

/// Reads the settings of a compose edit of this version, in this kind of file.
///
/// # Errors
///
/// When there is no such version.
pub fn read_compose(
    table: &mut Table<'_>,
    mistakes: &mut Mistakes,
    version: u32,
    file: Layout,
) -> Result<Compose, EditError> {
    let ratio = read_ratio(table, mistakes);
    let guide = read_guide(table, mistakes);
    let compose = Compose::new(version, ratio, guide)?;
    match file {
        // The table refuses them there, and says why.
        Layout::Preset => Ok(compose),
        Layout::Project => {
            let angle = table.number(mistakes, "angle", &Compose::ANGLE);
            let placed = read_placed(table, mistakes);
            Ok(compose.with_angle(angle)?.with_placed(placed))
        }
    }
}

/// Reads a guide with its spiral, which a compose edit has and the guide last used on a photo.
pub fn read_guide(table: &mut Table<'_>, mistakes: &mut Mistakes) -> Guide {
    let before = mistakes.count();
    let guide = table.choice(mistakes, "guide", GUIDES, Guide::default());
    let is_known = mistakes.count() == before;
    match (guide, read_spiral(table, mistakes)) {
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
    }
}

/// Reads the placed frame. `None` if there is none or it is wrong.
fn read_placed(table: &mut Table<'_>, mistakes: &mut Mistakes) -> Option<Placed> {
    const CENTER: &str = "two numbers such as [3000, 2000]";
    const SIZE: &str = "two numbers above 0 such as [600, 400]";
    let center = read_pair(table, mistakes, "center", CENTER, |_| true);
    let size = read_pair(table, mistakes, "size", SIZE, |number| number > 0.0);
    match (center, size) {
        (Some(_), None) => {
            table.add_missing(mistakes, "size", &format!("{SIZE} beside \"center\""));
        }
        (None, Some(_)) => {
            table.add_missing(mistakes, "center", &format!("{CENTER} beside \"size\""));
        }
        _ => {}
    }
    // Always valid, as every number was just checked.
    Placed::new(center??, size??).ok()
}

/// Reads two finite numbers that `is_allowed` allows. `None` if there are none, and `Some(None)` if they are wrong.
fn read_pair(
    table: &mut Table<'_>,
    mistakes: &mut Mistakes,
    name: &'static str,
    allowed: &str,
    is_allowed: impl Fn(f64) -> bool,
) -> Option<Option<[f64; 2]>> {
    let value = table.get(name)?;
    let number = |value: &DeValue<'_>| {
        to_number(value).filter(|number| number.is_finite() && is_allowed(*number))
    };
    let pair = value.get_ref().as_array().and_then(|list| {
        let [one, other] = [list.first()?, list.get(1)?];
        let pair = [number(one.get_ref())?, number(other.get_ref())?];
        (list.len() == 2).then_some(pair)
    });
    if pair.is_none() {
        table.add_wrong(mistakes, name, value, allowed);
    }
    Some(pair)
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

/// A guide, with its spiral on a second line if there is one.
pub fn write_guide(guide: Guide) -> String {
    let spiral = match guide {
        Guide::GoldenRatio(Some(spiral)) => format!(
            "spiral = {{ quadrant = {}, direction = {}, stretched = {} }}\n",
            string(name(QUADRANTS, spiral.quadrant)),
            string(name(DIRECTIONS, spiral.direction)),
            spiral.stretched
        ),
        _ => String::new(),
    };
    let guide = match guide {
        Guide::GoldenRatio(_) => Guide::GoldenRatio(None),
        other => other,
    };
    format!("guide = {}\n{spiral}", string(name(GUIDES, guide)))
}

/// The settings of a compose edit for this kind of file, each on a line of its own. The center and the size of a frame that is not
/// placed are left out.
pub fn write_compose(compose: &Compose, file: Layout) -> String {
    let placed = match file {
        Layout::Preset => String::new(),
        Layout::Project => {
            let pair = |numbers: [f64; 2]| list(numbers.map(long_number));
            let placed = compose.placed().map(|placed| {
                let (center, size) = (pair(placed.center()), pair(placed.size()));
                format!("center = {center}\nsize = {size}\n")
            });
            let angle = number(compose.angle());
            format!("angle = {angle}\n{}", placed.unwrap_or_default())
        }
    };
    format!(
        "{placed}ratio = {}\n{}",
        string(&compose.ratio().to_string()),
        write_guide(compose.guide())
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

    use editor_core::edit::{Edit, EditChain, EditKind};
    use editor_core::frame::Framing;
    use editor_core::sensor::AspectRatio;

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
                for layout in [Layout::Preset, Layout::Project] {
                    let text = write_compose(&compose, layout);
                    assert_eq!(read(&text, layout)?, compose, "{text}");
                }
                let text = write_compose(&compose, Layout::Project);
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
        let shared = "ratio = \"as shot\"\nguide = \"golden ratio\"\nspiral = { quadrant = \"lower right\", \
             direction = \"clockwise\", stretched = true }\n";
        assert_eq!(write_compose(&compose, Layout::Preset), shared);
        let found = write_compose(&compose, Layout::Project);
        assert_eq!(found, format!("angle = 0.0\n{shared}"));
        let placed = Placed::new([3000.25, 2000.0], [600.0, 400.0])?;
        let compose = compose.with_angle(-2.5)?.with_placed(Some(placed));
        let placed = "angle = -2.5\ncenter = [3000.25, 2000.0]\nsize = [600.0, 400.0]\n";
        let found = write_compose(&compose, Layout::Project);
        assert_eq!(found, format!("{placed}{shared}"));
        // Not even a mistake elsewhere can take them into a preset.
        assert_eq!(write_compose(&compose, Layout::Preset), shared);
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
        }
        Ok(())
    }

    #[test]
    fn test_angle_and_frame_come_back_bit_for_bit() -> Result<(), Box<dyn Error>> {
        let pairs = [
            ([3000.0, 2000.0], [600.0, 400.0]),
            ([-0.1, 1.0 / 3.0], [1e-300, 5e-324]),
            ([-1e300, f64::MAX], [f64::MAX, 2e9]),
        ];
        for angle in [0.0, 0.1, -3.7, 90.0, -180.0, 180.0, 1.0 / 3.0, 1e-30] {
            for (center, size) in pairs {
                let placed = Placed::new(center, size)?;
                let compose = Compose::default().with_angle(angle)?;
                let compose = compose.with_placed(Some(placed));
                let text = write_compose(&compose, Layout::Project);
                assert_eq!(read(&text, Layout::Project)?, compose, "{text}");
            }
        }
        // Whole numbers will do, and nothing has to be given.
        let found = read(
            "angle = 5\ncenter = [30, 2e1]\nsize = [6, 4]",
            Layout::Project,
        )?;
        assert_eq!(found.angle(), 5.0);
        assert_eq!(found.placed(), Some(Placed::new([30.0, 20.0], [6.0, 4.0])?));
        assert_eq!(read("", Layout::Project)?, Compose::default());
        Ok(())
    }

    #[test]
    fn test_turning_back_gives_the_placed_frame_after_saving_too() -> Result<(), Box<dyn Error>> {
        let as_shot = AspectRatio {
            width: 3,
            height: 2,
        };
        let framing = Framing::new((6000, 4000), as_shot);
        let frame = |compose| {
            let edits = vec![Edit::new(EditKind::Compose(compose))];
            EditChain { edits }.frame(&framing)
        };
        for (center, size) in [
            ([3000.0, 2000.0], [5900.0, 3900.0]),
            ([5000.0, 700.0], [1999.0, 1399.0]),
            ([8000.0, -100.0], [9000.0, 10.0]),
        ] {
            let placed = Some(Placed::new(center, size)?);
            let straight = Compose::default().with_placed(placed);
            let mut compose = straight;
            for angle in [3.3, -45.0, 90.0, 180.0, -0.1] {
                compose = compose.with_angle(angle)?;
                assert_ne!(frame(compose), frame(straight));
                // The frame that fits is never stored, so it cannot become the placed one.
                let text = write_compose(&compose, Layout::Project);
                compose = read(&text, Layout::Project)?;
                assert_eq!(compose.placed(), placed);
                assert_eq!(frame(compose.with_angle(0.0)?), frame(straight));
            }
        }
        Ok(())
    }

    #[test]
    fn test_read_compose_rejects_bad_angles_and_frames() -> Result<(), Box<dyn Error>> {
        let huge = format!("size = [1, 0x{}]", "f".repeat(999));
        for (settings, expected) in [
            (
                "angle = 180.1",
                "\"angle\" is 180.1, but must be a number from -180 to 180",
            ),
            ("angle = -1e99", "\"angle\" is"),
            ("angle = nan", "\"angle\" is"),
            ("angle = \"5\"", "\"angle\" is"),
            ("center = [1, 2]", "\"size\" is missing"),
            ("size = [1, 2]", "\"center\" is missing"),
            ("center = [nan, 2]\nsize = [1, 2]", "\"center\" is"),
            ("center = [1, -inf]\nsize = [1, 2]", "\"center\" is"),
            ("center = [1]\nsize = [1, 2]", "\"center\" is"),
            ("center = [1, 2, 3]\nsize = [1, 2]", "\"center\" is"),
            ("center = 1\nsize = [1, 2]", "\"center\" is 1"),
            ("center = [1, \"2\"]\nsize = [1, 2]", "\"center\" is"),
            ("center = [1, 2]\nsize = [0, 2]", "\"size\" is"),
            ("center = [1, 2]\nsize = [1, -2]", "\"size\" is"),
            ("center = [1, 2]\nsize = [1, 1e999]", "\"size\" is"),
            (&format!("center = [1, 2]\n{huge}"), "\"size\" is"),
            ("center = [1, 2]\nsize = []", "\"size\" is"),
            ("center = [1, 2]\nsize = { width = 1 }", "\"size\" is"),
        ] {
            let found = read(settings, Layout::Project);
            let found = found.err().ok_or(settings)?.to_string();
            assert!(found.contains(expected), "{settings}: {found}");
            assert_eq!(found.matches("line ").count(), 1, "{found}");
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
