//! The controls of the selected step, beside the photo. They know nothing of the strip.

use editor_core::edit::EditKind;
use editor_core::histogram::Histogram;
use editor_core::tone_curve::ToneCurve;
use iced::widget::{
    button, column, container, row, scrollable, shader, slider, space, text, text_input, toggler,
};
use iced::{Center, Element, Fill, Left, Right};

use crate::app::Message;
use crate::curve_changes::{allow_falling, is_between, join_handles};
use crate::curve_pointer::{MARGIN, STOP, WIDGET};
use crate::curve_view::CurveView;
use crate::editing::Editing;
use crate::kinds;
use crate::numbers::Number;
use crate::state::Event;

/// The space around the controls, which the scroll bar is drawn over.
const PADDING: f32 = 16.0;

/// The width of the area beside the photo: as much as the grid of a tone curve needs. It is the same for every step, so
/// that the photo keeps its size.
const PANEL_WIDTH: f32 = WIDGET + 2.0 * PADDING;

/// What is beside the photo. It scrolls if it is too long for the window.
pub fn panel<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let content = container(content).padding(PADDING).width(Fill);
    let panel = scrollable(content).height(Fill);
    container(panel).width(PANEL_WIDTH).height(Fill).into()
}

/// The controls of the step that is selected in the open project. `noise_note` is for those that depend on the photo's
/// noise, and `histogram` shows the lightness that reaches the selected tone curve.
pub fn controls<'a>(
    editing: &'a Editing,
    noise_note: Option<&'a str>,
    histogram: Option<&'a Histogram>,
) -> Element<'a, Message> {
    let Some(edit) = editing.selected_edit() else {
        return sensor_stage(editing, noise_note);
    };
    let enabled = toggler(edit.enabled)
        .label("Enabled")
        .on_toggle(|enabled| Message::State(Event::EditEnabled(enabled)));
    let curve = editing.curve();
    let grid = curve.map(|curve| grid(editing, curve, histogram));
    let falling = curve.map(falling);
    // Those of a point are with its other controls.
    let numbers = editing.numbers().iter();
    let numbers = numbers.filter(|number| number.has_slider());
    let numbers = numbers.map(|this| number(editing, *this));
    let note = matches!(edit.kind, EditKind::Sharpening(_)).then(|| {
        note("Judge sharpening at 100% zoom. At other sizes, the finest detail does not show.")
    });
    let remove = button("Remove edit")
        .style(button::secondary)
        .on_press(Message::State(Event::EditRemoved));
    let controls = column![text(kinds::name(&edit.kind)).size(18), enabled];
    let controls = controls.push(grid).extend(numbers).push(falling);
    let controls = controls.push(note).push(remove);
    panel(controls.spacing(16))
}

/// A tone curve, and the controls of its selected point.
fn grid<'a>(
    editing: &'a Editing,
    curve: &'a ToneCurve,
    histogram: Option<&Histogram>,
) -> Element<'a, Message> {
    let view = shader(CurveView {
        curve: curve.clone(),
        point: editing.point(),
        is_held: editing.is_holding_curve(),
        histogram: histogram.cloned(),
    });
    let selected = editing.point().filter(|at| *at < curve.points().len());
    let point = match selected {
        Some(at) => point(editing, curve, at),
        None => note(
            "Click the curve to add a point, or a point to select it. Drag points and their handles to shape the \
             curve.",
        ),
    };
    let grid = column![view.width(WIDGET).height(WIDGET), scale()];
    column![grid, point].spacing(12).into()
}

/// The stops below the grid, each under its line. The output goes up by the same ones.
fn scale() -> Element<'static, Message> {
    let between = 4.0 * STOP;
    let end = MARGIN + between / 2.0;
    let stop = |words, width| container(text(words).size(12)).width(width);
    row![
        stop("\u{2212}12", end).align_x(Left),
        stop("\u{2212}8", between).align_x(Center),
        stop("\u{2212}4", between).align_x(Center),
        stop("White", between).align_x(Center),
        stop("+4", end).align_x(Right),
    ]
    .into()
}

/// The controls of this point of the curve.
fn point<'a>(editing: &'a Editing, curve: &ToneCurve, at: usize) -> Element<'a, Message> {
    let heading = text(format!("Point {} of {}", at + 1, curve.points().len()));
    let numbers = editing.numbers().iter();
    let numbers = numbers.filter(|number| !number.has_slider());
    let numbers = column(numbers.map(|this| number(editing, *this))).spacing(8);
    let is_between = is_between(curve, at);
    let handles = is_between.then(|| {
        let is_split = curve.points()[at].split;
        let can_change = !is_split || join_handles(curve, at).is_some();
        let split = toggler(is_split).label("Split handles").on_toggle_maybe(
            can_change.then_some(|split| Message::State(Event::HandlesSplit(split))),
        );
        let why = (!can_change).then(|| note("They cannot be joined where they are now."));
        column![split, why].spacing(8)
    });
    let remove = is_between.then(|| {
        button("Remove point")
            .style(button::secondary)
            .on_press(Message::State(Event::PointRemoved))
    });
    let end = (!is_between).then(|| note("An end of the curve moves only up and down."));
    column![heading, numbers, end, handles, remove]
        .spacing(12)
        .into()
}

/// The switch that lets this curve fall. It cannot be turned off while the curve falls.
fn falling(curve: &ToneCurve) -> Element<'static, Message> {
    let can_change = !curve.allow_falling() || allow_falling(curve, false).is_some();
    let allow = toggler(curve.allow_falling())
        .label("Allow falling")
        .on_toggle_maybe(
            can_change.then_some(|allowed| Message::State(Event::FallingAllowed(allowed))),
        );
    let words = if can_change {
        "Lets brighter input give darker output."
    } else {
        "The curve falls now, so this cannot be turned off."
    };
    column![allow, note(words)].spacing(8).into()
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

/// The field of a setting that is a number, and its slider if it has one.
fn number(editing: &Editing, number: Number) -> Element<'_, Message> {
    let value = editing.value(number).unwrap_or(number.setting().default);
    let slider = || {
        let slider = slider(number.places(), number.place(value), move |place| {
            Message::State(Event::NumberMoved(number, place))
        });
        let slider = slider.step(number.step());
        slider.on_release(Message::State(Event::AdjustmentFinished))
    };
    let slider = number.has_slider().then(slider);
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
