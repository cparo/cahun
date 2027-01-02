//! The controls of a compose edit besides its angle.

use std::fmt;

use editor_core::compose::{ChosenRatio, Direction, Guide, Quadrant, Ratio, Spiral};
use editor_core::placing::Placing;
use iced::widget::{button, column, pick_list, row, text, text_input, toggler};
use iced::{Center, Element, Fill};

use crate::app::Message;
use crate::controls::note;
use crate::editing::Editing;
use crate::state::Event;

/// What tells the field of the ratio from the others in the window.
pub const RATIO_FIELD: &str = "ratio";

/// The width of a menu.
const MENU_WIDTH: f32 = 170.0;

/// The ratios of two numbers that the menu offers, lying.
const COMMON: [(u32, u32); 5] = [(1, 1), (5, 4), (4, 3), (3, 2), (16, 9)];

/// A ratio as the menu shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Choice(Ratio);

impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Ratio::AsShot => f.write_str("As shot"),
            Ratio::Free => f.write_str("Free"),
            Ratio::FullImage => f.write_str("Full image"),
            ratio @ Ratio::Of(_) => ratio.fmt(f),
        }
    }
}

/// One of several settings, with the words that a menu shows for it.
#[derive(Debug, Clone, Copy)]
struct Named<T> {
    words: &'static str,
    value: T,
}

impl<T: PartialEq> PartialEq for Named<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> fmt::Display for Named<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.words)
    }
}

const fn named<T>(words: &'static str, value: T) -> Named<T> {
    Named { words, value }
}

/// Every guide, without a spiral.
const GUIDES: [Named<Guide>; 5] = [
    named("None", Guide::None),
    named("Center lines", Guide::CenterLines),
    named("Thirds", Guide::Thirds),
    named("Golden ratio", Guide::GoldenRatio(None)),
    named("Diagonals", Guide::Diagonals),
];

/// Where the center of a spiral can lie.
const QUADRANTS: [Named<Quadrant>; 4] = [
    named("Upper left", Quadrant::UpperLeft),
    named("Upper right", Quadrant::UpperRight),
    named("Lower left", Quadrant::LowerLeft),
    named("Lower right", Quadrant::LowerRight),
];

/// How a spiral can wind inward.
const DIRECTIONS: [Named<Direction>; 2] = [
    named("Clockwise", Direction::Clockwise),
    named("Counterclockwise", Direction::Counterclockwise),
];

/// What the menu offers for this edit. The ratios of two numbers stand if its frame does.
fn choices(placing: &Placing) -> Vec<Choice> {
    let (width, height) = placing.frame().size();
    let common = COMMON.into_iter().filter_map(|(wide, high)| {
        let ratio = ChosenRatio::new(wide, high)?;
        Some(Ratio::Of(if width < height {
            ratio.swapped()
        } else {
            ratio
        }))
    });
    let others = [Ratio::AsShot, Ratio::Free, Ratio::FullImage];
    others.into_iter().chain(common).map(Choice).collect()
}

/// A menu with words before it.
fn line<'a>(words: &'a str, control: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let words = text(words).width(Fill);
    row![words, control.into()]
        .spacing(8)
        .align_y(Center)
        .into()
}

/// A menu with these choices, of which `chosen` is the one now. `guide` gives the guide with another one.
fn menu<'a, T: Copy + PartialEq + 'a>(
    words: &'a str,
    choices: &'a [Named<T>],
    chosen: T,
    guide: impl Fn(T) -> Guide + 'a,
) -> Element<'a, Message> {
    let chosen = choices.iter().find(|choice| choice.value == chosen);
    let menu = pick_list(choices, chosen.copied(), move |choice| {
        Message::State(Event::GuideChosen(guide(choice.value)))
    });
    line(words, menu.width(MENU_WIDTH))
}

/// The menu for the guide, and the settings of the spiral if the guide is the one that can have it.
pub fn guide<'a>(chosen: Guide) -> Element<'a, Message> {
    let (without, spiral) = match chosen {
        Guide::GoldenRatio(spiral) => (Guide::GoldenRatio(None), Some(spiral)),
        other => (other, None),
    };
    let of_guide = menu("Guide", &GUIDES, without, move |guide| match guide {
        // Choosing it again does not take the spiral away.
        Guide::GoldenRatio(_) => Guide::GoldenRatio(spiral.flatten()),
        other => other,
    });
    let of_spiral = spiral.map(|spiral| {
        let switch = toggler(spiral.is_some())
            .label("Golden spiral")
            .on_toggle(|is_on| {
                let spiral = is_on.then(Spiral::default);
                Message::State(Event::GuideChosen(Guide::GoldenRatio(spiral)))
            });
        column![switch, spiral.map(spiral_settings)].spacing(8)
    });
    column![of_guide, of_spiral].spacing(8).into()
}

/// The settings of a spiral that is shown.
fn spiral_settings<'a>(spiral: Spiral) -> Element<'a, Message> {
    let with = |spiral| Guide::GoldenRatio(Some(spiral));
    let quadrant = menu("Center", &QUADRANTS, spiral.quadrant, move |quadrant| {
        with(Spiral { quadrant, ..spiral })
    });
    let direction = menu(
        "Winds inward",
        &DIRECTIONS,
        spiral.direction,
        move |direction| {
            with(Spiral {
                direction,
                ..spiral
            })
        },
    );
    let stretched = toggler(spiral.stretched)
        .label("Stretch to fill the frame")
        .on_toggle(move |stretched| {
            Message::State(Event::GuideChosen(with(Spiral {
                stretched,
                ..spiral
            })))
        });
    column![quadrant, direction, stretched].spacing(8).into()
}

fn press(words: &str, event: Event) -> button::Button<'_, Message> {
    button(text(words))
        .style(button::secondary)
        .on_press(Message::State(event))
}

/// The button that places a proposed frame, and what it is about. `None` if the frame is placed.
pub fn proposal<'a>(placing: &Placing) -> Option<Element<'a, Message>> {
    placing.is_proposal().then(|| {
        let place = button("Use This Frame").on_press(Message::State(Event::FrameUsed));
        let words = note(
            "This ratio came without a frame. The dashed frame is only proposed: the photo stays as it is until you use or \
             change it.",
        );
        column![place, words].spacing(8).into()
    })
}

/// The menu and the field for the ratio, and the button that swaps its sides.
pub fn ratio<'a>(editing: &'a Editing, placing: &Placing) -> Element<'a, Message> {
    let chosen = Some(Choice(placing.edit().ratio()));
    let menu = pick_list(choices(placing), chosen, |Choice(ratio)| {
        Message::State(Event::RatioChosen(ratio))
    });
    let field = text_input("7:5", &editing.ratio_text())
        .id(RATIO_FIELD)
        .on_input(|text| Message::State(Event::RatioTyped(text)))
        .on_submit(Message::State(Event::NumberEntered))
        .width(100);
    let can_swap = placing.swapped() != *placing.edit();
    let swap = button("Swap landscape and portrait")
        .style(button::secondary)
        .on_press_maybe(can_swap.then_some(Message::State(Event::RatioSwapped)));
    column![
        line("Ratio", menu.width(MENU_WIDTH)),
        line("Another ratio", field),
        editing.ratio_problem().map(text),
        swap,
    ]
    .spacing(8)
    .into()
}

/// The button that shows the protractor, and what that does while it is there.
pub fn straighten<'a>(editing: &Editing) -> Element<'a, Message> {
    let is_on = editing.is_straightening();
    let is_applied = editing.selected_edit().is_some_and(|edit| edit.enabled);
    let style = if is_on {
        button::primary
    } else {
        button::secondary
    };
    let button = button("Straighten")
        .style(style)
        .on_press_maybe(is_applied.then_some(Message::State(Event::StraighteningToggled)));
    let words = is_on.then(|| {
        note(
            "Drag outside the ring to turn the photo around the cross. Drag inside it to move the cross, for example onto the \
             horizon.",
        )
    });
    column![button, words].spacing(8).into()
}

/// The buttons that turn the photo.
pub fn quarter_turns<'a>() -> Element<'a, Message> {
    row![
        press("90° left", Event::QuarterTurned(false)),
        press("90° right", Event::QuarterTurned(true)),
    ]
    .spacing(8)
    .into()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use editor_core::compose::{Compose, Placed};
    use editor_core::edit::{Edit, EditChain, EditKind};
    use editor_core::frame::Framing;
    use editor_core::sensor::AspectRatio;

    use super::*;

    #[test]
    fn test_choices_stand_if_the_frame_does() -> Result<(), Box<dyn Error>> {
        let ratio = AspectRatio {
            width: 3,
            height: 2,
        };
        let framing = Framing::new((600, 400), ratio);
        for (size, expected) in [
            ([300.0, 200.0], ["1:1", "5:4", "4:3", "3:2", "16:9"]),
            ([200.0, 200.0], ["1:1", "5:4", "4:3", "3:2", "16:9"]),
            ([200.0, 300.0], ["1:1", "4:5", "3:4", "2:3", "9:16"]),
        ] {
            let placed = Placed::new([300.0, 200.0], size)?;
            let edit = Compose::default().with_placed(Some(placed));
            let edits = vec![Edit::new(EditKind::Compose(edit))];
            let placing = Placing::new(&EditChain { edits }, 0, &framing);
            let choices = choices(&placing.ok_or("no compose edit")?);
            let words: Vec<String> = choices.iter().map(ToString::to_string).collect();
            assert_eq!(words[..3], ["As shot", "Free", "Full image"]);
            assert_eq!(words[3..], expected);
        }
        Ok(())
    }
}
