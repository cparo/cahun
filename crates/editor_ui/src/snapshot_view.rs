//! What the dialogs about snapshots look like.

use std::ops::Range;

use editor_core::snapshot::Snapshot;
use iced::widget::scrollable::AbsoluteOffset;
use iced::widget::text::Wrapping;
use iced::widget::{
    Column, button, center, column, container, opaque, operation, row, scrollable, space, text,
    text_input,
};
use iced::{Element, Fill, Task};

use crate::app::Message;
use crate::fault_view;
use crate::state::{Event, SnapshotDialog, SnapshotEvent, shown_name};

/// The name of the field for a snapshot's name.
pub const NAME_FIELD: &str = "snapshot name";

/// The name of the part that scrolls.
const SCROLLED: &str = "snapshots";

/// The height of a snapshot in the list.
const ROW_HEIGHT: f32 = 46.0;

/// The most height of the list. In a lower window, it gets what is left.
const LIST_HEIGHT: f32 = 9.0 * ROW_HEIGHT;

/// The height of what is above, below and around the list in its dialog.
const AROUND_LIST: f32 = 128.0;

/// Puts the cursor into the field for the name, with all of it selected.
pub fn type_name<T: Send + 'static>() -> Task<T> {
    operation::focus(NAME_FIELD).chain(operation::select_all(NAME_FIELD))
}

/// Scrolls the list to this place, in logical pixels.
pub fn scroll_to<T>(place: f32) -> Task<T> {
    let offset = AbsoluteOffset {
        x: None,
        y: Some(place),
    };
    operation::scroll_to(SCROLLED, offset)
}

/// The dialog. Nothing else can be pressed while it is open.
pub fn view(dialog: SnapshotDialog<'_>) -> Element<'_, Message> {
    let height = match &dialog {
        SnapshotDialog::List { snapshots, .. } if !snapshots.is_empty() => {
            AROUND_LIST + LIST_HEIGHT.min(snapshots.len() as f32 * ROW_HEIGHT)
        }
        _ => f32::INFINITY,
    };
    let content = match dialog {
        SnapshotDialog::Name { name, is_new } => naming(name, is_new),
        SnapshotDialog::List {
            snapshots,
            selected,
            scroll,
            is_reading,
        } => list(snapshots, selected, scroll, is_reading),
        SnapshotDialog::Delete(snapshot) => column![
            title(format!("Delete “{}”?", shown_name(snapshot))),
            text("You cannot undo this."),
            row![
                space().width(Fill),
                cancel("Cancel"),
                press("Delete", Some(SnapshotEvent::DeleteConfirmed)).style(button::danger),
            ]
            .spacing(8),
        ],
        SnapshotDialog::Faults(question) => {
            let event = |event| Event::Snapshot(SnapshotEvent::Faults(event));
            return fault_view::view(fault_view::About::Snapshot, question, event);
        }
        SnapshotDialog::Restore { snapshot, can_take } => restoring(snapshot, can_take),
    };
    let panel = container(content.spacing(16)).padding(20).max_width(560);
    let panel = panel.max_height(height);
    opaque(center(panel.style(container::bordered_box)).padding(12))
}

/// A button that sends this, if it can be pressed now.
fn press(words: &str, event: Option<SnapshotEvent>) -> button::Button<'_, Message> {
    button(text(words)).on_press_maybe(event.map(message))
}

/// The button that goes back or closes the dialog.
fn cancel(words: &str) -> button::Button<'_, Message> {
    press(words, Some(SnapshotEvent::Cancelled)).style(button::secondary)
}

fn message(event: SnapshotEvent) -> Message {
    Message::State(Event::Snapshot(event))
}

fn title(words: String) -> text::Text<'static> {
    text(words).size(18)
}

/// The dialog for the name of a snapshot.
fn naming(name: &str, is_new: bool) -> Column<'_, Message> {
    let (words, enter) = if is_new {
        ("Create Snapshot", "Create")
    } else {
        ("Rename Snapshot", "Rename")
    };
    let field = text_input("Name", name)
        .id(NAME_FIELD)
        .on_input(|name| message(SnapshotEvent::NameTyped(name)))
        .on_submit(message(SnapshotEvent::NameEntered));
    let enter = press(enter, Some(SnapshotEvent::NameEntered));
    column![
        title(words.to_owned()),
        field,
        row![space().width(Fill), cancel("Cancel"), enter].spacing(8),
    ]
}

/// The list of all snapshots, the newest first.
fn list(
    snapshots: &[Snapshot],
    selected: Option<u16>,
    scroll: f32,
    is_reading: bool,
) -> Column<'_, Message> {
    let shown = shown_rows(snapshots.len(), scroll);
    let above = shown.start as f32 * ROW_HEIGHT;
    let below = (snapshots.len() - shown.end) as f32 * ROW_HEIGHT;
    let rows = snapshots.iter().rev().skip(shown.start).take(shown.len());
    let rows = rows.map(|snapshot| {
        let event = SnapshotEvent::Selected(snapshot.number());
        let event = (!is_reading).then(|| message(event));
        line(snapshot, selected == Some(snapshot.number()), event)
    });
    // iced lays out everything that it is given, so it is given only what can be seen.
    let rows = column(rows);
    let rows = column![space().height(above), rows, space().height(below)];
    let list: Element<'_, Message> = if snapshots.is_empty() {
        text("This project has no snapshots yet. To keep the photo as it is now, choose Create Snapshot in the File menu.")
            .into()
    } else {
        scrollable(rows)
            .id(SCROLLED)
            .on_scroll(|view| message(SnapshotEvent::Scrolled(view.absolute_offset().y)))
            .width(Fill)
            // All that the dialog has left, whose height is limited.
            .height(Fill)
            .into()
    };
    let may_act = !is_reading && selected.is_some();
    let act = |event| may_act.then_some(event);
    let restore = if is_reading {
        "Restoring…"
    } else {
        "Restore"
    };
    column![
        title("Restore Snapshot".to_owned()),
        list,
        row![
            press("Rename…", act(SnapshotEvent::RenameAsked)).style(button::secondary),
            press("Delete…", act(SnapshotEvent::DeleteAsked)).style(button::secondary),
            space().width(Fill),
            cancel("Close"),
            press(restore, act(SnapshotEvent::RestoreAsked)),
        ]
        .spacing(8),
    ]
}

/// Which of so many rows to show when the list is scrolled this far down. That is some more than fit, as the list may
/// have become shorter since it was scrolled.
fn shown_rows(count: usize, scroll: f32) -> Range<usize> {
    let fit = (LIST_HEIGHT / ROW_HEIGHT).ceil() as usize + 1;
    let first = ((scroll.max(0.0) / ROW_HEIGHT) as usize).min(count);
    first.saturating_sub(fit)..first.saturating_add(fit).min(count)
}

/// A snapshot in the list, which is selected when it is pressed.
fn line(
    snapshot: &Snapshot,
    is_selected: bool,
    event: Option<Message>,
) -> Element<'static, Message> {
    let time = format!("{} UTC{}", snapshot.time, snapshot.time.offset_text());
    let lines = column![
        text(shown_name(snapshot)).size(15).wrapping(Wrapping::None),
        text(time).size(12).wrapping(Wrapping::None),
    ];
    let style = if is_selected {
        button::primary
    } else {
        button::subtle
    };
    button(container(lines).clip(true).width(Fill))
        .style(style)
        .padding([3, 8])
        .width(Fill)
        .height(ROW_HEIGHT)
        .on_press_maybe(event)
        .into()
}

/// The question what to do about the present state before this snapshot is restored.
fn restoring(snapshot: &Snapshot, can_take: bool) -> Column<'_, Message> {
    let take = SnapshotEvent::RestoreConfirmed(true);
    let take = press("Take Snapshot First", can_take.then_some(take));
    let anyway = press(
        "Restore Anyway",
        Some(SnapshotEvent::RestoreConfirmed(false)),
    );
    column![
        title("The photo as it is now is in no snapshot".to_owned()),
        text(format!(
            "Restoring “{}” replaces all edits and the export settings. Undo brings back the edits, but not the export \
             settings.",
            shown_name(snapshot)
        )),
        row![
            space().width(Fill),
            cancel("Cancel"),
            anyway.style(button::secondary),
            take
        ]
        .spacing(8),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shown_rows_are_few_and_cover_what_can_be_seen() {
        assert_eq!(shown_rows(0, 0.0), 0..0);
        assert_eq!(shown_rows(3, 0.0), 0..3);
        let rows = LIST_HEIGHT / ROW_HEIGHT;
        for first in [0.0, 1.0, 500.5, 9990.0] {
            let shown = shown_rows(9999, first * ROW_HEIGHT);
            assert!(shown.len() < 25, "{shown:?}");
            assert!(shown.start as f32 <= first);
            assert!(shown.end as f32 >= (first + rows).min(9999.0));
        }
        // Scrolled further than there is now, iced shows the end.
        let shown = shown_rows(100, 100_000.0);
        assert!(shown.start as f32 <= 100.0 - rows && shown.end == 100);
        assert_eq!(shown_rows(5, f32::NAN).end, 5);
    }
}
