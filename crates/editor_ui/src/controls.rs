//! The controls of the selected step, beside the photo. They know nothing of the strip.

use editor_core::edit::EditKind;
use iced::widget::{
    button, column, container, row, scrollable, slider, space, text, text_input, toggler,
};
use iced::{Center, Element, Fill};

use crate::app::Message;
use crate::editing::Editing;
use crate::kinds;
use crate::numbers::Number;
use crate::state::Event;

/// The width of the area beside the photo.
const PANEL_WIDTH: f32 = 260.0;

/// What is beside the photo. It scrolls if it is too long for the window.
pub fn panel<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let content = container(content).padding(16).width(Fill);
    let panel = scrollable(content).height(Fill);
    container(panel).width(PANEL_WIDTH).height(Fill).into()
}

/// The controls of the step that is selected in the open project. `noise_note` is for those that depend on the photo's
/// noise.
pub fn controls<'a>(editing: &'a Editing, noise_note: Option<&'a str>) -> Element<'a, Message> {
    let Some(edit) = editing.selected_edit() else {
        return sensor_stage(editing, noise_note);
    };
    let enabled = toggler(edit.enabled)
        .label("Enabled")
        .on_toggle(|enabled| Message::State(Event::EditEnabled(enabled)));
    let numbers = editing.numbers().iter();
    let numbers = numbers.map(|this| number(editing, *this));
    let note = matches!(edit.kind, EditKind::Sharpening(_)).then(|| {
        note("Judge sharpening at 100% zoom. At other sizes, the finest detail does not show.")
    });
    let remove = button("Remove")
        .style(button::secondary)
        .on_press(Message::State(Event::EditRemoved));
    let controls = column![text(kinds::name(&edit.kind)).size(18), enabled];
    let controls = controls.extend(numbers).push(note).push(remove);
    panel(controls.spacing(16))
}

/// The controls of the sensor stage.
fn sensor_stage<'a>(editing: &'a Editing, noise_note: Option<&'a str>) -> Element<'a, Message> {
    let hot_pixel_fix = &editing.state().sensor_stage.hot_pixel_fix;
    let hot_pixels = toggler(hot_pixel_fix.enabled())
        .label("Fix hot pixels")
        .on_toggle(|enabled| Message::State(Event::HotPixelsFixed(enabled)));
    let noise_note = || noise_note.map(note);
    let controls = column![
        text(kinds::SENSOR_STAGE).size(18),
        white_balance(editing),
        space().height(0),
        column![hot_pixels, noise_note()].spacing(8),
        space().height(0),
        column![number(editing, Number::NoiseReduction), noise_note()].spacing(8),
    ];
    panel(controls.spacing(16))
}

/// The controls of the white balance.
fn white_balance(editing: &Editing) -> Element<'_, Message> {
    let is_as_shot = editing.is_as_shot();
    let heading = if is_as_shot {
        "White balance: as shot"
    } else {
        "White balance"
    };
    // Without an event, it cannot be pressed.
    let as_shot = button("As shot")
        .style(button::secondary)
        .on_press_maybe((!is_as_shot).then_some(Message::State(Event::AsShotChosen)));
    let picker = editing.picker();
    let style = if picker.is_some() {
        button::primary
    } else {
        button::secondary
    };
    let pick = button("Pick a gray place")
        .style(style)
        .on_press(Message::State(Event::PickerToggled));
    let hint = picker.map(|picker| {
        let problem = picker.problem.map(|problem| {
            let problem = problem.to_string();
            text(format!("Not changed: {problem}. Try another place."))
        });
        let hint = note("Click a place in the photo that should be gray or white. Escape stops.");
        column![problem, hint].spacing(8)
    });
    column![
        text(heading),
        number(editing, Number::Temperature),
        number(editing, Number::Tint),
        row![pick, as_shot].spacing(8),
        hint,
    ]
    .spacing(12)
    .into()
}

/// The slider and the field of a setting that is a number.
fn number(editing: &Editing, number: Number) -> Element<'_, Message> {
    let value = editing.value(number).unwrap_or(number.setting().default);
    let slider = slider(number.places(), number.place(value), move |place| {
        Message::State(Event::NumberMoved(number, place))
    });
    let slider = slider.step(number.step());
    let slider = slider.on_release(Message::State(Event::AdjustmentFinished));
    let field = text_input("", &editing.text(number))
        .id(number.field())
        .on_input(move |text| Message::State(Event::NumberTyped(number, text)))
        .on_submit(Message::State(Event::NumberEntered))
        .width(70);
    let heading = row![
        text(number.name()).width(Fill),
        field,
        number.unit().map(text)
    ];
    let problem = editing.problem_with(number).map(text);
    column![heading.spacing(8).align_y(Center), slider, problem]
        .spacing(8)
        .into()
}

/// Something worth knowing about the controls above it.
fn note(words: &str) -> Element<'_, Message> {
    text(words).size(13).style(text::secondary).into()
}
