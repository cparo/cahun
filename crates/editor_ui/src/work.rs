//! Work that takes too long for the window's thread, each piece on a thread of its own.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use editor_core::Abandoned;
use editor_core::color::fit_to_srgb;
use editor_core::develop::SensorStage;
use editor_core::edit::EditChain;
use editor_core::image::{Image, LinearSrgb};
use editor_core::sensor::SensorValues;
use editor_core::workers::Workers;
use iced::Task;
use iced::futures::channel::oneshot;

use crate::files::Files;
use crate::picture::Picture;
use crate::state::{Event, Finished, PhotoId};

/// Reads and checks the file at `path`.
pub fn read(id: PhotoId, path: PathBuf, files: &Arc<dyn Files>) -> Task<Event> {
    let files = Arc::clone(files);
    in_background(move || files.read_photo(&path))
        .map(move |read| Event::Read(id, read.unwrap_or_else(failed).map(Arc::new)))
}

/// Develops a photo with its starting chain.
pub fn develop(id: PhotoId, sensor: Arc<SensorValues>) -> Task<Event> {
    in_background(move || finish(&sensor).map_err(|error| error.to_string()))
        .map(move |finished| Event::Developed(id, finished.unwrap_or_else(failed)))
}

/// Reduces a photo to this width and height.
pub fn reduce(id: PhotoId, image: Arc<Image<LinearSrgb>>, size: (u32, u32)) -> Task<Event> {
    in_background(move || Picture::new(&image, size, &Workers::all()))
        .map(move |picture| Event::Reduced(id, picture.and_then(Result::ok).map(Arc::new)))
}

/// What the user reads when Cahun itself failed.
fn failed<T>() -> Result<T, String> {
    Err("something went wrong in Cahun".to_owned())
}

/// Runs this on a thread of its own. Gives `None` if it fails in a way that nobody foresaw.
fn in_background<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Task<Option<T>> {
    Task::perform(on_thread(work), Result::ok)
}

/// Runs this on a new thread, and receives what it gives. If the thread cannot start or panics, the sender is
/// dropped and the receiver gives an error.
fn on_thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> oneshot::Receiver<T> {
    let (sender, receiver) = oneshot::channel();
    let _ = thread::Builder::new().spawn(move || sender.send(work()));
    receiver
}

/// Develops a photo with its starting chain, in the colors that an export would have.
fn finish(sensor: &SensorValues) -> Result<Finished, Abandoned> {
    let workers = Workers::all();
    let developed = editor_core::develop::develop(sensor, &SensorStage::default(), &workers)?;
    let chain = EditChain::starting(sensor.calibration().highlight_room);
    let edited = chain.apply(developed.image, &workers)?;
    Ok(Finished {
        image: Arc::new(fit_to_srgb(edited, &workers)?),
        warnings: developed.warnings.iter().map(ToString::to_string).collect(),
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use iced::futures::executor::block_on;

    use super::*;
    use crate::state::tests::sensor;

    #[test]
    fn test_finish_gives_the_colors_of_an_export_and_its_warnings() -> Result<(), Box<dyn Error>> {
        let sensor = sensor()?;
        let finished = finish(&sensor)?;
        let workers = Workers::all();
        let developed = editor_core::develop::develop(&sensor, &SensorStage::default(), &workers)?;
        let chain = EditChain::starting(sensor.calibration().highlight_room);
        let edited = chain.apply(developed.image, &workers)?;
        assert_eq!(*finished.image, fit_to_srgb(edited, &workers)?);
        assert_eq!(finished.warnings.len(), 1, "{:?}", finished.warnings);
        Ok(())
    }

    #[test]
    fn test_on_thread_survives_a_panic() {
        assert_eq!(block_on(on_thread(|| 7)).ok(), Some(7));
        let panicked = on_thread(|| panic!("this message belongs to a test that passes"));
        assert!(block_on(panicked).is_err());
    }
}
