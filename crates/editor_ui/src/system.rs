//! What the operating system asks of the window, and the window's answers.

use std::path::PathBuf;

use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};

/// Something that the system asks of the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Open these files, which the user chose together outside the program. Their paths are untrusted.
    Open(Vec<PathBuf>),
    /// May the program quit? [`System::answer_quit`] is the answer.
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

    /// Asks the window to open these files, as if they had been dropped on it together.
    pub fn open(&self, files: Vec<PathBuf>) {
        // Without a window, the program is about to end.
        let _ = self.0.unbounded_send(Request::Open(files));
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

    /// Tell the system whether it may end the program, after it asked with [`Requests::quit`].
    fn answer_quit(&self, may_quit: bool);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_requests_wait_for_the_window_in_order() {
        let (requests, mut received) = Requests::new();
        requests.open(vec!["a.raf".into(), "b.raf".into()]);
        assert!(requests.quit());
        let first = Request::Open(vec!["a.raf".into(), "b.raf".into()]);
        assert_eq!(received.try_recv().ok(), Some(first));
        assert_eq!(received.try_recv().ok(), Some(Request::Quit));
    }

    #[test]
    fn test_quit_says_when_no_window_is_left() {
        let (requests, received) = Requests::new();
        drop(received);
        requests.open(vec!["a.raf".into()]);
        assert!(!requests.quit());
    }
}
