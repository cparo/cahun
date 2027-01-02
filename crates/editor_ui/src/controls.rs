//! The controls of the selected step, beside the photo. They know nothing of the strip.

use editor_core::exposure::Exposure;
use iced::widget::{button, column, container, row, slider, text, text_input, toggler};
use iced::{Center, Element, Fill};

use crate::app::Message;
use crate::editing::{Editing, STEPS_PER_STOP};
use crate::kinds;
use crate::state::Event;
use crate::typing::EXPOSURE_FIELD;

/// The width of the area beside the photo.
const PANEL_WIDTH: f32 = 260.0;

/// What is beside the photo.
pub fn panel<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let panel = container(content).padding(16);
    panel.width(PANEL_WIDTH).height(Fill).into()
}

/// The controls of the step that is selected in the open project.
pub fn controls(editing: &Editing) -> Element<'_, Message> {
    let Some(edit) = editing.selected_edit() else {
        return panel(text(kinds::SENSOR_STAGE).size(18));
    };
    let enabled = toggler(edit.enabled)
        .label("Enabled")
        .on_toggle(|enabled| Message::State(Event::EditEnabled(enabled)));
    let remove = button("Remove")
        .style(button::secondary)
        .on_press(Message::State(Event::EditRemoved));
    panel(
        column![
            text(kinds::name(&edit.kind)).size(18),
            enabled,
            editing.exposure().map(|stops| exposure(editing, stops)),
            remove,
        ]
        .spacing(16),
    )
}

/// The control of an exposure edit.
fn exposure(editing: &Editing, stops: f32) -> Element<'_, Message> {
    let steps = |stops: f32| stops * STEPS_PER_STOP;
    let range = steps(Exposure::STOPS.min)..=steps(Exposure::STOPS.max);
    let slider = slider(range, steps(stops), |steps| {
        Message::State(Event::ExposureMoved(steps))
    });
    let slider = slider.on_release(Message::State(Event::AdjustmentFinished));
    let field = text_input("", &editing.exposure_text())
        .id(EXPOSURE_FIELD)
        .on_input(|text| Message::State(Event::ExposureTyped(text)))
        .on_submit(Message::State(Event::ExposureEntered))
        .width(70);
    let heading = row![text("Exposure").width(Fill), field, text("stops")];
    let problem = editing.exposure_problem().map(text);
    column![heading.spacing(8).align_y(Center), slider, problem]
        .spacing(12)
        .into()
}
