//! The fields that the user types in, and the shortcuts that mean something else there.

use iced::keyboard::{self, Modifiers};
use iced::widget::operation;
use iced::widget::shader::{self, Action};
use iced::{Rectangle, Task, mouse};

use crate::compose_controls::RATIO_FIELD;
use crate::numbers::Number;
use crate::snapshot_view::NAME_FIELD;
use crate::state::Event;
use crate::unseen::Unseen;

/// Whether the user is typing in a field now.
pub fn is_typing() -> Task<bool> {
    // A field that is not in the window gives no answer.
    let numbers = Number::ALL.into_iter().chain([Number::JpegQuality]);
    let fields = numbers.map(Number::field).chain([RATIO_FIELD, NAME_FIELD]);
    let fields = fields.map(operation::is_focused);
    let answers = Task::batch(fields).collect();
    answers.map(|answers| answers.contains(&true))
}

/// What becomes of a shortcut that changes the chain, depending on whether the user is typing in a field. There, only
/// the typing can be undone.
pub fn meant(event: Event, is_typing: bool) -> Option<Event> {
    match event {
        event if !is_typing => Some(event),
        Event::Undo => Some(Event::UndoTyping),
        _ => None,
    }
}

/// Keeps shortcuts out of the fields below it: iced's fields would take the letter of Cmd+Z or Cmd+S as typed. They
/// keep their own shortcuts, for the clipboard and for selecting everything.
#[derive(Debug, Clone, Copy)]
pub struct ShortcutFilter;

impl<Message> shader::Program<Message> for ShortcutFilter {
    type State = ();
    type Primitive = Unseen;

    fn update(
        &self,
        _state: &mut (),
        event: &iced::Event,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let iced::Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            ..
        }) = event
        else {
            return None;
        };
        // Only keys with letters, digits and signs give one.
        let letter = key.to_latin(*physical_key)?;
        let is_shortcut = modifiers.contains(Modifiers::COMMAND);
        (is_shortcut && !matches!(letter, 'a' | 'c' | 'v' | 'x')).then(Action::capture)
    }

    fn draw(&self, _state: &(), _cursor: mouse::Cursor, _bounds: Rectangle) -> Unseen {
        Unseen
    }
}

#[cfg(test)]
mod tests {
    use iced::event::Status;
    use iced::keyboard::Key;
    use iced::keyboard::key::{Code, Named, Physical};
    use iced::widget::shader::Program;

    use super::*;

    #[test]
    fn test_meant_never_changes_the_chain_while_typing() {
        for event in [Event::Undo, Event::Redo, Event::Deleted, Event::EditRemoved] {
            assert!(meant(event, false).is_some());
        }
        assert!(matches!(meant(Event::Undo, true), Some(Event::UndoTyping)));
        assert!(meant(Event::Redo, true).is_none());
        assert!(meant(Event::EditRemoved, true).is_none());
        assert!(meant(Event::Deleted, true).is_none());
    }

    #[test]
    fn test_shortcut_filter_leaves_typing_and_the_clipboard_alone() {
        let is_kept_out = |key: Key, code, modifiers| {
            let event = iced::Event::Keyboard(keyboard::Event::KeyPressed {
                modified_key: key.clone(),
                key,
                physical_key: Physical::Code(code),
                location: keyboard::Location::Standard,
                modifiers,
                text: None,
                repeat: false,
            });
            let cursor = mouse::Cursor::Unavailable;
            let action: Option<Action<()>> =
                ShortcutFilter.update(&mut (), &event, Rectangle::default(), cursor);
            action.is_some_and(|action| action.into_inner().2 == Status::Captured)
        };
        let letter = |letter: &str| Key::Character(letter.into());
        let (command, shift) = (Modifiers::COMMAND, Modifiers::SHIFT);
        for (key, code, modifiers, expected) in [
            (letter("z"), Code::KeyZ, command, true),
            (letter("z"), Code::KeyZ, command | shift, true),
            (letter("s"), Code::KeyS, command, true),
            // The same key with a Cyrillic layout.
            (letter("я"), Code::KeyZ, command, true),
            // Those for zooming, some of which could be part of a number.
            (letter("0"), Code::Digit0, command, true),
            (letter("1"), Code::Digit1, command, true),
            (letter("-"), Code::Minus, command, true),
            (letter("+"), Code::Equal, command | shift, true),
            (letter("z"), Code::KeyZ, Modifiers::empty(), false),
            (letter("1"), Code::Digit1, Modifiers::empty(), false),
            (letter("v"), Code::KeyV, command, false),
            (
                Key::Named(Named::Backspace),
                Code::Backspace,
                command,
                false,
            ),
            (
                Key::Named(Named::ArrowLeft),
                Code::ArrowLeft,
                command,
                false,
            ),
        ] {
            assert_eq!(is_kept_out(key, code, modifiers), expected, "{code:?}");
        }
    }
}
