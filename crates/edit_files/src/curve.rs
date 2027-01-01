//! Reading the settings of a tone curve.

use editor_core::EditError;
use editor_core::tone_curve::{CurvePoint, Position, ToneCurve};
use toml::Spanned;
use toml::de::DeValue;

use crate::table::{Mistakes, Table, describe, to_setting};

/// Reads the settings of a tone curve of this version.
///
/// # Errors
///
/// When they make no curve. If that is because of its points, every problem was noted as well.
pub fn read_tone_curve(
    table: &mut Table<'_>,
    mistakes: &mut Mistakes,
    version: u32,
) -> Result<ToneCurve, EditError> {
    let default = ToneCurve::default();
    let chroma = table.number(mistakes, "chroma", &ToneCurve::CHROMA);
    let before = mistakes.count();
    let allow_falling = table.switch(mistakes, "allow_falling", default.allow_falling());
    // If that was wrong, whether the curve may fall is not known.
    let may_fall = allow_falling || mistakes.count() > before;
    let Some(value) = table.get("points") else {
        return ToneCurve::new(version, default.points().to_vec(), allow_falling, chroma);
    };
    let DeValue::Array(entries) = value.get_ref() else {
        table.add_wrong(mistakes, "points", value, "a list of points");
        return ToneCurve::new(version, default.points().to_vec(), allow_falling, chroma);
    };
    // Reading the points of a curve with far too many could list as many mistakes.
    let points: Vec<Option<CurvePoint>> = if entries.len() > ToneCurve::MAX_POINTS {
        vec![None; entries.len()]
    } else {
        let numbered = (1..).zip(entries.iter());
        numbered
            .map(|(number, entry)| read_point(table, mistakes, number, entry))
            .collect()
    };
    for problem in ToneCurve::problems(&points, may_fall) {
        let entry = problem.point().and_then(|number| entries.get(number - 1));
        let at = entry.map_or(value.span().start, |entry| entry.span().start);
        table.add_at(mistakes, at, &problem.to_string());
    }
    let points = points.into_iter().flatten().collect();
    ToneCurve::new(version, points, allow_falling, chroma)
}

/// Reads one point of the curve in `curve`, the `number`th. `None` if any of it is wrong by itself.
fn read_point(
    curve: &Table<'_>,
    mistakes: &mut Mistakes,
    number: usize,
    value: &Spanned<DeValue<'_>>,
) -> Option<CurvePoint> {
    let DeValue::Table(entries) = value.get_ref() else {
        let shown = describe(value.get_ref());
        let problem =
            format!("point {number} is {shown}, but must be a table such as {{ at = [0, 0] }}");
        curve.add_at(mistakes, value.span().start, &problem);
        return None;
    };
    let before = mistakes.count();
    let place = format!("{}: point {number}", curve.place());
    let mut table = Table::new(entries, value.span(), place);
    let at = read_position(&mut table, mistakes, "at");
    if !entries.contains_key("at") {
        table.add_missing(mistakes, "at", &position_allowed());
    }
    let left = read_position(&mut table, mistakes, "left");
    let right = read_position(&mut table, mistakes, "right");
    let split = table.switch(mistakes, "split", false);
    table.finish(mistakes);
    // What is missing between the handles is for the curve to say, as it depends on the other points.
    let point = CurvePoint {
        at: at?,
        left,
        right,
        split,
    };
    (mistakes.count() == before).then_some(point)
}

/// Reads a position on the curve's grid. `None` if there is none, or after noting that it is wrong.
fn read_position(
    table: &mut Table<'_>,
    mistakes: &mut Mistakes,
    name: &'static str,
) -> Option<Position> {
    let value = table.get(name)?;
    let DeValue::Array(list) = value.get_ref() else {
        table.add_wrong(mistakes, name, value, &position_allowed());
        return None;
    };
    let wrong = |place: usize, found: String| {
        let allowed = position_allowed();
        (place, format!("{name:?} {found}, but must be {allowed}"))
    };
    let mut numbers = Vec::new();
    let mut problem = (list.len() != 2)
        .then(|| wrong(value.span().start, format!("is a list of {}", list.len())));
    for number in list.iter() {
        match to_setting(number.get_ref(), &ToneCurve::GRID) {
            Some(number) => numbers.push(number),
            None if problem.is_none() => {
                problem = Some(wrong(
                    number.span().start,
                    format!("has {}", describe(number.get_ref())),
                ));
            }
            None => {}
        }
    }
    if let Some((place, problem)) = problem {
        table.add_at(mistakes, place, &problem);
    }
    match numbers[..] {
        [input, output] if list.len() == 2 => Some(Position { input, output }),
        _ => None,
    }
}

/// What a position may be, for messages.
fn position_allowed() -> String {
    format!("[input, output], each {}", ToneCurve::GRID)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use toml::de::DeTable;

    use super::*;

    /// The curve that these settings make, and the problems noted.
    type Outcome = (Result<ToneCurve, EditError>, Vec<String>);

    fn read(contents: &str) -> Result<Outcome, Box<dyn Error>> {
        let entries = DeTable::parse(contents)?;
        let mut mistakes = Mistakes::new(contents.as_bytes());
        let mut table = Table::new(entries.get_ref(), entries.span(), "curve");
        let curve = read_tone_curve(&mut table, &mut mistakes, 1);
        table.finish(&mut mistakes);
        let found = mistakes.into_sorted();
        Ok((curve, found.iter().map(ToString::to_string).collect()))
    }

    /// A curve with these lines between its two ends.
    fn with_middle(settings: &str, middle: &str) -> String {
        format!(
            "{settings}\npoints = [\n{{ at = [-12, -12], right = [-10, -10] }},\n{middle}\n\
             {{ at = [4, 4], left = [3, 3] }},\n]"
        )
    }

    #[test]
    fn test_read_tone_curve_uses_defaults_for_what_is_left_out() -> Result<(), Box<dyn Error>> {
        assert_eq!(read("")?, (Ok(ToneCurve::default()), Vec::new()));
        let (curve, mistakes) = read("chroma = 0.25\nallow_falling = true")?;
        let points = ToneCurve::default().points().to_vec();
        assert_eq!(curve, ToneCurve::new(1, points, true, 0.25));
        assert!(mistakes.is_empty());
        Ok(())
    }

    #[test]
    fn test_read_tone_curve_keeps_points_as_written() -> Result<(), Box<dyn Error>> {
        let middle = "{ at = [-4.50, -5.45], left = [-7.40, -11.68], right = [-2.75, -1.69] },\n\
                      { at = [0, 0], left = [-1, 0], right = [1, 1.0], split = true },";
        let (curve, mistakes) = read(&with_middle("", middle))?;
        assert!(mistakes.is_empty(), "{mistakes:?}");
        let curve = curve?;
        let [_, rounded, split, _] = curve.points() else {
            return Err("not 4 points".into());
        };
        assert_eq!(rounded.at, Position::new(-4.5, -5.45));
        assert_eq!(rounded.left, Some(Position::new(-7.4, -11.68)));
        assert_eq!(rounded.right, Some(Position::new(-2.75, -1.69)));
        assert!(!rounded.split);
        assert_eq!(split.right, Some(Position::new(1.0, 1.0)));
        assert!(split.split);
        Ok(())
    }

    #[test]
    fn test_read_tone_curve_allows_1_degree_out_of_line() -> Result<(), Box<dyn Error>> {
        // 1 stop to each side, where a rise of 0.017 is just under a degree.
        let middle = |rise: &str, split: &str| {
            let point = "at = [-4, -4], left = [-5, -4]";
            with_middle("", &format!("{{ {point}, right = [-3, {rise}]{split} }},"))
        };
        for (contents, count) in [
            (middle("-3.983", ""), 0),
            (middle("-3.982", ""), 1),
            (middle("-3.982", ", split = false"), 1),
            (middle("-3.982", ", split = true"), 0),
        ] {
            let (curve, mistakes) = read(&contents)?;
            assert_eq!(mistakes.len(), count, "{contents}: {mistakes:?}");
            assert_eq!(curve.is_ok(), count == 0);
        }
        Ok(())
    }

    #[test]
    fn test_read_tone_curve_rejects_falling_unless_allowed() -> Result<(), Box<dyn Error>> {
        let middle = "{ at = [-4, 2], left = [-5, 2], right = [-3, 2] },\n\
                      { at = [0, 0], left = [-1, 0], right = [1, 0] },";
        let (curve, mistakes) = read(&with_middle("", middle))?;
        assert!(curve.is_err());
        assert_eq!(
            mistakes,
            [
                "line 4: curve: points 2 and 3: the curve between them falls, but falling curves are \
                 not allowed"
            ]
        );
        let (curve, mistakes) = read(&with_middle("allow_falling = true", middle))?;
        assert!(curve?.allow_falling());
        assert!(mistakes.is_empty());
        // Only the setting is wrong, as far as can be known.
        let (_, mistakes) = read(&with_middle("allow_falling = 1", middle))?;
        assert_eq!(
            mistakes,
            ["line 1: curve: \"allow_falling\" is 1, but must be true or false"]
        );
        Ok(())
    }

    #[test]
    fn test_read_tone_curve_lists_every_problem_with_its_line() -> Result<(), Box<dyn Error>> {
        let (_, mistakes) = read(
            "chroma = 1.5\n\
             points = [\n\
             { at = [-11, -12], right = [-10, -12] },\n\
             { at = [-9, 5], left = [-9.5, -12], right = [-9] },\n\
             { at = [-8, \"x\"], lift = 1 },\n\
             7,\n\
             { left = 3, right = [1, 2] },\n\
             { at = [2, 0], left = [5, 0], right = [3, 0], split = 1 },\n\
             { at = [3, 0], left = [2.5, 0], right = [3.5, 2] },\n\
             { at = [4, 0] },\n\
             ]",
        )?;
        let position = "but must be [input, output], each a number from -12 to 4";
        assert_eq!(
            mistakes,
            [
                "line 1: curve: \"chroma\" is 1.5, but must be a number from 0 to 1".to_owned(),
                "line 3: curve: point 1: the input of the first point must be -12".to_owned(),
                format!("line 4: curve: point 2: \"at\" has 5, {position}"),
                format!("line 4: curve: point 2: \"right\" is a list of 1, {position}"),
                format!("line 5: curve: point 3: \"at\" has \"x\", {position}"),
                "line 5: curve: point 3: \"lift\" is unknown, perhaps from a newer Cahun; the names \
                 allowed here are \"at\", \"left\", \"right\" and \"split\""
                    .to_owned(),
                "line 6: curve: point 4 is 7, but must be a table such as { at = [0, 0] }".to_owned(),
                format!("line 7: curve: point 5: \"at\" is missing, and must be {}", position_allowed()),
                format!("line 7: curve: point 5: \"left\" is 3, {position}"),
                format!("line 8: curve: point 6: \"left\" has 5, {position}"),
                "line 8: curve: point 6: \"split\" is 1, but must be true or false".to_owned(),
                "line 9: curve: point 7: the handles are more than 1 degree out of line, which only \
                 a point with split handles may have"
                    .to_owned(),
                "line 10: curve: point 8: the left handle is missing".to_owned(),
            ]
        );
        Ok(())
    }

    #[test]
    fn test_read_tone_curve_limits_the_number_of_points() -> Result<(), Box<dyn Error>> {
        for (count, shown) in [(0, "0"), (1, "1"), (17, "17"), (100_000, "100000")] {
            let (curve, mistakes) = read(&format!("points = [{}]", "{},".repeat(count)))?;
            assert!(curve.is_err());
            let expected = format!("the number of points is {shown}, but must be from 2 to 16");
            assert!(mistakes.iter().any(|m| m.ends_with(&expected)), "{shown}");
            assert!(mistakes.len() <= 2);
        }
        let (_, mistakes) = read("points = 3")?;
        assert_eq!(
            mistakes,
            ["line 1: curve: \"points\" is 3, but must be a list of points"]
        );
        Ok(())
    }
}
