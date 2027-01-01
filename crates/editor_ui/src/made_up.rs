//! TEMPORARY, for #112: a made-up task that begins with the window and ends 5 seconds after the program is first
//! asked to quit, to prove that quitting waits for it. To be removed before merging.
//!
//! In a bundle, `seconds.txt` beside the bundle can hold another number, and `quit-log.txt` beside it gets what
//! happened. Outside one, standard error gets it.

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iced::Task;
use iced::futures::channel::oneshot;

use crate::app::Message;
use crate::state::Event;

static HAS_BEGUN_TO_END: AtomicBool = AtomicBool::new(false);

/// The folder that holds the bundle, if the program runs in one.
fn folder() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?;
    let bundle = program.ancestors().nth(3)?;
    let is_bundle = bundle.extension().is_some_and(|name| name == "app");
    is_bundle.then(|| bundle.parent().map(PathBuf::from))?
}

/// Writes down that this happened now.
pub fn log(what: &str) {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |time| time.as_secs_f64());
    let line = format!("{seconds:.3} [{}] {what}\n", std::process::id());
    eprint!("{line}");
    let Some(folder) = folder() else { return };
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join("quit-log.txt"));
    if let Ok(mut file) = file {
        let _ = file.write_all(line.as_bytes());
        let _ = file.sync_all();
    }
}

/// Begins the task.
pub fn start() -> Task<Message> {
    log("started, with a made-up task pending");
    Task::done(Message::State(Event::WorkBegan))
}

/// Lets the task end a while after the program is first asked to quit.
pub fn after(event: &Event) -> Task<Message> {
    match event {
        Event::QuitAsked => log("macOS asked to quit"),
        Event::CloseWindow => log("the window was asked to close"),
        _ => return Task::none(),
    }
    if HAS_BEGUN_TO_END.swap(true, Ordering::Relaxed) {
        return Task::none();
    }
    let seconds = folder()
        .and_then(|folder| std::fs::read_to_string(folder.join("seconds.txt")).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(5_u32);
    let (sender, receiver) = oneshot::channel();
    thread::spawn(move || {
        for left in (1..=seconds).rev() {
            log(&format!("the task needs {left} s more"));
            thread::sleep(Duration::from_secs(1));
        }
        log("the task ended");
        sender.send(())
    });
    Task::perform(receiver, |_| Message::State(Event::WorkEnded))
}
