//! What the window looks like.

use iced::widget::{
    button, center, column, container, mouse_area, opaque, row, sensor, shader, space, stack, text,
};
use iced::{Center, Color, Element, Fill, Theme};

use crate::app::Message;
use crate::photo_view::PhotoView;
use crate::state::{Content, Error, Event, State};

/// A neutral gray around the photo, so that it does not change how the photo's colors look.
const SURROUND: Color = Color::from_rgb(0.12, 0.12, 0.12);

/// The height of the bar with the menus.
const MENU_BAR_HEIGHT: f32 = 30.0;

/// What a shortcut starts with on this system's keyboards.
const COMMAND: &str = if cfg!(target_os = "macos") {
    "⌘"
} else {
    "Ctrl+"
};

/// Everything in the window.
pub fn view(state: &State) -> Element<'_, Message> {
    let window = column![menu_bar(), warnings(state), photo_area(state)];
    let menu = state.is_menu_open().then(|| file_menu(state));
    stack![window, menu].into()
}

/// The names of the menus.
fn menu_bar() -> Element<'static, Message> {
    let file = button(text("File").size(14))
        .style(button::text)
        .on_press(Message::State(Event::MenuToggled));
    container(file)
        .width(Fill)
        .height(MENU_BAR_HEIGHT)
        .align_y(Center)
        .into()
}

/// The open menu. A press anywhere else only closes it.
fn file_menu(state: &State) -> Element<'_, Message> {
    let close = if state.has_photo() {
        "Close Photo"
    } else {
        "Close Window"
    };
    let commands = column![
        command("Open…", "O", Event::ChooseFile),
        command(close, "W", Event::Close),
    ];
    let menu = container(opaque(commands))
        .width(220)
        .padding(4)
        .style(container::bordered_box);
    let below_its_name = column![space().height(MENU_BAR_HEIGHT), menu];
    let elsewhere = mouse_area(container(below_its_name).width(Fill).height(Fill));
    opaque(elsewhere.on_press(Message::State(Event::MenuToggled)))
}

/// A command in a menu, with its shortcut.
fn command(name: &'static str, key: &str, event: Event) -> Element<'static, Message> {
    let shortcut = text(format!("{COMMAND}{key}")).size(14);
    button(row![text(name).size(14).width(Fill), shortcut])
        .style(button::subtle)
        .width(Fill)
        .on_press(Message::State(event))
        .into()
}

/// The bar above the photo, if there is something to warn about.
fn warnings(state: &State) -> Option<Element<'_, Message>> {
    let warnings = state.warnings();
    if warnings.is_empty() {
        return None;
    }
    let lines = warnings.into_iter().map(|warning| text(warning).into());
    let dismiss = button("Dismiss").on_press(Message::State(Event::WarningsDismissed));
    let bar = row![column(lines).spacing(4).width(Fill), dismiss]
        .spacing(12)
        .align_y(Center);
    let bar = container(bar).padding(8).width(Fill);
    Some(bar.style(container::bordered_box).into())
}

/// The photo, or what there is to say instead, and over it an error if there is one.
fn photo_area(state: &State) -> Element<'_, Message> {
    let content: Element<'_, Message> = match state.content() {
        Content::Empty if state.error().is_some() => space().into(),
        Content::Empty => {
            let open = button("Open…").on_press(Message::State(Event::ChooseFile));
            let hint = text("or drop a raw file or project here");
            center(column![open, hint].spacing(12).align_x(Center)).into()
        }
        Content::Busy(words) => center(text(words)).into(),
        Content::Photo(picture, size) => shader(PhotoView { picture, size })
            .width(Fill)
            .height(Fill)
            .into(),
    };
    let area = container(stack![content, state.error().map(error)])
        .width(Fill)
        .height(Fill)
        .style(|_: &Theme| container::background(SURROUND));
    let has_room = |size: iced::Size| Message::State(Event::Room(size.width, size.height));
    sensor(area).on_show(has_room).on_resize(has_room).into()
}

/// An error in the middle of the window.
fn error(error: &Error) -> Element<'_, Message> {
    let title = text(format!("{} cannot be opened", error.file)).size(18);
    let dismiss = button("OK").on_press(Message::State(Event::ErrorDismissed));
    let lines = column![title, text(&error.problem), dismiss]
        .spacing(12)
        .align_x(Center);
    let panel = container(lines).max_width(520).padding(20);
    center(panel.style(container::bordered_box)).into()
}
