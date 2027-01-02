//! What the window looks like.

use editor_core::exposure::Exposure;
use iced::widget::{
    button, center, column, container, mouse_area, opaque, row, scrollable, sensor, shader, slider,
    space, stack, text, text_input,
};
use iced::{Center, Color, Element, Fill, Theme};

use crate::app::Message;
use crate::editing::{Editing, STEPS_PER_STOP};
use crate::photo_view::PhotoView;
use crate::state::{Content, Error, Event, OpeningPanel, Question, State};

/// A neutral gray around the photo, so that it does not change how the photo's colors look.
const SURROUND: Color = Color::from_rgb(0.12, 0.12, 0.12);

/// The height of the bar with the menus.
const MENU_BAR_HEIGHT: f32 = 30.0;

/// The width of the area beside the photo.
const PANEL_WIDTH: f32 = 260.0;

/// The most height that the lines of a message get before they scroll.
const MESSAGE_HEIGHT: f32 = 320.0;

/// What a shortcut starts with on this system's keyboards.
const COMMAND: &str = if cfg!(target_os = "macos") {
    "⌘"
} else {
    "Ctrl+"
};

/// Everything in the window.
pub fn view(state: &State) -> Element<'_, Message> {
    let beside = state.opening_panel().map(opening_panel);
    let beside = beside.or_else(|| state.editing().map(controls));
    let window = column![
        menu_bar(),
        save_warning(state),
        warnings(state),
        row![photo_area(state), beside],
    ];
    let menu = state.is_menu_open().then(|| file_menu(state));
    stack![window, menu, state.question().map(question)].into()
}

/// A button that sends this.
fn press(words: &str, event: Event) -> button::Button<'_, Message> {
    button(text(words)).on_press(Message::State(event))
}

/// What is beside the photo.
fn panel<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let panel = container(content).padding(16);
    panel.width(PANEL_WIDTH).height(Fill).into()
}

/// What is beside a raw file without a project.
fn opening_panel(panel_state: OpeningPanel) -> Element<'static, Message> {
    let OpeningPanel {
        project,
        is_starting,
        problem,
    } = panel_state;
    let start = button("Start project")
        .on_press_maybe((!is_starting).then_some(Message::State(Event::StartProject)));
    let hint = match &project {
        Some(_) => "To begin afresh, start another. It gets a name of its own beside the raw file.",
        None => "To edit this photo, start a project. It is saved beside the raw file.",
    };
    let carry_on = project.map(|path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let words = text(format!("Carry on with {name}"));
        let carry_on = button(words).on_press(Message::State(Event::Opened(path)));
        column![text("This photo already has a project."), carry_on].spacing(12)
    });
    let problem = problem.map(text);
    panel(column![carry_on, text(hint), start, problem].spacing(12))
}

/// The controls of the open project. An edit that its chain does not have gets none.
fn controls(editing: &Editing) -> Element<'_, Message> {
    let exposure = editing.exposure().map(|stops| {
        let steps = |stops: f32| stops * STEPS_PER_STOP;
        let range = steps(Exposure::STOPS.min)..=steps(Exposure::STOPS.max);
        let slider = slider(range, steps(stops), |steps| {
            Message::State(Event::ExposureMoved(steps))
        });
        let slider = slider.on_release(Message::State(Event::AdjustmentFinished));
        let field = text_input("", &editing.exposure_text())
            .on_input(|text| Message::State(Event::ExposureTyped(text)))
            .on_submit(Message::State(Event::ExposureEntered))
            .width(70);
        let heading = row![text("Exposure").width(Fill), field, text("stops")];
        let problem = editing.exposure_problem().map(text);
        column![heading.spacing(8).align_y(Center), slider, problem].spacing(12)
    });
    panel(column![exposure])
}

/// The bar that says that the project is not saved, or that the photo closes once it is.
fn save_warning(state: &State) -> Option<Element<'_, Message>> {
    if state.is_waiting_for_save() {
        let bar = container(text("Saving the project…")).padding(8);
        return Some(bar.width(Fill).style(container::bordered_box).into());
    }
    let warning = text(state.save_warning()?).width(Fill);
    let elsewhere = press("Save Elsewhere…", Event::SaveElsewhere);
    let bar = row![warning, elsewhere].spacing(12).align_y(Center);
    let bar = container(bar).padding(8).width(Fill);
    Some(bar.style(container::bordered_box).into())
}

/// The question what to do about a project that is not saved. Nothing else can be pressed until it is answered.
fn question(question: Question) -> Element<'static, Message> {
    let anyway = question.save_anyway;
    let anyway = anyway.map(|words| press(words, Event::SaveAnyway));
    let close = (question.is_leaving)
        .then(|| press("Close Without Saving", Event::CloseWithoutSaving).style(button::danger));
    let elsewhere = press("Save Elsewhere…", Event::SaveElsewhere);
    let cancel = press("Cancel", Event::QuestionCancelled).style(button::secondary);
    let lines = column![
        text("Your latest changes are not saved").size(18),
        text(question.problem),
        column![anyway, elsewhere, close, cancel]
            .spacing(8)
            .align_x(Center),
    ];
    let panel = container(lines.spacing(16).align_x(Center));
    let panel = panel.max_width(520).padding(20);
    opaque(center(panel.style(container::bordered_box)))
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
        state.editing().map(|_| command("Save", "S", Event::Save)),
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
    let working = state.is_working().then(working);
    let area = container(stack![content, working, state.error().map(error)])
        .width(Fill)
        .height(Fill)
        .style(|_: &Theme| container::background(SURROUND));
    let has_room = |size: iced::Size| Message::State(Event::Room(size.width, size.height));
    sensor(area).on_show(has_room).on_resize(has_room).into()
}

/// The sign over the photo that it does not show the latest change yet.
fn working() -> Element<'static, Message> {
    let sign = container(text("Updating the photo…")).padding(8);
    let sign = container(sign.style(container::bordered_box)).padding(12);
    sign.width(Fill)
        .height(Fill)
        .align_bottom(Fill)
        .align_x(Center)
        .into()
}

/// An error in the middle of the window.
fn error(error: &Error) -> Element<'_, Message> {
    let title = if error.is_open {
        format!("No project can be started for {}", error.file)
    } else {
        format!("{} cannot be opened", error.file)
    };
    let title = text(title).size(18);
    let problem = container(scrollable(text(&error.problem))).max_height(MESSAGE_HEIGHT);
    let dismiss = button("OK").on_press(Message::State(Event::ErrorDismissed));
    let lines = column![title, problem, dismiss].spacing(12).align_x(Center);
    let panel = container(lines).max_width(520).padding(20);
    center(panel.style(container::bordered_box)).into()
}
