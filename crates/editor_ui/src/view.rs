//! What the window looks like.

use iced::widget::{button, center, column, container, row, sensor, shader, text};
use iced::{Color, Element, Fill, Theme};

use crate::app::Message;
use crate::photo_view::PhotoView;
use crate::state::{Content, Event, State};

/// A neutral gray around the photo, so that it does not change how the photo's colors look.
const SURROUND: Color = Color::from_rgb(0.12, 0.12, 0.12);

/// Everything in the window.
pub fn view(state: &State) -> Element<'_, Message> {
    let photo = sensor(photo_area(state))
        .on_show(|size| Message::State(Event::Room(size.width, size.height)))
        .on_resize(|size| Message::State(Event::Room(size.width, size.height)));
    column![warnings(state), photo].into()
}

/// The bar above the photo, if there is something to warn about.
fn warnings(state: &State) -> Option<Element<'_, Message>> {
    if state.warnings().is_empty() {
        return None;
    }
    let lines = state.warnings().iter().map(|warning| text(warning).into());
    let dismiss = button("Dismiss").on_press(Message::State(Event::WarningsDismissed));
    let bar = row![column(lines).width(Fill), dismiss].spacing(12);
    Some(container(bar).padding(8).width(Fill).into())
}

/// The photo, or what there is to say instead.
fn photo_area(state: &State) -> Element<'_, Message> {
    let content: Element<'_, Message> = if let Some(error) = state.error() {
        let dismiss = button("OK").on_press(Message::State(Event::ErrorDismissed));
        let title = text(format!("{} cannot be opened", error.file)).size(20);
        let lines = column![title, text(&error.problem), dismiss].spacing(12);
        center(lines.align_x(iced::Center)).into()
    } else {
        match state.content() {
            Content::Empty => {
                let open = button("Open…").on_press(Message::Open);
                let hint = text("or drop a raw file or project here");
                center(column![open, hint].spacing(12).align_x(iced::Center)).into()
            }
            Content::Busy(words) => center(text(words)).into(),
            Content::Photo(picture, size) => shader(PhotoView { picture, size })
                .width(Fill)
                .height(Fill)
                .into(),
        }
    };
    container(content)
        .width(Fill)
        .height(Fill)
        .style(|_: &Theme| container::background(SURROUND))
        .into()
}
