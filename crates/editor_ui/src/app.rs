//! Connects the window's state to iced, which runs the window.

use std::path::PathBuf;
use std::sync::Arc;

use iced::{Element, Size, Subscription, Task, Theme, window};

use crate::error::WindowError;
use crate::files::Files;
use crate::state::{Event, State};
use crate::view::view;
use crate::work;

/// Something for the window to act on.
#[derive(Debug, Clone)]
pub enum Message {
    /// The user wants to choose a file.
    Open,
    /// The system's dialog was closed without choosing one.
    NothingChosen,
    /// The window appeared.
    Appeared(window::Id),
    /// Something that changes the state.
    State(Event),
}

/// The running window.
struct App {
    state: State,
    files: Arc<dyn Files>,
}

/// Shows the window until the user closes it, with the photo in the file `photo` if there is one.
///
/// # Errors
///
/// When the system or the graphics processor cannot show a window.
pub fn run(files: impl Files, photo: Option<PathBuf>) -> Result<(), WindowError> {
    let files: Arc<dyn Files> = Arc::new(files);
    let start = move || {
        let mut app = App {
            state: State::new(),
            files: Arc::clone(&files),
        };
        let task = match photo.clone() {
            Some(path) => app.update(Message::State(Event::Chosen(path))),
            None => Task::none(),
        };
        (app, task)
    };
    iced::application(start, App::update, App::view)
        .title(|app: &App| match app.state.photo_name() {
            Some(name) => format!("{name} - Cahun"),
            None => "Cahun".to_owned(),
        })
        .theme(|_: &App| Theme::Dark)
        .subscription(|_: &App| events())
        .window_size(Size::new(1200.0, 800.0))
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
        match message {
            Message::Open => Task::perform(self.files.choose_photo(), |chosen| match chosen {
                Some(path) => Message::State(Event::Chosen(path)),
                None => Message::NothingChosen,
            }),
            Message::NothingChosen => Task::none(),
            Message::Appeared(id) => {
                window::scale_factor(id).map(|scale| Message::State(Event::Scale(scale)))
            }
            Message::State(event) => match self.state.handle(event) {
                Some(work) => work::start(work, &self.files).map(Message::State),
                None => Task::none(),
            },
        }
    }
}

/// The system's events that the window acts on.
fn events() -> Subscription<Message> {
    iced::event::listen_with(|event, _, id| match event {
        iced::Event::Window(window::Event::Opened { .. }) => Some(Message::Appeared(id)),
        iced::Event::Window(window::Event::Rescaled(scale)) => {
            Some(Message::State(Event::Scale(scale)))
        }
        iced::Event::Window(window::Event::FileDropped(path)) => {
            Some(Message::State(Event::Chosen(path)))
        }
        _ => None,
    })
}
