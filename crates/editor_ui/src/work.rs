//! Work that takes too long for the window's thread, each piece on a thread of its own.

use std::path::Path;
use std::sync::Arc;
use std::thread;

use editor_core::color::fit_to_srgb;
use editor_core::develop::{SensorStage, develop};
use editor_core::edit::EditChain;
use editor_core::sensor::SensorValues;
use iced::Task;
use iced::futures::channel::oneshot;

use crate::files::Files;
use crate::picture::Picture;
use crate::state::{Event, Finished, Work};

/// What the user reads when Cahun itself failed.
const FAILED: &str = "something went wrong in Cahun";

/// Starts this work. The task gives the event that it leads to.
pub fn start(work: Work, files: &Arc<dyn Files>) -> Task<Event> {
    match work {
        Work::Read(id, path) => {
            let files = Arc::clone(files);
            in_background(move || read(files.as_ref(), &path))
                .map(move |read| Event::Read(id, read.unwrap_or_else(|| Err(FAILED.to_owned()))))
        }
        Work::Develop(id, sensor) => in_background(move || finish(&sensor))
            .map(move |finished| Event::Developed(id, finished.ok_or_else(|| FAILED.to_owned()))),
        Work::Reduce(id, image, size) => {
            in_background(move || Arc::new(Picture::new(&image, size)))
                .map(move |picture| Event::Reduced(id, picture))
        }
    }
}

/// Runs this on a thread of its own. Gives `None` if it fails in a way that nobody foresaw.
fn in_background<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Task<Option<T>> {
    let (sender, receiver) = oneshot::channel();
    // If the thread cannot start, or ends early, the sender is dropped and the receiver learns of it.
    let _ = thread::Builder::new().spawn(move || sender.send(work()));
    Task::perform(receiver, Result::ok)
}

/// Reads the photo at `path`.
fn read(files: &dyn Files, path: &Path) -> Result<Arc<SensorValues>, String> {
    files.read_photo(path).map(Arc::new)
}

/// Develops a photo with its starting chain, in the colors that an export would have.
fn finish(sensor: &SensorValues) -> Finished {
    let developed = develop(sensor, &SensorStage::default());
    let chain = EditChain::starting(sensor.calibration().highlight_room);
    Finished {
        image: Arc::new(fit_to_srgb(chain.apply(developed.image))),
        warnings: developed.warnings.iter().map(ToString::to_string).collect(),
    }
}
