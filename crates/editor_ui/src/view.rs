//! What the window looks like.

use iced::widget::{
    button, center, column, container, mouse_area, opaque, pick_list, pin, row, scrollable, sensor,
    shader, space, stack, text,
};
use iced::{Center, Color, Element, Fill, Right, Shrink, Theme};

use crate::app::Message;
use crate::controls::{controls, export_panel, panel};
use crate::editing::Editing;
use crate::photo_view::PhotoView;
use crate::snapshot_view;
use crate::state::{
    CommentsQuestion, Content, Error, Event, Failure, Menu, OpeningPanel, PresetQuestion, Question,
    SnapshotEvent, State,
};
use crate::strip_view;
use crate::typing::ShortcutFilter;
use crate::wipe::{LABEL, LABELS};
use crate::zoom::Level;

/// A neutral gray around the photo, so that it does not change how the photo's colors look.
pub const SURROUND: Color = Color::from_rgb(0.12, 0.12, 0.12);

/// The height of the bar with the menus.
const MENU_BAR_HEIGHT: f32 = 30.0;

/// The width of a menu's name.
const MENU_NAME_WIDTH: f32 = 50.0;

/// The most height of an error with many lines, which scroll then.
const MESSAGE_HEIGHT: f32 = 420.0;

/// Up to so many lines of an error are shown without scrolling.
const FEW_LINES: usize = 3;

/// The most height of the question about a preset with mistakes. In a lower window, it is as high as that.
const PRESET_QUESTION_HEIGHT: f32 = 560.0;

/// Up to so many mistakes are shown without scrolling, which even the smallest window has room for.
const FEW_MISTAKES: usize = 2;

/// What a shortcut starts with on this system's keyboards.
const COMMAND: &str = if cfg!(target_os = "macos") {
    "⌘"
} else {
    "Ctrl+"
};

/// The Shift key in a shortcut.
const SHIFT: &str = if cfg!(target_os = "macos") {
    "⇧"
} else {
    "Shift+"
};

/// The Delete key in a shortcut.
const DELETE: &str = if cfg!(target_os = "macos") {
    "⌫"
} else {
    "Delete"
};

/// Everything in the window.
pub fn view(state: &State) -> Element<'_, Message> {
    let beside = state.opening_panel().map(opening_panel);
    let controls = |editing| controls(editing, state.noise_note(), state.histogram());
    let beside = beside.or_else(|| state.editing().map(controls));
    let window = column![
        menu_bar(state),
        save_warning(state),
        warnings(state),
        row![photo_area(state), beside],
        state.strip().map(strip_view::view),
    ];
    let menu = state.menu().map(|menu| open_menu(state, menu));
    let export = state.export_panel().map(export_panel);
    let preset = state.preset_question().map(preset_question);
    let comments = state.comments_question().map(comments_question);
    let snapshots = state.snapshot_dialog().map(snapshot_view::view);
    let question = state.question().map(question);
    // The topmost gets the keys first. iced leaves out what has no size at all.
    let filter = shader(ShortcutFilter).width(1).height(1);
    stack![
        window, menu, export, preset, comments, snapshots, question, filter
    ]
    .into()
}

/// A button that sends this.
fn press(words: &str, event: Event) -> button::Button<'_, Message> {
    button(text(words)).on_press(Message::State(event))
}

/// What is beside a raw file without a project.
fn opening_panel(panel_state: OpeningPanel<'_>) -> Element<'_, Message> {
    let OpeningPanel {
        presets,
        preset,
        presets_note,
        can_start,
        project,
        problem,
    } = panel_state;
    let selector = pick_list(presets, Some(preset), |item| {
        Message::State(Event::PresetPicked(item))
    });
    let selector = selector
        .on_open(Message::State(Event::PresetsOpened))
        .width(Fill);
    let show = press("Show Presets Folder", Event::PresetsFolderAsked).style(button::secondary);
    let preset = column![text("Preset"), selector, presets_note.map(text), show].spacing(8);
    let start = button("Start project")
        .on_press_maybe(can_start.then_some(Message::State(Event::StartProject)));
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
    let project = column![carry_on, text(hint), start, problem].spacing(12);
    panel(column![preset, project].spacing(28))
}

/// The question what to do about a preset with mistakes. Nothing else can be pressed until it is answered.
fn preset_question(question: PresetQuestion<'_>) -> Element<'_, Message> {
    let PresetQuestion { file, mistakes } = question;
    let skip = press("Skip Faulty Parts", Event::FaultsSkipped(true));
    let not = press("Do Not Use Preset", Event::FaultsSkipped(false)).style(button::secondary);
    let (height, most) = if mistakes.len() > FEW_MISTAKES {
        (Fill, PRESET_QUESTION_HEIGHT)
    } else {
        (Shrink, f32::INFINITY)
    };
    let lines = mistakes.iter().map(|mistake| text(mistake).size(14).into());
    let lines = column(lines).spacing(8).width(Fill);
    let lines = container(lines).padding(iced::Padding::default().right(14));
    let content = column![
        text(format!("{file} has mistakes")).size(18),
        text(
            "You can use the preset without its faulty parts: a faulty edit is left out, and a faulty setting of the \
             sensor stage or for exporting gets its default. The file stays as it is."
        ),
        scrollable(lines).height(height).width(Fill),
        row![space().width(Fill), not, skip].spacing(8),
    ];
    let panel = container(content.spacing(16)).padding(20).max_width(560);
    let panel = panel.max_height(most).style(container::bordered_box);
    opaque(center(panel).padding(12))
}

/// The question whether to replace a preset and lose its comments. Nothing else can be pressed until it is answered.
fn comments_question(question: CommentsQuestion) -> Element<'static, Message> {
    let CommentsQuestion { file, is_certain } = question;
    let (title, problem) = if is_certain {
        let problem = "If you replace the file, they will be lost.";
        (format!("{file} has comments"), problem)
    } else {
        let problem = "Cahun cannot read this file as a preset. If you replace it, any notes in it will be lost.";
        (format!("{file} may have comments"), problem)
    };
    let replace = press("Replace Preset", Event::CommentsAnswered(true)).style(button::danger);
    let cancel = press("Cancel", Event::CommentsAnswered(false)).style(button::secondary);
    let content = column![
        text(title).size(18),
        text(problem),
        row![space().width(Fill), cancel, replace].spacing(8),
    ];
    let panel = container(content.spacing(16)).padding(20).max_width(520);
    opaque(center(panel.style(container::bordered_box)).padding(12))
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

/// The names of the menus. That for zooming says how large the photo is shown.
fn menu_bar(state: &State) -> Element<'static, Message> {
    let menu = |name: String, menu| {
        button(text(name).size(14))
            .style(button::text)
            .on_press(Message::State(Event::MenuToggled(menu)))
    };
    let named = |name: &str, this| menu(name.to_owned(), this).width(MENU_NAME_WIDTH);
    let zoom = state.zoom_level();
    let zoom = zoom.map(|level| menu(format!("Zoom: {}", level.name()), Menu::Zoom));
    container(row![
        named("File", Menu::File),
        named("Edit", Menu::Edit),
        zoom
    ])
    .width(Fill)
    .height(MENU_BAR_HEIGHT)
    .align_y(Center)
    .into()
}

/// This menu, open. A press anywhere else only closes it.
fn open_menu(state: &State, menu: Menu) -> Element<'_, Message> {
    let (commands, from_left) = match menu {
        Menu::File => (file_commands(state), 0.0),
        Menu::Edit => (edit_commands(state), MENU_NAME_WIDTH),
        Menu::Zoom => (zoom_commands(), 2.0 * MENU_NAME_WIDTH),
    };
    let commands = container(opaque(commands))
        .width(220)
        .padding(4)
        .style(container::bordered_box);
    let below_its_name = column![
        space().height(MENU_BAR_HEIGHT),
        row![space().width(from_left), commands],
    ];
    let elsewhere = mouse_area(container(below_its_name).width(Fill).height(Fill));
    opaque(elsewhere.on_press(Message::State(Event::MenuToggled(menu))))
}

fn file_commands(state: &State) -> Element<'_, Message> {
    let close = if state.has_photo() {
        "Close Photo"
    } else {
        "Close Window"
    };
    column![
        command("Open…", format!("{COMMAND}O"), Some(Event::ChooseFile)),
        state
            .editing()
            .map(|_| command("Save", format!("{COMMAND}S"), Some(Event::Save))),
        state.editing().map(|_| command(
            "Save As…",
            format!("{SHIFT}{COMMAND}S"),
            state.can_save_as().then_some(Event::SaveAsAsked)
        )),
        state.editing().map(|_| command(
            "Create Snapshot",
            String::new(),
            state
                .can_take_snapshot()
                .then_some(Event::Snapshot(SnapshotEvent::Asked))
        )),
        state.editing().map(|_| command(
            "Restore Snapshot",
            String::new(),
            state
                .can_use_snapshots()
                .then_some(Event::Snapshot(SnapshotEvent::ListAsked))
        )),
        state.editing().map(|_| command(
            "Apply Preset…",
            String::new(),
            state.can_apply_preset().then_some(Event::PresetAsked)
        )),
        state.editing().map(|_| command(
            "Save Preset…",
            String::new(),
            state.can_save_preset().then_some(Event::PresetSaveAsked)
        )),
        state.has_photo().then(|| command(
            "Export…",
            format!("{COMMAND}E"),
            state.can_export().then_some(Event::ExportAsked)
        )),
        command(
            "Show Presets Folder",
            String::new(),
            Some(Event::PresetsFolderAsked)
        ),
        command(close, format!("{COMMAND}W"), Some(Event::Close)),
    ]
    .into()
}

fn edit_commands(state: &State) -> Element<'_, Message> {
    let editing = state.editing();
    let is_point = editing.is_some_and(|editing| editing.point().is_some());
    let if_any = |is_any: fn(&Editing) -> bool, event| editing.filter(|e| is_any(e)).map(|_| event);
    column![
        command(
            "Undo",
            format!("{COMMAND}Z"),
            if_any(Editing::can_undo, Event::Undo)
        ),
        command(
            "Redo",
            format!("{SHIFT}{COMMAND}Z"),
            if_any(Editing::can_redo, Event::Redo)
        ),
        command(
            if is_point {
                "Remove Point"
            } else {
                "Remove Edit"
            },
            DELETE.to_owned(),
            if_any(Editing::can_delete, Event::Deleted)
        ),
    ]
    .into()
}

fn zoom_commands() -> Element<'static, Message> {
    let level = |level: Level| {
        let shortcut = match level {
            Level::Fit => format!("{COMMAND}0"),
            Level::Full => format!("{COMMAND}1"),
            _ => String::new(),
        };
        command(level.name(), shortcut, Some(Event::ZoomedTo(level)))
    };
    let zoom_in = command(
        "Zoom In",
        format!("{COMMAND}+"),
        Some(Event::ZoomStepped(true)),
    );
    let zoom_out = command(
        "Zoom Out",
        format!("{COMMAND}−"),
        Some(Event::ZoomStepped(false)),
    );
    column(Level::ALL.map(level))
        .push(zoom_in)
        .push(zoom_out)
        .into()
}

/// A command in a menu, with its shortcut. Without an event, it cannot be chosen now.
fn command(
    name: &'static str,
    shortcut: String,
    event: Option<Event>,
) -> Element<'static, Message> {
    button(row![
        text(name).size(14).width(Fill),
        text(shortcut).size(14)
    ])
    .style(button::subtle)
    .width(Fill)
    .on_press_maybe(event.map(Message::State))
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
        Content::Photo(photo) => {
            let labels = photo.label_places.into_iter().zip(LABELS);
            let labels = labels.filter_map(|(place, words)| Some(wipe_label(words, place?)));
            let labels: Vec<_> = labels.collect();
            let photo = shader(PhotoView(photo)).width(Fill).height(Fill);
            // The photo is always the first here, so that iced keeps what the pointer holds.
            stack![photo].extend(labels).into()
        }
    };
    let working = state.is_working().then(working);
    let exporting = state.export_sign().map(exporting);
    let area = container(stack![
        content,
        working,
        exporting,
        state.error().map(error)
    ])
    .width(Fill)
    .height(Fill)
    .style(|_: &Theme| container::background(SURROUND));
    let has_room = |size: iced::Size| Message::State(Event::Room(size.width, size.height));
    sensor(area).on_show(has_room).on_resize(has_room).into()
}

/// What one side of the wipe is, over the photo at this place.
fn wipe_label(words: &'static str, (x, y): (f32, f32)) -> Element<'static, Message> {
    let label = container(text(words).size(13))
        .center_x(LABEL.0)
        .center_y(LABEL.1)
        .style(|_: &Theme| {
            container::background(Color::from_rgba(0.0, 0.0, 0.0, 0.6))
                .color(Color::from_rgb(0.95, 0.95, 0.95))
                .border(iced::border::rounded(4))
        });
    pin(label).x(x).y(y).into()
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

/// The sign over the photo that an export is running, in a corner, with the button to cancel it. A bar would move the
/// photo.
fn exporting((words, can_cancel): (&'static str, bool)) -> Element<'static, Message> {
    let cancel = can_cancel.then(|| press("Cancel", Event::ExportCancelled));
    let sign = row![text(words), cancel].spacing(12).align_y(Center);
    let sign = container(sign).padding(8).style(container::bordered_box);
    container(opaque(sign))
        .padding(12)
        .width(Fill)
        .height(Fill)
        .align_x(Right)
        .into()
}

/// An error in the middle of the window.
fn error(error: &Error) -> Element<'_, Message> {
    let title = match error.failure {
        Failure::Opening => format!("{} cannot be opened", error.file),
        Failure::Starting => format!("No project can be started for {}", error.file),
        Failure::Exporting => format!("The photo was not exported as {}", error.file),
        Failure::UsingPreset => format!("The preset {} cannot be used", error.file),
        Failure::SavingPreset => format!("The preset {} was not saved", error.file),
        Failure::SavingAs => format!("The project was not saved as {}", error.file),
        Failure::TakingSnapshot => format!("No snapshot could be taken of {}", error.file),
        Failure::RestoringSnapshot => {
            format!("The snapshot “{}” cannot be restored", error.file)
        }
        Failure::ShowingPresets => "The presets folder cannot be shown".to_owned(),
    };
    let title = text(title).size(18);
    // Many lines get only what is left, so that the button always has room.
    let is_long = error.problem.lines().count() > FEW_LINES;
    let (height, most) = if is_long {
        (Fill, MESSAGE_HEIGHT)
    } else {
        (Shrink, f32::INFINITY)
    };
    let problem = scrollable(text(&error.problem)).height(height);
    let dismiss = button("OK").on_press(Message::State(Event::ErrorDismissed));
    let lines = column![title, problem, dismiss].spacing(12).align_x(Center);
    let panel = container(lines).max_width(520).max_height(most);
    center(panel.padding(20).style(container::bordered_box)).into()
}
