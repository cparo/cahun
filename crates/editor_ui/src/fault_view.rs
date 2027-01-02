//! What the questions about presets, projects and snapshots with mistakes look like.

use iced::widget::{button, center, column, container, opaque, row, scrollable, space, text};
use iced::{Center, Element, Fill, Shrink};

use crate::app::Message;
use crate::state::{Event, FaultEvent, FaultQuestion, PresetQuestion, Remedy};

/// The most height of a question. In a lower window, it is as high as that.
const HEIGHT: f32 = 560.0;

/// Up to so many mistakes are shown without scrolling, which even the smallest window has room for.
const FEW: usize = 2;

/// What has edits or settings that this Cahun cannot use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum About {
    /// A project that is being opened.
    Project,
    /// A snapshot that is being restored.
    Snapshot,
}

/// A button that sends this.
fn press(words: &str, event: Event) -> button::Button<'_, Message> {
    button(text(words)).on_press(Message::State(event))
}

/// A question with this title and explanation. It lists the mistakes, with `below` under them where they scroll, and has these
/// buttons. Nothing else can be pressed until it is answered.
fn question<'a>(
    title: String,
    explanation: String,
    mistakes: &'a [String],
    below: Option<Element<'a, Message>>,
    buttons: Element<'a, Message>,
) -> Element<'a, Message> {
    let (height, most) = if mistakes.len() > FEW || below.is_some() {
        (Fill, HEIGHT)
    } else {
        (Shrink, f32::INFINITY)
    };
    let lines = mistakes.iter().map(|mistake| text(mistake).size(14).into());
    let lines = column(lines).spacing(8).width(Fill);
    let lines = container(lines).padding(iced::Padding::default().right(14));
    let content = column![
        text(title).size(18),
        text(explanation),
        scrollable(lines).height(height).width(Fill),
        below,
        row![space().width(Fill), buttons],
    ];
    let panel = container(content.spacing(16)).padding(20).max_width(560);
    let panel = panel.max_height(most).style(container::bordered_box);
    opaque(center(panel).padding(12))
}

/// The question what to do about a preset with mistakes.
pub fn preset(about: PresetQuestion<'_>) -> Element<'_, Message> {
    let PresetQuestion { file, mistakes } = about;
    let skip = press("Skip Faulty Parts", Event::FaultsSkipped(true));
    let not = press("Do Not Use Preset", Event::FaultsSkipped(false)).style(button::secondary);
    let explanation = "You can use the preset without its faulty parts: a faulty edit is left out, and a faulty setting of the \
         sensor stage or for exporting gets its default. The file stays as it is.";
    question(
        format!("{file} has mistakes"),
        explanation.to_owned(),
        mistakes,
        None,
        row![not, skip].spacing(8).into(),
    )
}

/// The question what to do about a project or a snapshot with mistakes. What the user does is sent as `event` says.
pub fn view<'a>(
    about: About,
    asked: FaultQuestion<'a>,
    event: impl Fn(FaultEvent) -> Event + 'a,
) -> Element<'a, Message> {
    let title = match about {
        About::Project => format!("{} has edits or settings that cannot be used", asked.name),
        About::Snapshot => format!("“{}” has edits or settings that cannot be used", asked.name),
    };
    let skipping =
        "If you skip them, a faulty edit is left out, and a faulty setting gets its default.";
    let updating = match (asked.can_update, asked.skips_some) {
        (false, _) => "",
        (true, false) => {
            " You can also use current versions, which can change how the photo looks."
        }
        (true, true) => {
            " You can also use current versions, which can change how the photo looks. Those without one are skipped then too."
        }
    };
    let keeping = match about {
        About::Project => "First, a snapshot keeps all of them as they are now.",
        About::Snapshot => "The snapshot stays as it is.",
    };
    let answer = |words, remedy| press(words, event(FaultEvent::Answered(remedy)));
    let update = (asked.can_update).then(|| answer("Use Current Versions", Some(Remedy::Update)));
    let skip = answer("Skip Faulty Parts", Some(Remedy::Skip));
    let buttons = row![
        answer("Cancel", None).style(button::secondary),
        skip.style(if asked.can_update {
            button::secondary
        } else {
            button::primary
        }),
        update,
    ];
    let pages = (asked.mistakes.len() < asked.count).then(|| {
        let turn = |words, page: Option<usize>| {
            let event = page.map(|page| Message::State(event(FaultEvent::PageTurned(page))));
            button(text(words).size(14))
                .style(button::secondary)
                .on_press_maybe(event)
        };
        let shown = format!(
            "{} to {} of {}",
            asked.shown.start + 1,
            asked.shown.end,
            asked.count
        );
        let next = (asked.shown.end < asked.count).then_some(asked.page + 1);
        let pages = row![
            turn("Previous", asked.page.checked_sub(1)),
            text(shown).size(14),
            turn("Next", next)
        ];
        pages.spacing(12).align_y(Center).into()
    });
    question(
        title,
        format!("{skipping}{updating} {keeping}"),
        asked.mistakes,
        pages,
        buttons.spacing(8).into(),
    )
}
