//! Connects the window's state to iced, which runs the window.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use iced::event::Status;
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{self, Key, Modifiers};
use iced::{Element, Size, Subscription, Task, Theme, window};

use crate::error::WindowError;
use crate::files::Files;
use crate::snapshot_view;
use crate::state::{Action, Event, State};
use crate::strip_view;
use crate::system::{Request, Requests, System};
use crate::typing::{is_typing, meant};
use crate::view::view;
use crate::work;
use crate::zoom::Level;

/// Something for the window to act on.
#[derive(Debug, Clone)]
pub enum Message {
    /// The window appeared.
    Appeared(window::Id),
    /// Something that changes the state.
    State(Event),
    /// A shortcut that means something else, or nothing, while the user types in a field.
    Shortcut(Event),
}

/// The running window.
struct App {
    state: State,
    files: Arc<dyn Files>,
    system: Arc<dyn System>,
}

/// Shows the window until the user closes it, with the photo in the file `photo` if there is one.
///
/// # Errors
///
/// When the system or the graphics processor cannot show a window.
pub fn run(
    files: impl Files,
    system: impl System,
    photo: Option<PathBuf>,
) -> Result<(), WindowError> {
    let files: Arc<dyn Files> = Arc::new(files);
    let system: Arc<dyn System> = Arc::new(system);
    let (requests, received) = Requests::new();
    system.connect(requests);
    // iced starts the window once, but takes a function that it could call again.
    let received = Mutex::new(Some(received));
    let start = move || {
        let mut app = App {
            state: State::new(),
            files: Arc::clone(&files),
            system: Arc::clone(&system),
        };
        let received = received
            .lock()
            .ok()
            .and_then(|mut received| received.take());
        let requests = received.map_or_else(Task::none, |received| Task::run(received, asked));
        let task = match photo.clone() {
            Some(path) => app.update(Message::State(Event::Opened(path))),
            None => Task::none(),
        };
        (app, Task::batch([requests, task]))
    };
    iced::application(start, App::update, App::view)
        .title(|app: &App| match app.state.photo_name() {
            Some(name) => format!("{name} - Cahun"),
            None => "Cahun".to_owned(),
        })
        .theme(|_: &App| Theme::Dark)
        .subscription(|_: &App| events())
        .window_size(Size::new(1200.0, 800.0))
        // The window closes only once nothing is pending.
        .exit_on_close_request(false)
        .run()
        .map_err(|error| WindowError::Unavailable(error.to_string()))
}

impl App {
    /// What the window looks like now.
    fn view(&self) -> Element<'_, Message> {
        view(&self.state)
    }

    /// Acts on a message, and gives what is still to do.
    fn update(&mut self, message: Message) -> Task<Message> {
        let event = match message {
            Message::Appeared(id) => {
                return window::scale_factor(id).map(|scale| Message::State(Event::Scale(scale)));
            }
            Message::Shortcut(event) => {
                return is_typing().then(move |is_typing| {
                    let meant = meant(event.clone(), is_typing);
                    meant.map_or_else(Task::none, |event| Task::done(Message::State(event)))
                });
            }
            Message::State(event) => event,
        };
        let next = self.state.handle(event);
        let due = self.state.due(Instant::now());
        Task::batch(next.into_iter().chain(due).map(|action| self.act(action)))
    }

    /// Does what the state asks for, without waiting for it.
    fn act(&self, action: Action) -> Task<Message> {
        let task = match action {
            Action::ChooseFile => Task::perform(self.files.choose_photo(), Event::Chosen),
            Action::ChoosePlace(id, suggested) => {
                let chosen = move |place| Event::PlaceChosen(id, place);
                Task::perform(self.files.choose_place(&suggested), chosen)
            }
            Action::Read(id, path) => work::read(id, path, &self.files),
            Action::ReadStartingPreset(id, last) => work::starting_preset(id, last, &self.files),
            Action::ChoosePreset(id, is_in_folder) => {
                let chosen = move |path| Event::PresetChosen(id, path);
                Task::perform(self.files.choose_preset(is_in_folder), chosen)
            }
            Action::ReadPreset(id, path) => work::preset(id, path, &self.files),
            Action::ChoosePresetPlace(id, project) => {
                let chosen = move |place| Event::PresetPlaceChosen(id, place);
                Task::perform(self.files.choose_preset_place(&project), chosen)
            }
            Action::SavePreset(project, preset) => work::save_preset(project, preset),
            Action::ListPresets => work::presets(&self.files),
            Action::RememberPreset(preset) => work::remember(preset, &self.files),
            Action::ShowPresetsFolder => work::show_presets_folder(&self.files),
            Action::Develop(id, work) => work::develop(id, work),
            Action::MakeQuick(id, ticket, work) => work::quick(id, ticket, work),
            Action::MakeExact(id, ticket, work, switch) => work::exact(id, ticket, work, &switch),
            Action::Reduce(id, ticket, work, switch) => work::reduce(id, ticket, work, &switch),
            Action::MakeLeft(id, ticket, work, switch) => work::left(id, ticket, work, &switch),
            Action::Start(id, raw, state, place) => work::start(id, raw, state, place),
            Action::Save(id, save) => work::save(id, save),
            Action::ChooseExport(id, photo, format) => {
                let chosen = move |place| Event::ExportPlaceChosen(id, place);
                Task::perform(self.files.choose_export(&photo, format), chosen)
            }
            Action::Export(id, photo, export) => work::export(id, photo, export),
            Action::TellTime(id) => work::local_time(id, &self.files),
            Action::TypeSnapshotName => return snapshot_view::type_name(),
            Action::ScrollSnapshots(place) => return snapshot_view::scroll_to(place),
            Action::ReadSnapshot(id, project, wanted) => {
                work::read_snapshot(id, project, wanted, &self.files)
            }
            Action::ScrollStrip(place) => return strip_view::scroll_to(place),
            Action::Quit => return iced::exit(),
            Action::AnswerQuit(may_quit) => {
                self.system.answer_quit(may_quit);
                return Task::none();
            }
        };
        task.map(Message::State)
    }
}

/// What the system asks, for the window to act on.
fn asked(request: Request) -> Message {
    Message::State(match request {
        Request::Open(files) => Event::OpenedTogether(files),
        Request::Quit => Event::QuitAsked,
    })
}

/// The system's events that the window acts on.
fn events() -> Subscription<Message> {
    iced::event::listen_with(|event, status, id| {
        let event = match event {
            iced::Event::Window(event) => match event {
                window::Event::Opened { .. } => return Some(Message::Appeared(id)),
                window::Event::Rescaled(scale) => Event::Scale(scale),
                window::Event::CloseRequested => Event::CloseWindow,
                window::Event::FileHovered(_) => Event::Hovered,
                window::Event::FileDropped(path) => Event::Dropped(path),
                _ => return None,
            },
            iced::Event::Keyboard(event) => match edit_shortcut(&event) {
                // A field that takes the key for itself keeps it.
                Some(event) => {
                    let is_free = status == Status::Ignored || !matches!(event, Event::Deleted);
                    return is_free.then_some(Message::Shortcut(event));
                }
                None => shortcut(&event)?,
            },
            _ => return None,
        };
        Some(Message::State(event))
    })
}

/// What a key does, if anything, when it is pressed or released. A key that is held down acts once.
fn shortcut(event: &keyboard::Event) -> Option<Event> {
    // iced's sliders also follow these keys, and the wheel while Control is held, but do not say when that ends.
    if let keyboard::Event::KeyReleased {
        key: Key::Named(Named::ArrowUp | Named::ArrowDown | Named::Control),
        ..
    } = event
    {
        return Some(Event::AdjustmentFinished);
    }
    let keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        repeat: false,
        ..
    } = event
    else {
        return None;
    };
    if *key == Key::Named(Named::Escape) && modifiers.is_empty() {
        return Some(Event::Escaped);
    }
    let sign = key.to_latin(*physical_key)?;
    if sign == 's' && *modifiers == Modifiers::COMMAND | Modifiers::SHIFT {
        return Some(Event::SaveAsAsked);
    }
    // On many keyboards, plus needs Shift. Without it, the key gives an equals sign.
    let is_shifted_plus = sign == '+' && *modifiers == Modifiers::COMMAND | Modifiers::SHIFT;
    if *modifiers != Modifiers::COMMAND && !is_shifted_plus {
        return None;
    }
    match (sign, *physical_key) {
        ('o', _) => Some(Event::ChooseFile),
        ('e', _) => Some(Event::ExportAsked),
        ('s', _) => Some(Event::Save),
        ('w', _) => Some(Event::Close),
        ('+' | '=', _) => Some(Event::ZoomStepped(true)),
        ('-', _) => Some(Event::ZoomStepped(false)),
        // On some keyboards, such as French ones, digits need Shift. Their keys count all the same.
        ('0', _) | (_, Physical::Code(Code::Digit0)) => Some(Event::ZoomedTo(Level::Fit)),
        ('1', _) | (_, Physical::Code(Code::Digit1)) => Some(Event::ZoomedTo(Level::Full)),
        _ => None,
    }
}

/// What a key does to the chain, if anything, when it is pressed. In a field it does something else or nothing. A key
/// that is held down acts once.
fn edit_shortcut(event: &keyboard::Event) -> Option<Event> {
    let keyboard::Event::KeyPressed {
        key,
        physical_key,
        modifiers,
        repeat: false,
        ..
    } = event
    else {
        return None;
    };
    // The key that Macs call Delete is the one that others call Backspace.
    if let Key::Named(Named::Backspace | Named::Delete) = key {
        return modifiers.is_empty().then_some(Event::Deleted);
    }
    if key.to_latin(*physical_key)? != 'z' {
        return None;
    }
    match *modifiers {
        Modifiers::COMMAND => Some(Event::Undo),
        modifiers if modifiers == Modifiers::COMMAND | Modifiers::SHIFT => Some(Event::Redo),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key pressed with these modifiers.
    fn press(key: Key, code: Code, modifiers: Modifiers, repeat: bool) -> keyboard::Event {
        keyboard::Event::KeyPressed {
            modified_key: key.clone(),
            key,
            physical_key: Physical::Code(code),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat,
        }
    }

    #[test]
    fn test_shortcut_finds_each_command() {
        let letter = |text: &str, code, modifiers| {
            shortcut(&press(Key::Character(text.into()), code, modifiers, false))
        };
        let command = Modifiers::COMMAND;
        assert!(matches!(
            letter("o", Code::KeyO, command),
            Some(Event::ChooseFile)
        ));
        assert!(matches!(
            letter("w", Code::KeyW, command),
            Some(Event::Close)
        ));
        assert!(matches!(
            letter("s", Code::KeyS, command),
            Some(Event::Save)
        ));
        assert!(matches!(
            letter("e", Code::KeyE, command),
            Some(Event::ExportAsked)
        ));
        assert!(matches!(
            letter("s", Code::KeyS, command | Modifiers::SHIFT),
            Some(Event::SaveAsAsked)
        ));
        assert!(letter("s", Code::KeyS, Modifiers::SHIFT).is_none());
        // The same key with a Cyrillic layout.
        assert!(matches!(
            letter("щ", Code::KeyO, command),
            Some(Event::ChooseFile)
        ));
        assert!(letter("o", Code::KeyO, Modifiers::empty()).is_none());
        assert!(letter("o", Code::KeyO, command | Modifiers::SHIFT).is_none());
        let escape = press(
            Key::Named(Named::Escape),
            Code::Escape,
            Modifiers::empty(),
            false,
        );
        assert!(matches!(shortcut(&escape), Some(Event::Escaped)));
    }

    #[test]
    fn test_shortcut_finishes_what_keys_did_to_a_slider() {
        let release = |key, code| {
            shortcut(&keyboard::Event::KeyReleased {
                key: Key::Named(key),
                modified_key: Key::Named(key),
                physical_key: Physical::Code(code),
                location: keyboard::Location::Standard,
                modifiers: Modifiers::empty(),
            })
        };
        for (key, code) in [
            (Named::ArrowUp, Code::ArrowUp),
            (Named::ArrowDown, Code::ArrowDown),
            (Named::Control, Code::ControlLeft),
        ] {
            assert!(matches!(
                release(key, code),
                Some(Event::AdjustmentFinished)
            ));
        }
        assert!(release(Named::ArrowLeft, Code::ArrowLeft).is_none());
    }

    #[test]
    fn test_edit_shortcut_finds_undo_redo_and_delete() {
        let (command, shift) = (Modifiers::COMMAND, Modifiers::SHIFT);
        let z = |modifiers, repeat| {
            let key = Key::Character("z".into());
            edit_shortcut(&press(key, Code::KeyZ, modifiers, repeat))
        };
        assert!(matches!(z(command, false), Some(Event::Undo)));
        assert!(matches!(z(command | shift, false), Some(Event::Redo)));
        assert!(z(command, true).is_none());
        assert!(z(Modifiers::empty(), false).is_none());
        assert!(z(command | Modifiers::ALT, false).is_none());
        for (key, code) in [
            (Named::Backspace, Code::Backspace),
            (Named::Delete, Code::Delete),
        ] {
            let delete =
                |modifiers, repeat| edit_shortcut(&press(Key::Named(key), code, modifiers, repeat));
            assert!(matches!(
                delete(Modifiers::empty(), false),
                Some(Event::Deleted)
            ));
            assert!(delete(command, false).is_none());
            assert!(delete(Modifiers::empty(), true).is_none());
        }
    }

    #[test]
    fn test_shortcut_zooms() {
        let (command, shift) = (Modifiers::COMMAND, Modifiers::SHIFT);
        let sign = |text: &str, code, modifiers| {
            shortcut(&press(Key::Character(text.into()), code, modifiers, false))
        };
        for (text, code) in [
            ("0", Code::Digit0),
            ("0", Code::Numpad0),
            ("à", Code::Digit0),
        ] {
            let event = sign(text, code, command);
            assert!(matches!(event, Some(Event::ZoomedTo(Level::Fit))), "{text}");
        }
        for (text, code) in [("1", Code::Digit1), ("&", Code::Digit1)] {
            let event = sign(text, code, command);
            assert!(
                matches!(event, Some(Event::ZoomedTo(Level::Full))),
                "{text}"
            );
        }
        // American keyboards without and with Shift, a German one, and the number pad.
        for (text, code, modifiers) in [
            ("=", Code::Equal, command),
            ("+", Code::Equal, command | shift),
            ("+", Code::BracketRight, command),
            ("+", Code::NumpadAdd, command),
        ] {
            let event = sign(text, code, modifiers);
            assert!(matches!(event, Some(Event::ZoomStepped(true))), "{text}");
        }
        let minus = sign("-", Code::Minus, command);
        assert!(matches!(minus, Some(Event::ZoomStepped(false))));
        for (text, code) in [("0", Code::Digit0), ("+", Code::Equal), ("-", Code::Minus)] {
            assert!(sign(text, code, Modifiers::empty()).is_none());
            assert!(sign(text, code, command | Modifiers::ALT).is_none());
        }
    }

    #[test]
    fn test_shortcut_ignores_a_key_held_down() {
        let held = press(
            Key::Character("w".into()),
            Code::KeyW,
            Modifiers::COMMAND,
            true,
        );
        assert!(shortcut(&held).is_none());
    }
}
