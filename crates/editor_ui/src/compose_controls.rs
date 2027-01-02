//! The controls of a compose edit besides its angle.

use std::fmt;

use editor_core::compose::{ChosenRatio, Ratio};
use editor_core::placing::Placing;
use iced::widget::{button, column, pick_list, row, text, text_input};
use iced::{Center, Element, Fill};

use crate::app::Message;
use crate::controls::note;
use crate::editing::Editing;
use crate::state::Event;

/// What tells the field of the ratio from the others in the window.
pub const RATIO_FIELD: &str = "ratio";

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
    let line = |words, control: Element<'a, Message>| {
        let words = text(words).width(Fill);
        row![words, control].spacing(8).align_y(Center)
    };
    column![
        line("Ratio", menu.width(150).into()),
        line("Another ratio", field.into()),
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
