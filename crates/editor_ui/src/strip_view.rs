//! What the strip under the photo looks like, and how the pointer reaches it. It knows nothing of the controls.

use std::time::Instant;

use editor_core::state::Step;
use iced::border::Radius;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::shader::Action;
use iced::widget::{
    Id, button, center, column, container, pick_list, row, scrollable, sensor, shader, space,
    stack, text,
};
use iced::{Border, Center, Color, Element, Fill, Rectangle, Task, Theme, mouse, window};

use crate::app::Message;
use crate::kinds::NewEdit;
use crate::rendering::STEP_PICTURE;
use crate::state::Event;
use crate::step_picture::StepPicture;
use crate::strip::{ADD_WIDTH, GAP, NEXT_WIDTH, STEP_WIDTH, Share, Strip, StripStep, WHOLE};
use crate::unseen::Unseen;

/// The name of the part that scrolls.
const SCROLLED: Id = Id::new("strip");

/// The space around what a step shows.
const PADDING: f32 = (STEP_WIDTH - PICTURE.0) / 2.0;

/// The room for a step's picture. On a screen with two pixels for each logical one, the picture fills it exactly.
const PICTURE: (f32, f32) = (STEP_PICTURE.0 as f32 / 2.0, STEP_PICTURE.1 as f32 / 2.0);

/// The height of a step's name.
const NAME_HEIGHT: f32 = 20.0;

/// The height of the mark on an edit that waits for the user.
const MARK_HEIGHT: f32 = 20.0;

/// The height of a step.
const STEP_HEIGHT: f32 = PICTURE.1 + NAME_HEIGHT + 2.0 * PADDING;

/// The height of the scroll bar and the space above it. It is kept free when there is none, so that the photo does not
/// change its size.
const SCROLL_BAR: (f32, f32) = (10.0, 2.0);

/// The name of an edit that is skipped, or that is being dragged away.
const DIMMED_NAME: Color = Color::from_rgb(0.6, 0.6, 0.6);

/// What lies over an edit that is skipped, or that is being dragged away.
const DIMMED: Color = Color::from_rgba(0.1, 0.1, 0.1, 0.7);

/// Scrolls the strip to this place, in logical pixels.
pub fn scroll_to<T>(place: f32) -> Task<T> {
    let offset = scrollable::AbsoluteOffset {
        x: Some(place),
        y: None,
    };
    iced::widget::operation::scroll_to(SCROLLED, offset)
}

/// The strip.
pub fn view(strip: Strip) -> Element<'static, Message> {
    let pointer = Pointer {
        may_drag: strip.may_change,
        is_dragging: strip.dragged.is_some(),
        is_pulled: strip.is_pulled,
    };
    let next = strip.steps.iter().any(|step| step.needs_input).then(next);
    let landing = strip.dragged.map(|(_, before)| before);
    let add = strip.may_change.then(|| add(strip.has_room));
    let mut line = row![gap(false)];
    for (at, step) in strip.steps.into_iter().enumerate() {
        let place = at.checked_sub(1).map_or(Step::SensorStage, Step::Edit);
        let is_selected = place == strip.selected;
        let is_dragged = (strip.dragged).is_some_and(|(edit, _)| place == Step::Edit(edit));
        // The sensor stage is before the first edit, so what follows step `at` is before the edit `at`.
        line = line
            .push(step_view(step, is_selected, is_dragged))
            .push(gap(landing == Some(at)));
    }
    let scrolled = scrollable(line.push(add).push(gap(false)))
        .id(SCROLLED)
        .direction(Direction::Horizontal(
            Scrollbar::new()
                .width(SCROLL_BAR.0)
                .scroller_width(SCROLL_BAR.0)
                .spacing(SCROLL_BAR.1),
        ))
        .on_scroll(|viewport| Message::State(Event::StripScrolled(viewport.absolute_offset().x)))
        .width(Fill);
    let pointer = shader(pointer).width(Fill).height(STEP_HEIGHT);
    let has_room = |size: iced::Size| Message::State(Event::StripRoom(size.width));
    let strip = sensor(row![stack![scrolled, pointer].width(Fill), next])
        .on_show(has_room)
        .on_resize(has_room);
    let height = STEP_HEIGHT + SCROLL_BAR.0 + SCROLL_BAR.1 + 2.0 * GAP;
    container(strip)
        .padding([GAP, 0.0])
        .width(Fill)
        .height(height)
        .into()
}

/// The space between two steps, with a line in it if the edit being dragged would land there.
fn gap(is_landing: bool) -> Element<'static, Message> {
    let line = is_landing.then(|| {
        let line = container(space()).width(4).height(Fill);
        line.style(|theme: &Theme| container::background(theme.palette().primary))
    });
    let gap = container(line).width(GAP).height(STEP_HEIGHT);
    gap.align_x(Center).into()
}

/// How large this part of a picture of this size is drawn, in logical pixels: as large as there is room for. All of a picture is not
/// drawn larger than for a screen that has two pixels for each logical one.
fn shown_size((width, height): (u32, u32), part: Share) -> (f32, f32) {
    let [_, _, wide, high] = part;
    let (width, height) = (width as f32 * wide, height as f32 * high);
    let scale = (PICTURE.0 / width).min(PICTURE.1 / height);
    let scale = if part == WHOLE { scale.min(0.5) } else { scale };
    (width * scale, height * scale)
}

/// One step: a picture of the image after it, and its name.
fn step_view(step: StripStep, is_selected: bool, is_dragged: bool) -> Element<'static, Message> {
    let picture = step.picture.map(|picture| {
        let (width, height) = shown_size(picture.size(), step.part);
        let picture = shader(StepPicture(picture, step.part));
        center(picture.width(width).height(height))
    });
    let mark = step.is_skipped.then(|| text("Skipped").size(13));
    let is_dimmed = step.is_skipped || is_dragged;
    let shade = is_dimmed.then(|| center(mark).style(|_: &Theme| container::background(DIMMED)));
    let waits = step.needs_input.then(needs_input);
    let picture = container(stack![picture, shade, waits])
        .width(PICTURE.0)
        .height(PICTURE.1);
    let name = text(step.name).size(13);
    let name = name.color_maybe(is_dimmed.then_some(DIMMED_NAME));
    let name = container(name).height(NAME_HEIGHT).align_y(Center);
    let content = column![picture, name].align_x(Center);
    let step = container(content)
        .padding(PADDING)
        .width(STEP_WIDTH)
        .height(STEP_HEIGHT);
    step.style(move |theme: &Theme| {
        let palette = theme.extended_palette();
        let color = if is_selected {
            palette.primary.base.color
        } else {
            Color::TRANSPARENT
        };
        container::background(palette.background.weak.color).border(Border {
            color,
            width: 2.0,
            radius: Radius::new(4),
        })
    })
    .into()
}

/// The mark on a step that waits for the user, at the bottom of its picture. Its own background keeps it readable on any picture,
/// and the edge that shows the selected step stays free.
fn needs_input() -> Element<'static, Message> {
    let mark = container(text("Needs input").size(13))
        .center_x(Fill)
        .center_y(MARK_HEIGHT)
        .style(|theme: &Theme| {
            let colors = theme.extended_palette().warning.base;
            container::background(colors.color).color(colors.text)
        });
    container(mark).align_bottom(Fill).into()
}

/// The button that selects the next edit that waits for the user, beside the strip, in the color of their marks.
fn next() -> Element<'static, Message> {
    let words = text("Next edit that needs input").size(13);
    let button = button(words.width(Fill).align_x(Center))
        .style(button::warning)
        .on_press(Message::State(Event::NextWaitingAsked));
    container(button)
        .padding([0.0, GAP])
        .width(NEXT_WIDTH)
        .height(STEP_HEIGHT)
        .align_y(Center)
        .into()
}

/// The list of edits to add, after the last step.
fn add(has_room: bool) -> Element<'static, Message> {
    let add: Element<'static, Message> = if has_room {
        pick_list(NewEdit::ALL, None::<NewEdit>, |new| {
            Message::State(Event::EditAdded(new))
        })
        .placeholder("Add edit…")
        .handle(pick_list::Handle::None)
        .text_size(14)
        .width(Fill)
        .into()
    } else {
        text("There is no room for more edits.").size(13).into()
    };
    let add = container(add).width(ADD_WIDTH).height(STEP_HEIGHT);
    add.align_y(Center).into()
}

/// Passes on what the pointer does over the visible part of the strip. It lies over the steps, and lets through what
/// it does not need, such as scrolling.
#[derive(Debug, Clone, Copy)]
struct Pointer {
    /// Whether an edit can be dragged.
    may_drag: bool,
    /// Whether one is.
    is_dragging: bool,
    /// Whether the strip goes on scrolling as long as the pointer stays where it is.
    is_pulled: bool,
}

/// Since when the pointer is held, and when that was last passed on.
#[derive(Debug, Default)]
struct Hold(Option<Instant>);

impl shader::Program<Message> for Pointer {
    type State = Hold;
    type Primitive = Unseen;

    fn update(
        &self,
        hold: &mut Hold,
        event: &iced::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let publish = |event| Some(Action::publish(Message::State(event)));
        // While it is held, it may be anywhere, over other things too.
        let at = || Some(cursor.land().position()?.x - bounds.x);
        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let pressed = cursor.position_in(bounds)?;
                hold.0 = self.may_drag.then(Instant::now);
                publish(Event::StripPressed(pressed.x))
            }
            iced::Event::Mouse(mouse::Event::CursorMoved { .. }) if hold.0.is_some() => {
                publish(Event::StripHeld(at()?, 0.0))
            }
            iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                hold.0.take()?;
                publish(Event::StripReleased(at()))
            }
            iced::Event::Window(window::Event::RedrawRequested(now)) => {
                let last = hold.0.as_mut()?;
                let since = now.saturating_duration_since(*last);
                *last = *now;
                if !self.is_pulled {
                    return None;
                }
                // After a pause in drawing, it must not jump.
                publish(Event::StripHeld(at()?, since.as_secs_f32().min(0.05)))
            }
            _ => None,
        }
    }

    fn draw(&self, _hold: &Hold, _cursor: mouse::Cursor, _bounds: Rectangle) -> Unseen {
        Unseen
    }

    fn mouse_interaction(
        &self,
        _hold: &Hold,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        // Any other than none would keep the wheel from the strip below.
        if self.is_dragging {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::None
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;
    use iced::widget::shader::Program;

    use super::*;

    /// Where the strip is in the window.
    const BOUNDS: Rectangle = Rectangle {
        x: 10.0,
        y: 600.0,
        width: 500.0,
        height: 100.0,
    };

    const PRESS: mouse::Event = mouse::Event::ButtonPressed(mouse::Button::Left);
    const RELEASE: mouse::Event = mouse::Event::ButtonReleased(mouse::Button::Left);
    const MOVE: mouse::Event = mouse::Event::CursorMoved {
        position: Point::ORIGIN,
    };

    /// What is passed on of this event at this point in the window.
    fn passed_on(
        pointer: Pointer,
        hold: &mut Hold,
        event: mouse::Event,
        at: Option<(f32, f32)>,
    ) -> Option<Event> {
        let cursor = at.map_or(mouse::Cursor::Unavailable, |(x, y)| {
            mouse::Cursor::Available(Point::new(x, y))
        });
        match pointer
            .update(hold, &iced::Event::Mouse(event), BOUNDS, cursor)?
            .into_inner()
        {
            (Some(Message::State(event)), ..) => Some(event),
            _ => None,
        }
    }

    #[test]
    fn test_shown_size_keeps_the_shape_of_the_part() {
        for (size, part, expected) in [
            ((240, 160), WHOLE, (120.0, 80.0)),
            ((106, 160), WHOLE, (53.0, 80.0)),
            // Those made while a compose edit is in use are larger.
            ((480, 320), WHOLE, (120.0, 80.0)),
            ((200, 320), WHOLE, (50.0, 80.0)),
            ((200, 320), [0.0, 0.25, 1.0, 0.5], (100.0, 80.0)),
            ((60, 40), WHOLE, (30.0, 20.0)),
        ] {
            assert_eq!(shown_size(size, part), expected, "{size:?}");
        }
    }

    #[test]
    fn test_pointer_follows_an_edit_that_it_holds_out_of_the_strip() {
        let pointer = Pointer {
            may_drag: true,
            is_dragging: false,
            is_pulled: false,
        };
        let mut hold = Hold::default();
        let mut passed_on = |event: mouse::Event, at| passed_on(pointer, &mut hold, event, at);
        // Nothing is held yet, or the press is elsewhere.
        for event in [MOVE, RELEASE] {
            assert!(passed_on(event, Some((20.0, 650.0))).is_none());
        }
        assert!(passed_on(PRESS, Some((20.0, 300.0))).is_none());
        assert!(passed_on(MOVE, Some((20.0, 650.0))).is_none());
        let pressed = passed_on(PRESS, Some((20.0, 650.0)));
        assert!(matches!(pressed, Some(Event::StripPressed(10.0))));
        let held = passed_on(MOVE, Some((0.0, 100.0)));
        assert!(matches!(held, Some(Event::StripHeld(-10.0, 0.0))));
        assert!(passed_on(MOVE, None).is_none());
        let released = passed_on(RELEASE, None);
        assert!(matches!(released, Some(Event::StripReleased(None))));
        assert!(passed_on(MOVE, Some((20.0, 650.0))).is_none());
    }

    #[test]
    fn test_pointer_holds_nothing_without_a_project() {
        let pointer = Pointer {
            may_drag: false,
            is_dragging: false,
            is_pulled: false,
        };
        let mut hold = Hold::default();
        let at = Some((20.0, 650.0));
        let pressed = passed_on(pointer, &mut hold, PRESS, at);
        assert!(matches!(pressed, Some(Event::StripPressed(_))));
        let moved = passed_on(pointer, &mut hold, MOVE, at);
        assert!(moved.is_none());
    }
}
