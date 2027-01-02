//! What the window shows, and how it changes. Nothing here draws, waits or reads a file, so all of it can be
//! tested without a window.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use editor_core::edit::EditChain;
use editor_core::image::{Image, LinearSrgb, Oklab};
use editor_core::reduce::fitted_size;
use editor_core::sensor::SensorValues;
use editor_core::state::State as PhotoState;
use editor_core::workers::AbandonSwitch;

use crate::editing::{Editing, Save};
use crate::files::{Opened, Project, RawPhoto, SaveError, Source, StartError};
use crate::picture::Picture;

/// The widest and highest picture that every graphics processor iced accepts can hold.
const MAX_PICTURE_SIDE: u32 = 8192;

/// Tells one opened file from the next, so that a late result for an earlier one is ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PhotoId(u64);

/// Something that happened.
#[derive(Debug, Clone)]
pub enum Event {
    /// The user wants to choose a file in the system's dialog.
    ChooseFile,
    /// The dialog was closed, with the file chosen in it, if any.
    Chosen(Option<PathBuf>),
    /// This file is to be opened.
    Opened(PathBuf),
    /// These files are to be opened, which the user chose together.
    OpenedTogether(Vec<PathBuf>),
    /// A file is held over the window. Each of several held together has its own event.
    Hovered,
    /// A file was dropped on the window. Each of several dropped together has its own event.
    Dropped(PathBuf),
    /// The user wants to close the photo, or else the window.
    Close,
    /// The user wants to close the window, whether a photo is open or not.
    CloseWindow,
    /// The system wants to end the program, and waits for an answer.
    QuitAsked,
    /// The user pressed the name of the menu.
    MenuToggled,
    /// The user wants nothing of what lies over the photo: an open menu, or else an error.
    Escaped,
    /// A file was read, or says what is wrong with it.
    Read(PhotoId, Result<Opened, String>),
    /// A photo was developed, or says why it could not be.
    Developed(PhotoId, Result<Finished, String>),
    /// A photo was drawn again with the edits of this revision, or says why it could not be.
    Rendered(PhotoId, u64, Result<Arc<Image<LinearSrgb>>, String>),
    /// A photo was reduced to the size that was asked for.
    Reduced(PhotoId, Option<Arc<Picture>>),
    /// The user wants to start a project for the raw file.
    StartProject,
    /// A project was started, or says why not.
    Started(PhotoId, Result<Arc<dyn Project>, StartError>),
    /// The dialog for where to save a project was closed, with the place chosen in it, if any.
    PlaceChosen(PhotoId, Option<PathBuf>),
    /// The slider for the exposure moved to this number of steps.
    ExposureMoved(f32),
    /// A slider was let go.
    AdjustmentFinished,
    /// The field for the exposure now holds this.
    ExposureTyped(String),
    /// The user entered what the field holds.
    ExposureEntered,
    /// The user wants to save the project now.
    Save,
    /// The project was saved, or says why not. If it went to another file, this has the project there.
    Saved(PhotoId, Result<Option<Arc<dyn Project>>, SaveError>),
    /// The user wants to save the project whatever somebody else did to its file.
    SaveAnyway,
    /// The user wants to save the project in another file.
    SaveElsewhere,
    /// The user wants to close the photo although it is not saved.
    CloseWithoutSaving,
    /// The user wants none of the ways to go on that were offered.
    QuestionCancelled,
    /// The area for the photo has this width and height, in logical pixels.
    Room(f32, f32),
    /// A logical pixel is now this many physical pixels wide.
    Scale(f32),
    /// The user has read the error.
    ErrorDismissed,
    /// The user has read the warnings.
    WarningsDismissed,
}

/// What to do after an event. Each gives the event that it is named with.
#[derive(Debug, Clone)]
pub enum Action {
    /// Show the system's dialog for choosing a file: [`Event::Chosen`].
    ChooseFile,
    /// Show the system's dialog for where to save a project, with this place first: [`Event::PlaceChosen`].
    ChoosePlace(PhotoId, PathBuf),
    /// Read and check the file: [`Event::Read`].
    Read(PhotoId, PathBuf),
    /// Develop the photo with this state: [`Event::Developed`].
    Develop(PhotoId, Arc<SensorValues>, PhotoState),
    /// Apply these edits, which have this revision, to the sensor stage's image: [`Event::Rendered`]. The switch
    /// abandons it.
    Render(PhotoId, u64, Arc<Image<Oklab>>, EditChain, AbandonSwitch),
    /// Reduce the photo to this width and height: [`Event::Reduced`].
    Reduce(PhotoId, Arc<Image<LinearSrgb>>, (u32, u32)),
    /// Start a project with this state, at this place if there is one: [`Event::Started`].
    Start(PhotoId, Arc<dyn RawPhoto>, PhotoState, Option<PathBuf>),
    /// Save the project: [`Event::Saved`].
    Save(PhotoId, Save),
    /// Close the window, which ends the program.
    Quit,
    /// Tell the system whether it may end the program, as it asked to.
    AnswerQuit(bool),
}

/// A developed photo at full size.
#[derive(Debug, Clone)]
pub struct Finished {
    /// The image after the sensor stage, kept so that a change to an edit does not need that stage again.
    pub stage: Arc<Image<Oklab>>,
    /// The finished image, in the colors that an export would have.
    pub image: Arc<Image<LinearSrgb>>,
    /// What to tell the user.
    pub warnings: Vec<String>,
}

/// Everything the window shows.
#[derive(Debug)]
pub struct State {
    last_id: PhotoId,
    /// The file that is to replace the open photo, if any.
    opening: Option<Opening>,
    photo: Option<Photo>,
    error: Option<Error>,
    /// What developing the open photo gave to warn about.
    warnings: Vec<String>,
    /// The names of the files that came together with the one opened last.
    left_out: Vec<String>,
    /// Whether the next file dropped belongs with the last.
    is_same_drop: bool,
    /// Whether the system's dialog is shown.
    is_choosing: bool,
    is_menu_open: bool,
    /// Whether the photo is to close, once nothing is pending.
    is_closing: bool,
    /// Who ends the program once nothing is pending, if the program is to end.
    quitting: Option<Quitting>,
    /// How many saves have succeeded.
    saves: u64,
    /// The width and height of the area for the photo, in logical pixels.
    room: (f32, f32),
    scale: f32,
}

/// Who ends the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Quitting {
    /// The window, when it closes.
    Window,
    /// The system, once it has an answer.
    System,
}

/// A file on its way to being the open photo.
#[derive(Debug)]
struct Opening {
    id: PhotoId,
    path: PathBuf,
    /// How many saves had succeeded when reading it began.
    saves: u64,
    /// Empty until it was read.
    read: Option<Opened>,
}

/// The open photo.
#[derive(Debug)]
struct Photo {
    id: PhotoId,
    /// The name of its file.
    name: String,
    file: PhotoFile,
    /// The image after the sensor stage. Empty until the photo is developed.
    stage: Option<Arc<Image<Oklab>>>,
    /// The finished image, at first empty too.
    finished: Option<Arc<Image<LinearSrgb>>>,
    /// The revision of the edits that were drawn last or are being drawn.
    revision: u64,
    /// Abandons the drawing under way, if there is any.
    rendering: Option<AbandonSwitch>,
    /// The last reduced image, perhaps for another size or from an earlier finished image.
    picture: Option<Arc<Picture>>,
    /// Whether `picture` was made from `finished`.
    is_picture_current: bool,
    /// Whether one is being made, and if so, whether from `finished`.
    reducing: Option<bool>,
}

/// What the open photo came from.
#[derive(Debug)]
enum PhotoFile {
    Raw(Box<RawFile>),
    Project(Box<Editing>),
}

/// A raw file without a project.
#[derive(Debug)]
struct RawFile {
    path: PathBuf,
    raw: Arc<dyn RawPhoto>,
    /// The project that it already has, if any.
    project: Option<PathBuf>,
    /// The state that the photo is shown with, and a project starts with.
    state: PhotoState,
    /// Whether a project is being started.
    is_starting: bool,
    /// Why the last attempt failed.
    problem: Option<String>,
}

/// What the opening panel shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpeningPanel {
    /// The project that the raw file already has, if any.
    pub project: Option<PathBuf>,
    /// Whether a project is being started.
    pub is_starting: bool,
    /// Why the project could not be saved at the last place tried.
    pub problem: Option<String>,
}

/// A question about a project that is not saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// What the matter is, as a whole sentence.
    pub problem: String,
    /// What to call saving whatever somebody else did to the file, if that is why.
    pub save_anyway: Option<&'static str>,
    /// Whether the photo is to be closed.
    pub is_leaving: bool,
}

/// A file that could not be opened, or given a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The name of the file.
    pub file: String,
    /// What is wrong, as a whole sentence.
    pub problem: String,
    /// Whether the file is open, and no project could be started for it.
    pub is_open: bool,
}

impl Error {
    /// This problem with opening a file, worded to follow other words.
    fn new(file: String, problem: &str) -> Self {
        Self {
            file,
            problem: sentence(problem),
            is_open: false,
        }
    }
}

/// What is in the middle of the window.
#[derive(Debug)]
pub enum Content {
    /// The way to open a photo.
    Empty,
    /// Words that say what is going on.
    Busy(String),
    /// The photo, and how wide and high to draw it in physical pixels.
    Photo(Arc<Picture>, (u32, u32)),
}

impl State {
    /// A window without a photo.
    pub fn new() -> Self {
        Self {
            last_id: PhotoId::default(),
            opening: None,
            photo: None,
            error: None,
            warnings: Vec::new(),
            left_out: Vec::new(),
            is_same_drop: false,
            is_choosing: false,
            is_menu_open: false,
            is_closing: false,
            quitting: None,
            saves: 0,
            room: (0.0, 0.0),
            scale: 1.0,
        }
    }

    /// Takes in what happened, and gives the work to do next.
    pub fn handle(&mut self, event: Event) -> Option<Action> {
        match event {
            Event::ChooseFile => {
                self.is_menu_open = false;
                // A second dialog would only cover the first.
                let is_first = !std::mem::replace(&mut self.is_choosing, true);
                return is_first.then_some(Action::ChooseFile);
            }
            Event::Chosen(path) => {
                self.is_choosing = false;
                return Some(self.open(path?));
            }
            Event::Opened(path) => return Some(self.open(path)),
            Event::OpenedTogether(paths) => {
                let mut paths = paths.into_iter();
                let first = self.open(paths.next()?);
                self.left_out.extend(paths.map(|path| name(&path)));
                return Some(first);
            }
            Event::Hovered => self.is_same_drop = false,
            Event::Dropped(path) => {
                if !std::mem::replace(&mut self.is_same_drop, true) {
                    return Some(self.open(path));
                }
                self.left_out.push(name(&path));
            }
            Event::Close => {
                self.is_menu_open = false;
                if !self.has_photo() {
                    return self.handle(Event::CloseWindow);
                }
                self.opening = None;
                self.is_closing = true;
                self.finish_adjustments();
                return self.leave();
            }
            Event::CloseWindow => {
                // If the system asked already, it is still owed an answer.
                self.quitting.get_or_insert(Quitting::Window);
                self.finish_adjustments();
                return self.leave();
            }
            Event::QuitAsked => {
                self.quitting = Some(Quitting::System);
                self.finish_adjustments();
                return self.leave();
            }
            Event::MenuToggled => self.is_menu_open = !self.is_menu_open,
            Event::Escaped => {
                if self.is_menu_open {
                    self.is_menu_open = false;
                } else if self.question().is_some() {
                    self.cancel_question();
                } else if self.error.take().is_none() {
                    self.editing_mut()?.clear_typed();
                }
            }
            Event::Read(id, result) => {
                let opening = self.opening.as_mut().filter(|opening| opening.id == id)?;
                match result {
                    Ok(opened) => {
                        opening.read = Some(opened);
                        self.finish_adjustments();
                        return self.leave();
                    }
                    Err(problem) => {
                        self.error = Some(Error::new(name(&opening.path), &problem));
                        self.opening = None;
                    }
                }
            }
            Event::Developed(id, result) => {
                let photo = self.photo_mut(id)?;
                match result {
                    Ok(finished) => {
                        photo.stage = Some(finished.stage);
                        photo.finished = Some(finished.image);
                        self.warnings.extend(finished.warnings);
                    }
                    Err(problem) => {
                        // A project that was changed already is saved first.
                        let error = Error::new(photo.name.clone(), &problem);
                        self.is_closing = true;
                        let next = self.leave();
                        self.error = Some(error);
                        return next;
                    }
                }
            }
            Event::Rendered(id, revision, result) => {
                let photo = self.photo_mut(id)?;
                if photo.revision != revision {
                    return None;
                }
                photo.rendering = None;
                match result {
                    Ok(image) => {
                        photo.finished = Some(image);
                        photo.is_picture_current = false;
                        photo.reducing = photo.reducing.map(|_| false);
                    }
                    // The edits are kept and saved all the same.
                    Err(problem) => {
                        let warning = format!("the photo could not be drawn again: {problem}");
                        self.warnings.push(warning);
                    }
                }
            }
            Event::Reduced(id, picture) => {
                let photo = self.photo_mut(id)?;
                let is_current = photo.reducing.take() == Some(true);
                // Without one, the last stays. Trying the same again at once would not help.
                photo.picture = Some(picture?);
                photo.is_picture_current = is_current;
            }
            Event::StartProject => return self.start(None),
            Event::Started(id, result) => {
                let is_leaving = self.is_leaving();
                let photo = self.photo_mut(id)?;
                let PhotoFile::Raw(raw) = &mut photo.file else {
                    return None;
                };
                raw.is_starting = false;
                match result {
                    Ok(project) => {
                        photo.name = name(&project.path());
                        let editing = Editing::new(project, raw.state.clone());
                        photo.file = PhotoFile::Project(Box::new(editing));
                    }
                    // Nothing was edited yet, so nothing is lost without a project.
                    Err(_) if is_leaving => {}
                    Err(StartError::Place(problem)) => {
                        raw.problem = Some(sentence(&problem));
                        return self.choose_place();
                    }
                    Err(StartError::Other(problem)) => {
                        self.error = Some(Error {
                            is_open: true,
                            ..Error::new(photo.name.clone(), &problem)
                        });
                    }
                }
                return self.leave();
            }
            Event::PlaceChosen(id, place) => {
                self.is_choosing = false;
                let place = place?;
                match &mut self.photo_mut(id)?.file {
                    PhotoFile::Raw(_) => return self.start(Some(place)),
                    PhotoFile::Project(editing) => editing.save_at(place),
                }
            }
            Event::ExposureMoved(steps) => self.editing_mut()?.move_exposure(steps),
            Event::AdjustmentFinished => self.editing_mut()?.finish(),
            Event::ExposureTyped(text) => self.editing_mut()?.type_exposure(text),
            Event::ExposureEntered => self.editing_mut()?.enter_typed(),
            Event::Save => {
                self.is_menu_open = false;
                let editing = self.editing_mut()?;
                editing.enter_typed();
                editing.save_now();
            }
            Event::Saved(id, result) => {
                self.saves += u64::from(result.is_ok());
                let photo = self.photo_mut(id)?;
                if let PhotoFile::Project(editing) = &mut photo.file {
                    editing.saved(result);
                    photo.name = name(&editing.project().path());
                }
                return self.leave();
            }
            Event::SaveAnyway => {
                // Only as the answer to the question.
                if self.question()?.save_anyway.is_some() {
                    self.editing_mut()?.save_anyway();
                }
            }
            Event::SaveElsewhere => return self.choose_place(),
            Event::CloseWithoutSaving => {
                if self.question()?.is_leaving {
                    self.photo = None;
                    return self.leave();
                }
            }
            Event::QuestionCancelled => self.cancel_question(),
            Event::Room(width, height) => self.room = (width, height),
            Event::Scale(scale) => self.scale = scale,
            Event::ErrorDismissed => self.error = None,
            Event::WarningsDismissed => {
                self.warnings.clear();
                self.left_out.clear();
            }
        }
        self.reduce()
    }

    /// The work that is due now besides what [`handle`](Self::handle) gave: saving the project, and drawing it with
    /// its latest edits. To be called after each event.
    pub fn due(&mut self) -> Vec<Action> {
        let Some(photo) = &mut self.photo else {
            return Vec::new();
        };
        let PhotoFile::Project(editing) = &mut photo.file else {
            return Vec::new();
        };
        let save = editing.next_save().map(|save| Action::Save(photo.id, save));
        let revision = editing.revision();
        let is_drawn = revision == photo.revision;
        let render = photo.stage.as_ref().filter(|_| !is_drawn).map(|stage| {
            let switch = AbandonSwitch::default();
            if let Some(last) = photo.rendering.replace(switch.clone()) {
                last.abandon();
            }
            photo.revision = revision;
            let chain = editing.finished().chain.clone();
            Action::Render(photo.id, revision, Arc::clone(stage), chain, switch)
        });
        save.into_iter().chain(render).collect()
    }

    /// The open photo, if it is the one with this number.
    fn photo_mut(&mut self, id: PhotoId) -> Option<&mut Photo> {
        self.photo.as_mut().filter(|photo| photo.id == id)
    }

    /// The open project, if there is one.
    fn editing_mut(&mut self) -> Option<&mut Editing> {
        match &mut self.photo.as_mut()?.file {
            PhotoFile::Project(editing) => Some(editing),
            PhotoFile::Raw(_) => None,
        }
    }

    /// Counts a control that still moves, and a value that was typed, as finished, since the photo may close.
    fn finish_adjustments(&mut self) {
        if let Some(editing) = self.editing_mut() {
            editing.enter_typed();
        }
    }

    /// Starts a project for the raw file, at this place if there is one.
    fn start(&mut self, place: Option<PathBuf>) -> Option<Action> {
        let photo = self.photo.as_mut()?;
        let PhotoFile::Raw(raw) = &mut photo.file else {
            return None;
        };
        if raw.is_starting || self.is_choosing {
            return None;
        }
        raw.is_starting = true;
        raw.problem = None;
        let source = Arc::clone(&raw.raw);
        Some(Action::Start(photo.id, source, raw.state.clone(), place))
    }

    /// Lets the user choose where to save the project.
    fn choose_place(&mut self) -> Option<Action> {
        let photo = self.photo.as_ref()?;
        let suggested = match &photo.file {
            PhotoFile::Raw(raw) => raw.path.with_extension("cahun"),
            PhotoFile::Project(editing) => editing.project().path(),
        };
        // A second dialog would only cover the first.
        let is_first = !std::mem::replace(&mut self.is_choosing, true);
        is_first.then_some(Action::ChoosePlace(photo.id, suggested))
    }

    /// Whether the open photo is to close.
    fn is_leaving(&self) -> bool {
        let next = self.opening.as_ref();
        let is_next_read = next.is_some_and(|opening| opening.read.is_some());
        self.quitting.is_some() || self.is_closing || is_next_read
    }

    /// Closes the photo, if it is to close and nothing is pending, and goes on with what it makes way for. Asks the
    /// user first if it could not be saved.
    fn leave(&mut self) -> Option<Action> {
        if !self.is_leaving() {
            return self.reduce();
        }
        match self.photo.as_mut().map(|photo| &mut photo.file) {
            Some(PhotoFile::Raw(raw)) if raw.is_starting => return None,
            Some(PhotoFile::Project(editing)) if editing.is_busy() => return None,
            Some(PhotoFile::Project(editing)) if editing.is_unsaved() => {
                editing.ask();
                // macOS waits only so long for an answer, and the user may take longer. So it gets one now, and
                // the window ends the program once the user has decided.
                let is_system = self.quitting == Some(Quitting::System);
                return is_system.then(|| {
                    self.quitting = Some(Quitting::Window);
                    Action::AnswerQuit(false)
                });
            }
            _ => {}
        }
        match self.quitting.take() {
            Some(Quitting::Window) => return Some(Action::Quit),
            Some(Quitting::System) => return Some(Action::AnswerQuit(true)),
            None => {}
        }
        if std::mem::replace(&mut self.is_closing, false) {
            self.photo = None;
            self.error = None;
            self.warnings.clear();
            self.left_out.clear();
        }
        let mut opening = self.opening.take_if(|opening| opening.read.is_some())?;
        let opened = opening.read.take()?;
        if opening.saves != self.saves && matches!(opened.source, Source::Project { .. }) {
            // It can be the project that was saved since, perhaps under another name.
            let read = Action::Read(opening.id, opening.path.clone());
            opening.saves = self.saves;
            self.opening = Some(opening);
            return Some(read);
        }
        Some(self.show(opening.id, opening.path, opened))
    }

    /// Makes this the open photo.
    fn show(&mut self, id: PhotoId, path: PathBuf, opened: Opened) -> Action {
        let name = name(&path);
        let (file, state) = match opened.source {
            Source::Raw { raw, project } => {
                let state = PhotoState::starting(opened.sensor.calibration().highlight_room);
                let raw = RawFile {
                    path,
                    raw,
                    project,
                    state: state.clone(),
                    is_starting: false,
                    problem: None,
                };
                (PhotoFile::Raw(Box::new(raw)), state)
            }
            Source::Project { project, state } => {
                let editing = Editing::new(project, state.clone());
                (PhotoFile::Project(Box::new(editing)), state)
            }
        };
        self.warnings.clear();
        self.photo = Some(Photo {
            id,
            name,
            file,
            stage: None,
            finished: None,
            revision: 0,
            rendering: None,
            picture: None,
            is_picture_current: false,
            reducing: None,
        });
        Action::Develop(id, opened.sensor, state)
    }

    /// The user wants to go on as before, with the project unsaved for now.
    fn cancel_question(&mut self) {
        if let Some(editing) = self.editing_mut() {
            editing.stop_asking();
        }
        self.quitting = None;
        self.is_closing = false;
        // One that is still being read asks again once it was.
        self.opening.take_if(|opening| opening.read.is_some());
    }

    /// Starts to open the file at `path`. An open photo stays until the file has been read and checked.
    fn open(&mut self, path: PathBuf) -> Action {
        self.last_id.0 += 1;
        self.opening = Some(Opening {
            id: self.last_id,
            path: path.clone(),
            saves: self.saves,
            read: None,
        });
        self.error = None;
        self.left_out.clear();
        Action::Read(self.last_id, path)
    }

    /// The width and height available to the photo, in physical pixels.
    fn physical_room(&self) -> (u32, u32) {
        // Only whole pixels count. The small addition makes up for rounding in the area's logical size.
        let physical = |side: f32| ((side * self.scale + 0.01) as u32).min(MAX_PICTURE_SIDE);
        (physical(self.room.0), physical(self.room.1))
    }

    /// The work of making a picture that fits the window, unless there is one or another is being made.
    fn reduce(&mut self) -> Option<Action> {
        let room = self.physical_room();
        let photo = self.photo.as_mut()?;
        let size = photo.size(room)?;
        let picture = photo.picture.as_ref();
        let is_made = photo.is_picture_current && picture.is_some_and(|made| made.size() == size);
        if is_made || photo.reducing.is_some() || room.0 == 0 || room.1 == 0 {
            return None;
        }
        photo.reducing = Some(true);
        let image = Arc::clone(photo.finished.as_ref()?);
        Some(Action::Reduce(photo.id, image, size))
    }

    /// What to show in the middle of the window.
    pub fn content(&self) -> Content {
        let Some(photo) = &self.photo else {
            return match &self.opening {
                Some(opening) => Content::Busy(format!("Opening {}…", name(&opening.path))),
                None => Content::Empty,
            };
        };
        match &photo.picture {
            Some(picture) => {
                let size = photo.size(self.physical_room());
                let size = size.unwrap_or(picture.size());
                Content::Photo(Arc::clone(picture), size)
            }
            None => Content::Busy(format!("Developing {}…", photo.name)),
        }
    }

    /// The name of the open photo's file.
    pub fn photo_name(&self) -> Option<&str> {
        self.photo.as_ref().map(|photo| photo.name.as_str())
    }

    /// The file that could not be opened, until the user dismisses this.
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// What to warn the user about, until they dismiss it.
    pub fn warnings(&self) -> Vec<String> {
        let left_out = (!self.left_out.is_empty()).then(|| {
            let names = self.left_out.join(", ");
            format!("only one file can be opened at a time, so these were left out: {names}")
        });
        let warnings = left_out.iter().chain(&self.warnings);
        warnings.map(|warning| sentence(warning)).collect()
    }

    /// What the opening panel shows. `None` unless a raw file without a project is open.
    pub fn opening_panel(&self) -> Option<OpeningPanel> {
        match &self.photo.as_ref()?.file {
            PhotoFile::Raw(raw) => Some(OpeningPanel {
                project: raw.project.clone(),
                is_starting: raw.is_starting,
                problem: raw.problem.clone(),
            }),
            PhotoFile::Project(_) => None,
        }
    }

    /// The open project, if there is one.
    pub fn editing(&self) -> Option<&Editing> {
        match &self.photo.as_ref()?.file {
            PhotoFile::Project(editing) => Some(editing),
            PhotoFile::Raw(_) => None,
        }
    }

    /// The warning that the project is not saved, until it is.
    pub fn save_warning(&self) -> Option<String> {
        let problem = problem_text(self.editing()?.problem()?);
        Some(format!(
            "Your latest changes are not saved: {problem}. Cahun tries again after each change."
        ))
    }

    /// What the user is to decide about a project that is not saved.
    pub fn question(&self) -> Option<Question> {
        let editing = self.editing().filter(|editing| editing.is_asking())?;
        let problem = editing.problem()?;
        Some(Question {
            problem: sentence(problem_text(problem)),
            save_anyway: match problem {
                SaveError::Changed => Some("Replace It"),
                SaveError::Gone => Some("Create It Again"),
                SaveError::Failed(_) => None,
            },
            is_leaving: self.is_leaving(),
        })
    }

    /// Whether the photo closes as soon as it is saved.
    pub fn is_waiting_for_save(&self) -> bool {
        let is_busy = match self.photo.as_ref().map(|photo| &photo.file) {
            Some(PhotoFile::Raw(raw)) => raw.is_starting,
            Some(PhotoFile::Project(editing)) => editing.is_busy(),
            None => false,
        };
        is_busy && self.is_leaving()
    }

    /// Whether a photo is open or being opened.
    pub fn has_photo(&self) -> bool {
        self.photo.is_some() || self.opening.is_some()
    }

    /// Whether the menu is open.
    pub fn is_menu_open(&self) -> bool {
        self.is_menu_open
    }
}

impl Photo {
    /// The width and height to show the photo with in an area of this size, both in physical pixels. `None`
    /// until it is developed.
    fn size(&self, room: (u32, u32)) -> Option<(u32, u32)> {
        let image = self.finished.as_ref()?;
        let room = (room.0 as usize, room.1 as usize);
        let (width, height) = fitted_size((image.width(), image.height()), room);
        Some((width as u32, height as u32))
    }
}

/// The name of a file without its folder, to show to the user.
fn name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// Why a project was not saved, worded to follow other words.
fn problem_text(problem: &SaveError) -> &str {
    match problem {
        SaveError::Changed => "another program has changed the project's file",
        SaveError::Gone => "the project's file is no longer where it was",
        SaveError::Failed(problem) => problem,
    }
}

/// Words that could follow others, as a sentence of their own.
fn sentence(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).chain(['.']).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::error::Error as StdError;

    use editor_core::SensorError;
    use editor_core::color::CameraColors;
    use editor_core::sensor::{
        AspectRatio, Calibration, Crop, FilterColor, FilterLayout, TILE, Turn, WhiteBalance,
    };
    use editor_core::workers::Workers;

    use super::*;
    use crate::editing::tests::NoProject;

    /// A raw file that never gives a project.
    #[derive(Debug)]
    struct NoRaw;

    impl RawPhoto for NoRaw {
        fn start_project(
            &self,
            _state: &PhotoState,
            _place: Option<&Path>,
        ) -> Result<Arc<dyn Project>, StartError> {
            Err(StartError::Other("not here".to_owned()))
        }
    }

    /// The tiny photo, read from a raw file without a project.
    fn raw_photo() -> Result<Opened, SensorError> {
        let raw = Arc::new(NoRaw);
        let source = Source::Raw { raw, project: None };
        sensor().map(|sensor| Opened { sensor, source })
    }

    /// The tiny photo, read from the project `name` with this state.
    fn project_photo(name: &'static str, state: PhotoState) -> Result<Opened, SensorError> {
        let project = Arc::new(NoProject(name));
        let source = Source::Project { project, state };
        sensor().map(|sensor| Opened { sensor, source })
    }

    /// A tiny photo of an even gray, from a made-up camera with a Bayer sensor.
    pub(crate) fn sensor() -> Result<Arc<SensorValues>, SensorError> {
        let mut colors = [[FilterColor::Green; TILE]; TILE];
        for (at, color) in colors.iter_mut().flatten().enumerate() {
            match (at / TILE % 2, at % 2) {
                (0, 0) => *color = FilterColor::Red,
                (1, 1) => *color = FilterColor::Blue,
                _ => {}
            }
        }
        let crop = Crop {
            top: 0,
            left: 0,
            width: 12,
            height: 8,
        };
        let calibration = Calibration {
            layout: FilterLayout::new(colors)?,
            black_levels: [[0; TILE]; TILE],
            white_level: 1000,
            white_balance: WhiteBalance {
                red: 1.0,
                green: 1.0,
                blue: 1.0,
            },
            colors: CameraColors::from_xyz_to_camera([
                [1.1, -0.5, -0.1],
                [-0.4, 1.2, 0.2],
                [-0.1, 0.1, 0.5],
            ])?,
            dynamic_range_push: 0.0,
            highlight_room: 0.72,
            turn: Turn::None,
            aspect_ratio: AspectRatio {
                width: 3,
                height: 2,
            },
        };
        SensorValues::new(vec![200; 12 * 8], 12, crop, calibration).map(Arc::new)
    }

    /// A developed photo of this width and height.
    fn finished(width: usize, height: usize, warnings: &[&str]) -> Result<Finished, String> {
        let image = Image::new(width, vec![[0.5; 3]; width * height]).ok_or("no image")?;
        let stage = Image::new(1, vec![[0.5, 0.0, 0.0]]).ok_or("no image")?;
        Ok(Finished {
            stage: Arc::new(stage),
            image: Arc::new(image),
            warnings: warnings.iter().map(ToString::to_string).collect(),
        })
    }

    /// Starts to open a file, and gives its number.
    fn open(state: &mut State, path: &str) -> Result<PhotoId, String> {
        match state.handle(Event::Opened(path.into())) {
            Some(Action::Read(id, read)) if read == Path::new(path) => Ok(id),
            other => Err(format!("{other:?}")),
        }
    }

    /// Does the work of reducing that the state asked for.
    fn reduce(state: &mut State, action: Option<Action>) -> Result<Option<Action>, String> {
        match action {
            Some(Action::Reduce(id, image, size)) => {
                let picture = Picture::new(&image, size, &Workers::all());
                let picture = picture.map_err(|error| error.to_string())?;
                Ok(state.handle(Event::Reduced(id, Some(Arc::new(picture)))))
            }
            other => Err(format!("{other:?}")),
        }
    }

    /// A window of 300 x 300 physical pixels that shows a photo of 600 x 400 from `first.raf`, with a warning.
    fn with_photo() -> Result<(State, PhotoId), Box<dyn StdError>> {
        let mut state = State::new();
        state.handle(Event::Scale(2.0));
        state.handle(Event::Room(150.0, 150.0));
        let id = open(&mut state, "photos/first.raf")?;
        let action = state.handle(Event::Read(id, Ok(raw_photo()?)));
        assert!(matches!(action, Some(Action::Develop(develop, ..)) if develop == id));
        let developed = finished(600, 400, &["the noise could not be measured"]);
        let action = state.handle(Event::Developed(id, developed));
        assert!(reduce(&mut state, action)?.is_none());
        Ok((state, id))
    }

    /// The size of the picture shown, and the size it is drawn at.
    fn shown(state: &State) -> Option<[(u32, u32); 2]> {
        match state.content() {
            Content::Photo(picture, size) => Some([picture.size(), size]),
            _ => None,
        }
    }

    #[test]
    fn test_handle_opens_develops_and_shows_a_photo() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        assert!(matches!(state.content(), Content::Empty));
        let id = open(&mut state, "photos/first.raf")?;
        assert!(matches!(state.content(), Content::Busy(words) if words == "Opening first.raf…"));
        state.handle(Event::Read(id, Ok(raw_photo()?)));
        assert!(
            matches!(state.content(), Content::Busy(words) if words == "Developing first.raf…")
        );
        let (state, _) = with_photo()?;
        assert_eq!(shown(&state), Some([(300, 200); 2]));
        assert_eq!(state.photo_name(), Some("first.raf"));
        assert_eq!(state.warnings(), ["The noise could not be measured."]);
        Ok(())
    }

    #[test]
    fn test_handle_failed_open_keeps_the_open_photo() -> Result<(), Box<dyn StdError>> {
        let (mut state, _) = with_photo()?;
        let id = open(&mut state, "photos/bad.raf")?;
        assert_eq!(state.photo_name(), Some("first.raf"));
        let action = state.handle(Event::Read(id, Err("the raw file is damaged".into())));
        assert!(action.is_none());
        let error = state.error().ok_or("no error")?;
        assert_eq!(error.file, "bad.raf");
        assert_eq!(error.problem, "The raw file is damaged.");
        assert_eq!(state.photo_name(), Some("first.raf"));
        assert_eq!(shown(&state), Some([(300, 200); 2]));
        assert_eq!(state.warnings(), ["The noise could not be measured."]);
        // The error stays through other events, until dismissed.
        state.handle(Event::Scale(2.0));
        assert!(state.error().is_some());
        state.handle(Event::ErrorDismissed);
        assert!(state.error().is_none());
        Ok(())
    }

    #[test]
    fn test_handle_second_photo_replaces_the_first_once_read() -> Result<(), Box<dyn StdError>> {
        let (mut state, first) = with_photo()?;
        let second = open(&mut state, "second.raf")?;
        state.handle(Event::Read(second, Ok(raw_photo()?)));
        assert_eq!(state.photo_name(), Some("second.raf"));
        assert!(state.warnings().is_empty());
        // Results for the first photo come too late.
        assert!(
            state
                .handle(Event::Developed(first, finished(60, 40, &[])))
                .is_none()
        );
        assert!(matches!(state.content(), Content::Busy(_)));
        Ok(())
    }

    #[test]
    fn test_handle_only_the_last_file_chosen_opens() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        let first = open(&mut state, "first.raf")?;
        let second = open(&mut state, "second.raf")?;
        assert!(state.handle(Event::Read(first, Ok(raw_photo()?))).is_none());
        assert!(
            state
                .handle(Event::Read(first, Err("late".into())))
                .is_none()
        );
        assert!(state.error().is_none());
        assert!(
            state
                .handle(Event::Read(second, Ok(raw_photo()?)))
                .is_some()
        );
        assert_eq!(state.photo_name(), Some("second.raf"));
        Ok(())
    }

    #[test]
    fn test_handle_of_several_dropped_files_opens_the_first() -> Result<(), Box<dyn StdError>> {
        let (mut state, _) = with_photo()?;
        for _ in 0..3 {
            state.handle(Event::Hovered);
        }
        let action = state.handle(Event::Dropped("a/one.raf".into()));
        let Some(Action::Read(id, path)) = action else {
            return Err("nothing to read".into());
        };
        assert_eq!(path, Path::new("a/one.raf"));
        assert!(state.handle(Event::Dropped("a/two.raf".into())).is_none());
        assert!(state.handle(Event::Dropped("a/three.raf".into())).is_none());
        state.handle(Event::Read(id, Ok(raw_photo()?)));
        let warning =
            "Only one file can be opened at a time, so these were left out: two.raf, three.raf.";
        assert_eq!(state.warnings(), [warning]);
        // The next drop is one of its own.
        state.handle(Event::Hovered);
        let action = state.handle(Event::Dropped("four.raf".into()));
        assert!(matches!(action, Some(Action::Read(..))));
        assert!(state.warnings().is_empty());
        Ok(())
    }

    #[test]
    fn test_handle_of_several_files_from_the_system_opens_the_first()
    -> Result<(), Box<dyn StdError>> {
        let (mut state, _) = with_photo()?;
        assert!(state.handle(Event::OpenedTogether(Vec::new())).is_none());
        let files = ["a/bad.raf", "a/two.raf", "a/three.raf"];
        let action = state.handle(Event::OpenedTogether(files.map(PathBuf::from).into()));
        let Some(Action::Read(id, path)) = action else {
            return Err("nothing to read".into());
        };
        assert_eq!(path, Path::new("a/bad.raf"));
        state.handle(Event::Read(id, Err("damaged".into())));
        // The photo that was open stays.
        assert_eq!(state.photo_name(), Some("first.raf"));
        assert_eq!(
            state.error().map(|error| error.file.as_str()),
            Some("bad.raf")
        );
        let warnings = state.warnings();
        assert!(
            warnings[0].ends_with("left out: two.raf, three.raf."),
            "{warnings:?}"
        );
        // A single file leaves nothing out.
        state.handle(Event::OpenedTogether(vec!["one.raf".into()]));
        assert!(!state.warnings()[0].contains("left out"));
        Ok(())
    }

    #[test]
    fn test_handle_warnings_stay_until_dismissed() -> Result<(), Box<dyn StdError>> {
        let (mut state, _) = with_photo()?;
        state.handle(Event::Room(10.0, 10.0));
        assert!(!state.warnings().is_empty());
        state.handle(Event::WarningsDismissed);
        assert!(state.warnings().is_empty());
        Ok(())
    }

    #[test]
    fn test_handle_close_closes_the_photo_then_the_window() -> Result<(), Box<dyn StdError>> {
        let (mut state, id) = with_photo()?;
        assert!(state.handle(Event::Close).is_none());
        assert!(matches!(state.content(), Content::Empty));
        assert!(state.photo_name().is_none() && state.warnings().is_empty());
        assert!(state.handle(Event::Reduced(id, None)).is_none());
        assert!(matches!(state.handle(Event::Close), Some(Action::Quit)));
        Ok(())
    }

    #[test]
    fn test_handle_quitting_is_answered_at_once_with_nothing_pending()
    -> Result<(), Box<dyn StdError>> {
        // An open photo that was only looked at has nothing to lose.
        let (mut state, _) = with_photo()?;
        let answer = state.handle(Event::QuitAsked);
        assert!(matches!(answer, Some(Action::AnswerQuit(true))));
        let (mut state, _) = with_photo()?;
        let answer = state.handle(Event::CloseWindow);
        assert!(matches!(answer, Some(Action::Quit)));
        Ok(())
    }

    #[test]
    fn test_handle_close_abandons_a_file_being_read() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        let id = open(&mut state, "first.raf")?;
        assert!(state.handle(Event::Close).is_none());
        assert!(state.handle(Event::Read(id, Ok(raw_photo()?))).is_none());
        assert!(matches!(state.content(), Content::Empty));
        Ok(())
    }

    #[test]
    fn test_handle_shows_one_dialog_at_a_time() {
        let mut state = State::new();
        assert!(matches!(
            state.handle(Event::ChooseFile),
            Some(Action::ChooseFile)
        ));
        assert!(state.handle(Event::ChooseFile).is_none());
        assert!(state.handle(Event::Chosen(None)).is_none());
        assert!(matches!(state.content(), Content::Empty));
        assert!(matches!(
            state.handle(Event::ChooseFile),
            Some(Action::ChooseFile)
        ));
        let chosen = state.handle(Event::Chosen(Some("first.raf".into())));
        assert!(matches!(chosen, Some(Action::Read(..))));
    }

    #[test]
    fn test_handle_escape_closes_the_menu_before_an_error() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        let id = open(&mut state, "bad.raf")?;
        state.handle(Event::Read(id, Err("damaged".into())));
        state.handle(Event::MenuToggled);
        state.handle(Event::Escaped);
        assert!(!state.is_menu_open() && state.error().is_some());
        state.handle(Event::Escaped);
        assert!(state.error().is_none());
        Ok(())
    }

    #[test]
    fn test_handle_follows_the_size_and_scale_of_the_window() -> Result<(), Box<dyn StdError>> {
        let (mut state, _) = with_photo()?;
        let larger = state.handle(Event::Room(200.0, 150.0));
        // Stretched until the picture for the new size is ready. Changes meanwhile wait.
        assert_eq!(shown(&state), Some([(300, 200), (400, 267)]));
        assert!(state.handle(Event::Room(100.0, 150.0)).is_none());
        let last = reduce(&mut state, larger)?;
        assert!(reduce(&mut state, last)?.is_none());
        assert_eq!(shown(&state), Some([(200, 133); 2]));
        // Back at a size that it has, and on a screen with another density.
        assert!(state.handle(Event::Room(100.0, 150.0)).is_none());
        let coarser = state.handle(Event::Scale(1.0));
        reduce(&mut state, coarser)?;
        assert_eq!(shown(&state), Some([(100, 67); 2]));
        // Never larger than the photo.
        let huge = state.handle(Event::Room(5000.0, 5000.0));
        reduce(&mut state, huge)?;
        assert_eq!(shown(&state), Some([(600, 400); 2]));
        Ok(())
    }

    #[test]
    fn test_handle_failure_while_developing_is_an_error() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        let id = open(&mut state, "first.raf")?;
        state.handle(Event::Read(id, Ok(raw_photo()?)));
        state.handle(Event::Developed(id, Err("something went wrong".into())));
        assert_eq!(
            state.error().map(|error| error.file.as_str()),
            Some("first.raf")
        );
        assert!(matches!(state.content(), Content::Empty));
        Ok(())
    }

    mod projects;
}
