//! Work that takes too long for the window's thread, each piece on a thread of its own.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use editor_core::Abandoned;
use editor_core::color::fit_to_srgb;
use editor_core::edit::EditChain;
use editor_core::image::{Image, LinearSrgb, Oklab};
use editor_core::sensor::SensorValues;
use editor_core::state::State;
use editor_core::workers::{AbandonSwitch, Workers};
use iced::Task;
use iced::futures::channel::oneshot;

use crate::editing::Save;
use crate::files::{Files, RawPhoto, SaveError, StartError};
use crate::picture::Picture;
use crate::state::{Event, Finished, PhotoId};

/// Reads and checks the file at `path`.
pub fn read(id: PhotoId, path: PathBuf, files: &Arc<dyn Files>) -> Task<Event> {
    let files = Arc::clone(files);
    in_background(move || files.read_photo(&path))
        .map(move |read| Event::Read(id, read.unwrap_or_else(failed)))
}

/// Develops a photo with this state.
pub fn develop(id: PhotoId, sensor: Arc<SensorValues>, state: State) -> Task<Event> {
    in_background(move || finish(&sensor, &state).map_err(|error| error.to_string()))
        .map(move |finished| Event::Developed(id, finished.unwrap_or_else(failed)))
}

/// Applies edits to the sensor stage's image, unless `switch` abandons that.
pub fn render(
    id: PhotoId,
    revision: u64,
    stage: Arc<Image<Oklab>>,
    chain: EditChain,
    switch: &AbandonSwitch,
) -> Task<Event> {
    let workers = Workers::all().abandoned_by(switch);
    let work = move || apply(&stage, &chain, &workers).map_err(|error| error.to_string());
    in_background(work)
        .map(move |image| Event::Rendered(id, revision, image.unwrap_or_else(failed)))
}

/// Starts a project for a raw file, at `place` if there is one.
pub fn start(
    id: PhotoId,
    raw: Arc<dyn RawPhoto>,
    state: State,
    place: Option<PathBuf>,
) -> Task<Event> {
    in_background(move || raw.start_project(&state, place.as_deref())).map(move |project| {
        let failed = || Err(StartError::Other(FAILED.to_owned()));
        Event::Started(id, project.unwrap_or_else(failed))
    })
}

/// Saves a project.
pub fn save(id: PhotoId, save: Save) -> Task<Event> {
    let work = move || {
        let Save {
            project,
            state,
            may_replace,
            place,
        } = save;
        let elsewhere = |place: &Path| {
            let project = project.save_elsewhere(place, &state);
            project.map(Some).map_err(SaveError::Failed)
        };
        match &place {
            Some(place) => elsewhere(place),
            None => project.save(&state, may_replace).map(|()| None),
        }
    };
    in_background(work).map(move |result| {
        let failed = || Err(SaveError::Failed(FAILED.to_owned()));
        Event::Saved(id, result.unwrap_or_else(failed))
    })
}

/// Reduces a photo to this width and height.
pub fn reduce(id: PhotoId, image: Arc<Image<LinearSrgb>>, size: (u32, u32)) -> Task<Event> {
    in_background(move || Picture::new(&image, size, &Workers::all()))
        .map(move |picture| Event::Reduced(id, picture.and_then(Result::ok).map(Arc::new)))
}

/// What the user reads when Cahun itself failed.
const FAILED: &str = "something went wrong in Cahun";

/// The same as an error.
fn failed<T>() -> Result<T, String> {
    Err(FAILED.to_owned())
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

/// Applies edits to the sensor stage's image, in the colors that an export would have.
fn apply(
    stage: &Image<Oklab>,
    chain: &EditChain,
    workers: &Workers,
) -> Result<Arc<Image<LinearSrgb>>, Abandoned> {
    let edited = chain.apply(stage.clone(), workers)?;
    fit_to_srgb(edited, workers).map(Arc::new)
}

/// Develops a photo with this state.
fn finish(sensor: &SensorValues, state: &State) -> Result<Finished, Abandoned> {
    let workers = Workers::all();
    let developed = editor_core::develop::develop(sensor, &state.sensor_stage, &workers)?;
    let stage = Arc::new(developed.image);
    Ok(Finished {
        image: apply(&stage, &state.chain, &workers)?,
        stage,
        warnings: developed.warnings.iter().map(ToString::to_string).collect(),
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use iced::futures::executor::block_on;

    use editor_core::develop::SensorStage;

    use super::*;
    use crate::editing::Editing;
    use crate::editing::tests::NoProject;
    use crate::state::tests::sensor;

    #[test]
    fn test_finish_gives_the_colors_of_an_export_and_its_warnings() -> Result<(), Box<dyn Error>> {
        let sensor = sensor()?;
        let room = sensor.calibration().highlight_room;
        let finished = finish(&sensor, &State::starting(room))?;
        let workers = Workers::all();
        let developed = editor_core::develop::develop(&sensor, &SensorStage::default(), &workers)?;
        let chain = EditChain::starting(sensor.calibration().highlight_room);
        let edited = chain.apply(developed.image, &workers)?;
        assert_eq!(*finished.image, fit_to_srgb(edited, &workers)?);
        assert_eq!(finished.warnings.len(), 1, "{:?}", finished.warnings);
        Ok(())
    }

    #[test]
    fn test_apply_to_the_kept_image_gives_the_same_as_developing_again()
    -> Result<(), Box<dyn Error>> {
        let sensor = sensor()?;
        let state = State::starting(0.72);
        let kept = finish(&sensor, &state)?.stage;
        let mut editing = Editing::new(Arc::new(NoProject("")), state);
        editing.move_exposure(-4.0);
        editing.finish();
        let changed = editing.finished();
        let drawn = apply(&kept, &changed.chain, &Workers::all())?;
        assert_eq!(drawn, finish(&sensor, changed)?.image);
        let switch = AbandonSwitch::default();
        switch.abandon();
        let workers = Workers::all().abandoned_by(&switch);
        assert!(apply(&kept, &changed.chain, &workers).is_err());
        Ok(())
    }

    #[test]
    fn test_on_thread_survives_a_panic() {
        assert_eq!(block_on(on_thread(|| 7)).ok(), Some(7));
        let panicked = on_thread(|| panic!("this message belongs to a test that passes"));
        assert!(block_on(panicked).is_err());
    }
}
