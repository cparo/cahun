//! Work that takes too long for the window's thread, each piece on a thread of its own.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use editor_core::snapshot::LocalTime;
use editor_core::state::State;
use editor_core::workers::{AbandonSwitch, Workers};
use iced::Task;
use iced::futures::channel::oneshot;

use crate::editing::Save;
use crate::files::{
    ChosenPlace, Export, Files, NewPreset, OpenPhoto, PresetProblem, PresetSaveError, Project,
    RawPhoto, SaveError, StartError, WantedSnapshot,
};
use crate::presets::StartingPreset;
use crate::previews::Ticket;
use crate::rendering::{ExactWork, Finished, LeftWork, QuickWork, ReduceWork};
use crate::state::{Event, PhotoId, SnapshotEvent};

/// Reads and checks the file at `path`.
pub fn read(id: PhotoId, path: PathBuf, files: &Arc<dyn Files>) -> Task<Event> {
    let files = Arc::clone(files);
    in_background(move || files.read_photo(&path))
        .map(move |read| Event::Read(id, read.unwrap_or_else(failed)))
}

/// Reads the preset that a raw file opens with: the last one used, which is `last` if that is known already.
pub fn starting_preset(
    id: PhotoId,
    last: Option<Option<PathBuf>>,
    files: &Arc<dyn Files>,
) -> Task<Event> {
    let files = Arc::clone(files);
    let work = move || {
        let last = last.map_or_else(|| files.last_preset(), Ok);
        let preset = last.clone().ok().flatten();
        let preset = preset.map(|path| files.read_preset(&path));
        StartingPreset { last, preset }
    };
    in_background(work).map(move |starting| {
        let failed = || StartingPreset {
            last: failed(),
            preset: None,
        };
        Event::StartingPresetRead(id, starting.unwrap_or_else(failed))
    })
}

/// Reads and checks the preset at `path`.
pub fn preset(id: PhotoId, path: PathBuf, files: &Arc<dyn Files>) -> Task<Event> {
    let files = Arc::clone(files);
    let read = path.clone();
    in_background(move || files.read_preset(&read)).map(move |preset| {
        let failed = || Err(PresetProblem::Unusable(FAILED.to_owned()));
        Event::PresetRead(id, path.clone(), preset.unwrap_or_else(failed))
    })
}

/// Lists the presets in the presets folder.
pub fn presets(files: &Arc<dyn Files>) -> Task<Event> {
    let files = Arc::clone(files);
    in_background(move || files.list_presets())
        .map(|list| Event::PresetsListed(list.unwrap_or_else(failed)))
}

/// Keeps which preset was used last.
pub fn remember(preset: Option<PathBuf>, files: &Arc<dyn Files>) -> Task<Event> {
    let files = Arc::clone(files);
    in_background(move || files.remember_preset(preset.as_deref()))
        .map(|result| Event::PresetRemembered(result.unwrap_or_else(failed)))
}

/// Shows the presets folder.
pub fn show_presets_folder(files: &Arc<dyn Files>) -> Task<Event> {
    let files = Arc::clone(files);
    in_background(move || files.show_presets_folder())
        .map(|result| Event::PresetsFolderShown(result.unwrap_or_else(failed)))
}

/// Develops a photo that was just opened.
pub fn develop(id: PhotoId, work: ExactWork) -> Task<Event> {
    finish(work, Workers::all()).map(move |finished| Event::Developed(id, finished))
}

/// Makes a quick preview.
pub fn quick(id: PhotoId, ticket: Ticket, work: QuickWork) -> Task<Event> {
    let work = move || (work.run(&Workers::all()).ok(), Instant::now());
    in_background(work).map(move |done| {
        let (done, ended) = done.unwrap_or_else(|| (None, Instant::now()));
        Event::QuickMade(id, ticket, done, ended)
    })
}

/// Makes a finished image and its exact preview, unless `switch` abandons that.
pub fn exact(id: PhotoId, ticket: Ticket, work: ExactWork, switch: &AbandonSwitch) -> Task<Event> {
    let workers = Workers::all().abandoned_by(switch);
    finish(work, workers).map(move |finished| Event::ExactMade(id, ticket, finished))
}

/// Makes a finished image, or says why it could not be made.
fn finish(work: ExactWork, workers: Workers) -> Task<Result<Finished, String>> {
    let work = move || work.run(&workers).map_err(|error| error.to_string());
    in_background(work).map(|finished| finished.unwrap_or_else(failed))
}

/// Starts a project for a raw file, at `place` if there is one.
pub fn start(
    id: PhotoId,
    raw: Arc<dyn RawPhoto>,
    state: State,
    place: Option<ChosenPlace>,
) -> Task<Event> {
    in_background(move || raw.start_project(&state, place.as_ref())).map(move |project| {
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
            snapshots,
            may_replace,
            place,
        } = save;
        match &place {
            Some(place) => project.save_elsewhere(place, &state, &snapshots),
            None => {
                let saved = project.save(&state, &snapshots, may_replace);
                saved.map(|()| None)
            }
        }
    };
    in_background(work).map(move |result| {
        let failed = || Err(SaveError::Failed(FAILED.to_owned()));
        Event::Saved(id, result.unwrap_or_else(failed))
    })
}

/// Finds out what time it is.
pub fn local_time(id: PhotoId, files: &Arc<dyn Files>) -> Task<Event> {
    let files = Arc::clone(files);
    in_background(move || files.local_time()).map(move |time| {
        let time = time.map_or_else(failed, Ok);
        Event::Snapshot(SnapshotEvent::Timed(id, time))
    })
}

/// Reads a snapshot of this project, to restore it.
pub fn read_snapshot(
    id: PhotoId,
    project: Arc<dyn Project>,
    wanted: WantedSnapshot,
    files: &Arc<dyn Files>,
) -> Task<Event> {
    let files = Arc::clone(files);
    let number = wanted.snapshot.number();
    let work = move || (project.read_snapshot(&wanted), files.local_time());
    in_background(work).map(move |done| {
        // The time does not matter without a snapshot.
        let (read, now) = done.unwrap_or_else(|| (failed(), LocalTime::default()));
        Event::Snapshot(SnapshotEvent::Read(id, number, read, now))
    })
}

/// Exports a photo.
pub fn export(id: PhotoId, photo: Arc<dyn OpenPhoto>, export: Export) -> Task<Event> {
    in_background(move || photo.export(&export))
        .map(move |result| Event::Exported(id, result.unwrap_or_else(failed)))
}

/// Saves a preset made from this project.
pub fn save_preset(project: Arc<dyn Project>, preset: NewPreset) -> Task<Event> {
    in_background(move || project.save_preset(&preset)).map(|result| {
        let failed = || Err(PresetSaveError::Failed(FAILED.to_owned()));
        Event::PresetSaved(result.unwrap_or_else(failed))
    })
}

/// Makes the exact preview from a finished image, unless `switch` abandons that.
pub fn reduce(
    id: PhotoId,
    ticket: Ticket,
    work: ReduceWork,
    switch: &AbandonSwitch,
) -> Task<Event> {
    let workers = Workers::all().abandoned_by(switch);
    in_background(move || work.run(&workers)).map(move |reduced| {
        let reduced = reduced.and_then(Result::ok);
        Event::Reduced(id, ticket, reduced)
    })
}

/// Makes the left side of the wipe, unless `switch` abandons that.
pub fn left(id: PhotoId, ticket: Ticket, work: LeftWork, switch: &AbandonSwitch) -> Task<Event> {
    let workers = Workers::all().abandoned_by(switch);
    in_background(move || work.run(&workers)).map(move |left| {
        let left = left.and_then(Result::ok);
        Event::LeftMade(id, ticket, left)
    })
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

#[cfg(test)]
mod tests {
    use iced::futures::executor::block_on;

    use super::*;

    #[test]
    fn test_on_thread_survives_a_panic() {
        assert_eq!(block_on(on_thread(|| 7)).ok(), Some(7));
        let panicked = on_thread(|| panic!("this message belongs to a test that passes"));
        assert!(block_on(panicked).is_err());
    }
}
