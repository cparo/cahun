//! What the operating system asks of the window, and the window's answers.

use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};

/// Something that the system asks of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// May the program quit? [`System::agree_to_quit`] is the answer.
    Quit,
}

/// Passes what the system asks on to the window. What is asked before the window is ready waits for it.
#[derive(Debug, Clone)]
pub struct Requests(UnboundedSender<Request>);

impl Requests {
    /// A way to ask the window, and what it receives.
    pub(crate) fn new() -> (Self, UnboundedReceiver<Request>) {
        let (sender, receiver) = unbounded();
        (Self(sender), receiver)
    }

    /// Asks the window whether the program may quit. Gives whether there still is a window to answer.
    pub fn quit(&self) -> bool {
        self.0.unbounded_send(Request::Quit).is_ok()
    }
}

/// How the window reaches the operating system it runs on. Both functions are called on the window's thread.
pub trait System: Send + Sync + 'static {
    /// From now on, pass what the system asks to `requests`. Called once, before the window appears.
    fn connect(&self, requests: Requests);

    /// Let the system end the program, after it asked with [`Requests::quit`].
    fn agree_to_quit(&self);
}
