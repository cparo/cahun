//! What the window shows, and how it changes. Nothing here draws, waits or reads a file, so all of it can be
//! tested without a window.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use editor_core::compose::{Guide, Ratio};
use editor_core::develop::{SensorStage, Warning};
use editor_core::export::{ChromaSubsampling, ExportFormat};
use editor_core::frame::{Frame, Framing};
use editor_core::histogram::Histogram;
use editor_core::image::{Image, LinearSrgb};
use editor_core::placing::Grip;
use editor_core::preview::{KeptImages, KeptStage};
use editor_core::sensor::SensorValues;
use editor_core::snapshot::Snapshot;
use editor_core::state::{State as PhotoState, Step};
use editor_core::white_balance::Light;
use editor_core::workers::{AbandonSwitch, RightOfWay, Workers};

use crate::compose_view::{ComposeView, Hand};
use crate::curve_pointer::Place;
use crate::editing::{Editing, Save};
use crate::exporting::{ExportPanel, Exporting};
use crate::files::{
    CheckedPreset, ChosenPlace, Export, NewPreset, OpenPhoto, Opened, PresetFile, PresetList,
    PresetProblem, PresetSaveError, Project, RawPhoto, SaveError, Source, StartError,
    WantedSnapshot,
};
use crate::kinds::{self, NewEdit};
use crate::numbers::Number;
use crate::picture::Picture;
use crate::presets::{PresetItem, Presets, StartingPreset};
use crate::previews::{Job, Previews, Sides, Size, Ticket, Wanted};
use crate::rendering::{
    ExactWork, Finished, Left, LeftDone, LeftWork, Look, QuickDone, QuickWork, ReduceWork, Reduced,
    StepPictures,
};
use crate::strip::{NEXT_WIDTH, Scroll, Strip, StripStep, WHOLE, next_waiting, step_at};
use crate::wipe::{Labels, Wipe};
use crate::zoom::{Level, Zoom, physical_room};

mod composing;
mod faults;
mod preset_saving;
mod presets;
mod snapshots;

use composing::Composing;
use faults::{Asked, Decision};
pub use faults::{FaultEvent, FaultQuestion, Remedy};
pub use preset_saving::CommentsQuestion;
use preset_saving::PresetSaving;
use snapshots::SnapshotStep;
pub use snapshots::{SnapshotDialog, SnapshotEvent, shown_name};

/// The most memory that everything kept for an open photo may take, in bytes: 2 GB.
const MAX_KEPT: usize = 2_000_000_000;

/// Tells one opened file from the next, so that a late result for an earlier one is ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PhotoId(u64);

/// A menu in the bar at the top of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    /// What to do with the file.
    File,
    /// What to do with the edits.
    Edit,
    /// How large to show the photo.
    Zoom,
}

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
    /// The user pressed the name of this menu.
    MenuToggled(Menu),
    /// The user wants nothing of what goes on: an edit or a part of a curve being dragged, an open menu, an error, the
    /// white balance picker, a number that was typed, or else the selected point of a curve.
    Escaped,
    /// A file was read, or says what is wrong with it.
    Read(PhotoId, Result<Opened, String>),
    /// The user did this about what is faulty in the project that is being opened.
    ProjectFaults(PhotoId, FaultEvent),
    /// The preset that the raw file opens with was read, if there is one.
    StartingPresetRead(PhotoId, StartingPreset),
    /// The user opened the preset selector.
    PresetsOpened,
    /// The presets folder was read, or says why not.
    PresetsListed(Result<PresetList, String>),
    /// The user chose this in the preset selector.
    PresetPicked(PresetItem),
    /// The user wants to apply a preset to the open project.
    PresetAsked,
    /// The dialog for choosing a preset was closed, with the file chosen in it, if any.
    PresetChosen(PhotoId, Option<PathBuf>),
    /// This preset was read, or says why it cannot be used.
    PresetRead(PhotoId, PathBuf, Result<CheckedPreset, PresetProblem>),
    /// The user wants to use the faulty preset without its faulty parts, or else not at all.
    FaultsSkipped(bool),
    /// The user wants to save a preset made from the open project.
    PresetSaveAsked,
    /// The dialog for that was closed, with the place chosen in it, if any.
    PresetPlaceChosen(PhotoId, Option<ChosenPlace>),
    /// The preset was saved, or says why not.
    PresetSaved(Result<(), PresetSaveError>),
    /// The user wants to replace the preset and lose its comments, or else not to save the new one.
    CommentsAnswered(bool),
    /// The last preset used was kept, or says why not.
    PresetRemembered(Result<(), String>),
    /// The user wants to see the presets folder.
    PresetsFolderAsked,
    /// The system shows it, or says why not.
    PresetsFolderShown(Result<(), String>),
    /// A photo was developed, or says why it could not be.
    Developed(PhotoId, Result<Finished, String>),
    /// A quick preview was made, if nothing went wrong, and ended at this time.
    QuickMade(PhotoId, Ticket, Option<QuickDone>, Instant),
    /// A finished image was made, or says why it could not be.
    ExactMade(PhotoId, Ticket, Result<Finished, String>),
    /// An exact preview was made from the finished image, if nothing went wrong.
    Reduced(PhotoId, Ticket, Option<Reduced>),
    /// The left side of the wipe was made for the finished image that is shown, if nothing went wrong.
    LeftMade(PhotoId, Ticket, Option<LeftDone>),
    /// The user wants to start a project for the raw file.
    StartProject,
    /// A project was started, or says why not.
    Started(PhotoId, Result<Arc<dyn Project>, StartError>),
    /// The dialog for where to save a project was closed, with the place chosen in it, if any.
    PlaceChosen(PhotoId, Option<ChosenPlace>),
    /// The slider of this number moved to this place.
    NumberMoved(Number, f32),
    /// A slider was let go.
    AdjustmentFinished,
    /// The field of this number now holds this.
    NumberTyped(Number, String),
    /// The user entered what the field holds.
    NumberEntered,
    /// The user turned the hot pixel fix on or off.
    HotPixelsFixed(bool),
    /// The user wants the white balance that the camera recorded.
    AsShotChosen,
    /// The user wants to pick a place in the photo for the white balance, or no longer.
    PickerToggled,
    /// The user clicked this column and row of the finished image with the picker.
    PlacePicked((usize, usize)),
    /// The pointer was pressed in the strip, this far from the left end of its visible part, in logical pixels.
    StripPressed(f32),
    /// It is held there now, and has been for this many seconds since the last of these events.
    StripHeld(f32, f32),
    /// It was let go there, or else outside the window, where it has no place.
    StripReleased(Option<f32>),
    /// The strip is this wide now, with the button beside it, in logical pixels.
    StripRoom(f32),
    /// The strip was scrolled to this place.
    StripScrolled(f32),
    /// The user wants to see the next edit that waits for them.
    NextWaitingAsked,
    /// The user wants to add this edit.
    EditAdded(NewEdit),
    /// The user wants to remove the selected edit.
    EditRemoved,
    /// The user wants to remove the selected point of a curve, or else the selected edit.
    Deleted,
    /// The pointer was pressed at this place of the curve's grid.
    CurvePressed(Place),
    /// It was moved there, and may have left the grid.
    CurveDragged(Place),
    /// It was let go there, or else outside the window, where it has no place.
    CurveReleased(Option<Place>),
    /// The user wants to remove the selected point of the curve.
    PointRemoved,
    /// The user split the handles of the selected point, or joined them.
    HandlesSplit(bool),
    /// The user let the selected curve fall, or no longer.
    FallingAllowed(bool),
    /// The pointer took hold of this part of a compose edit's frame, at this place in pixels of the picture shown.
    FramePressed(Grip, [f64; 2]),
    /// It was moved there, and may have left the picture.
    FrameDragged([f64; 2]),
    /// It was let go there, or else outside the window, where it has no place.
    FrameReleased(Option<[f64; 2]>),
    /// The user wants the protractor, or no longer.
    StraighteningToggled,
    /// The pointer took hold of this part of the protractor: to turn the photo, at this place in pixels of the screen from the pivot, or to
    /// move the pivot, at this place in pixels of the picture shown.
    ProtractorPressed(Hand, [f64; 2]),
    /// It was moved there, and may have left the picture.
    ProtractorDragged(Hand, [f64; 2]),
    /// It was let go there, or else outside the window, where it has no place.
    ProtractorReleased(Hand, Option<[f64; 2]>),
    /// The user wants the frame that is proposed.
    FrameUsed,
    /// The user chose this ratio for the frame.
    RatioChosen(Ratio),
    /// The field of the ratio now holds this. It counts once it is entered ([`Event::NumberEntered`]).
    RatioTyped(String),
    /// The user wants a lying frame to stand, or a standing one to lie.
    RatioSwapped,
    /// The user chose this guide to be drawn over the frame.
    GuideChosen(Guide),
    /// The user wants the photo turned by 90 degrees, clockwise if this is true.
    QuarterTurned(bool),
    /// The user turned the selected edit on or off.
    EditEnabled(bool),
    /// The user wants to take the last change back.
    Undo,
    /// The same while they type in a field, where it must not change the chain.
    UndoTyping,
    /// The user wants to make the change again that was undone last.
    Redo,
    /// The user wants to save the project now.
    Save,
    /// The project was saved, or says why not. If it went to another file, this has the project there.
    Saved(PhotoId, Result<Option<Arc<dyn Project>>, SaveError>),
    /// The user wants to save the project whatever somebody else did to its file.
    SaveAnyway,
    /// The user wants to save the project in another file, as the answer to the question or to the warning about a failed save.
    SaveElsewhere,
    /// The user wants to save the project in another file, and go on there.
    SaveAsAsked,
    /// Something about the project's snapshots.
    Snapshot(SnapshotEvent),
    /// The user wants to close the photo although it is not saved.
    CloseWithoutSaving,
    /// The user wants none of the ways to go on that were offered.
    QuestionCancelled,
    /// The user wants to export the photo, and first sees the panel with the settings for that.
    ExportAsked,
    /// The user chose this format in the export panel.
    FormatChosen(ExportFormat),
    /// The user chose how much detail in colors JPEG files keep.
    SubsamplingChosen(ChromaSubsampling),
    /// The user is done with the export panel, and wants to say where the export goes.
    ExportPlaceAsked,
    /// The dialog for that was closed, with the place chosen in it, if any.
    ExportPlaceChosen(PhotoId, Option<ChosenPlace>),
    /// The user wants nothing more of the export panel.
    ExportPanelClosed,
    /// The user does not want the export that is running.
    ExportCancelled,
    /// The export has ended, or says why there is none.
    Exported(PhotoId, Result<(), String>),
    /// The user wants to see the photo at this level.
    ZoomedTo(Level),
    /// The user wants to see it at the next larger level, or else the next smaller one.
    ZoomStepped(bool),
    /// The photo is to move this far to the right and down, in logical pixels.
    PhotoDragged(f32, f32),
    /// The same in physical pixels.
    PhotoScrolled(f32, f32),
    /// The user moved the wipe's line to this place.
    WipeMoved(Wipe),
    /// The user took hold of the wipe's line.
    WipeHeld,
    /// The user let go of it at this time.
    WipeReleased(Instant),
    /// The labels of the wipe have been there for long enough since then.
    WipeLabelsOver,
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
    /// Read the last preset used, which is this one if that is known already: [`Event::StartingPresetRead`].
    ReadStartingPreset(PhotoId, Option<Option<PathBuf>>),
    /// Show the system's dialog for choosing a preset, in the presets folder if this says so: [`Event::PresetChosen`].
    ChoosePreset(PhotoId, bool),
    /// Read and check the preset: [`Event::PresetRead`].
    ReadPreset(PhotoId, PathBuf),
    /// Show the system's dialog for where to save a preset made from the project at this place:
    /// [`Event::PresetPlaceChosen`].
    ChoosePresetPlace(PhotoId, PathBuf),
    /// Save this preset, which was made from this project: [`Event::PresetSaved`].
    SavePreset(Arc<dyn Project>, NewPreset),
    /// Read the presets folder: [`Event::PresetsListed`].
    ListPresets,
    /// Keep that this preset, or none, was used last: [`Event::PresetRemembered`].
    RememberPreset(Option<PathBuf>),
    /// Show the presets folder in the system's file manager: [`Event::PresetsFolderShown`].
    ShowPresetsFolder,
    /// Develop the photo that was just opened: [`Event::Developed`].
    Develop(PhotoId, ExactWork),
    /// Make a quick preview: [`Event::QuickMade`].
    MakeQuick(PhotoId, Ticket, QuickWork),
    /// Make the finished image again, with its exact preview: [`Event::ExactMade`]. The switch abandons it.
    MakeExact(PhotoId, Ticket, ExactWork, AbandonSwitch),
    /// Make the exact preview from the finished image: [`Event::Reduced`]. The switch abandons it.
    Reduce(PhotoId, Ticket, ReduceWork, AbandonSwitch),
    /// Make only the left side of the wipe: [`Event::LeftMade`]. The switch abandons it.
    MakeLeft(PhotoId, Ticket, LeftWork, AbandonSwitch),
    /// Start a project with this state, at this place if there is one: [`Event::Started`].
    Start(PhotoId, Arc<dyn RawPhoto>, PhotoState, Option<ChosenPlace>),
    /// Save the project: [`Event::Saved`].
    Save(PhotoId, Save),
    /// Find out what time it is: [`SnapshotEvent::Timed`].
    TellTime(PhotoId),
    /// Put the cursor into the field for the name of a snapshot, with all of the name selected.
    TypeSnapshotName,
    /// Scroll the list of snapshots to this place, in logical pixels: [`SnapshotEvent::Scrolled`].
    ScrollSnapshots(f32),
    /// Read this snapshot of this project: [`SnapshotEvent::Read`].
    ReadSnapshot(PhotoId, Arc<dyn Project>, WantedSnapshot),
    /// Show the system's dialog for where to export the photo from this file, in this format:
    /// [`Event::ExportPlaceChosen`].
    ChooseExport(PhotoId, PathBuf, ExportFormat),
    /// Export the photo: [`Event::Exported`].
    Export(PhotoId, Arc<dyn OpenPhoto>, Export),
    /// Scroll the strip to this place, in logical pixels: [`Event::StripScrolled`].
    ScrollStrip(f32),
    /// Close the window, which ends the program.
    Quit,
    /// Tell the system whether it may end the program, as it asked to.
    AnswerQuit(bool),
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
    menu: Option<Menu>,
    /// Which part of the strip is visible. Its width is right after [`fit_strip`](Self::fit_strip).
    scroll: Scroll,
    /// How wide the strip is, with the button beside it, in logical pixels.
    strip_width: f32,
    /// Whether the strip scrolls because an edit is dragged to one of its ends.
    is_pulled: bool,
    /// Whether the photo is to close, once nothing is pending.
    is_closing: bool,
    /// Who ends the program once nothing is pending, if the program is to end.
    quitting: Option<Quitting>,
    /// The export that is running, if any.
    exporting: Option<Exporting>,
    /// The preset that is being saved, if any.
    preset_saving: Option<PresetSaving>,
    /// Quick previews have it, and exports wait meanwhile.
    right_of_way: RightOfWay,
    presets: Presets,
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
    /// Empty until it was read, and until the user has decided what to do about its faults.
    read: Option<Opened>,
    /// What was read, while the user is to say what to do about its faults.
    asking: Option<Box<Asked<Opened>>>,
    /// What they said.
    decision: Option<Decision>,
}

/// The open photo.
#[derive(Debug)]
struct Photo {
    id: PhotoId,
    /// The name of its file.
    name: String,
    file: PhotoFile,
    /// What its raw file recorded.
    sensor: Arc<SensorValues>,
    /// Whether developing it has begun. A raw file waits for its preset.
    has_begun: bool,
    /// Empty until the photo is developed.
    developed: Option<Developed>,
    /// The preset that is being chosen for it, if any.
    preset_step: PresetStep,
    /// What the user does with its snapshots.
    snapshot_step: SnapshotStep,
    /// The sensor stage of the last preset or snapshot it was given, until the warnings about that are shown.
    unchecked_stage: Option<SensorStage>,
    /// How large it is shown, and which part of it.
    zoom: Zoom,
    /// The same while a compose edit is in use.
    composing: Composing,
    /// Where the line of the wipe is, also while it is hidden.
    wipe: Wipe,
    /// The export panel, while it is shown.
    export_panel: Option<ExportPanel>,
    /// When its labels show. They are hidden with the line.
    labels: Labels,
}

/// What is kept of a photo once it is developed.
#[derive(Debug)]
struct Developed {
    /// What is kept of the sensor stage.
    stage: Arc<KeptStage>,
    /// The finished image, with the edits of the last exact preview.
    finished: Arc<Image<LinearSrgb>>,
    /// Its frame.
    frame: Frame,
    /// The full-size image after a step, with how it looks, if one was needed for the left side of the wipe. It is made
    /// again if it is missing, so dropping it only costs time.
    left: Option<(Look, Arc<Image<LinearSrgb>>)>,
    /// The strip's pictures, made with it.
    steps: StepPictures,
    /// The reduced images that quick previews start from. Empty while one is being made, which has them.
    kept: Option<KeptImages>,
    previews: Previews<Look, Arc<Picture>>,
}

/// What the open photo came from.
#[derive(Debug)]
enum PhotoFile {
    Raw(Box<RawFile>),
    Project(Box<Editing>),
}

/// How far choosing a preset has come.
#[derive(Debug)]
enum PresetStep {
    /// None is being chosen.
    Idle,
    /// The one that the raw file opens with is being read.
    Starting,
    /// This one is being read.
    Reading(PathBuf),
    /// This one has mistakes, and the user is to say what to do about them.
    Asking(Box<CheckedPreset>),
}

/// A raw file without a project.
#[derive(Debug)]
struct RawFile {
    path: PathBuf,
    raw: Arc<dyn RawPhoto>,
    /// The project that it already has, if any.
    project: Option<PathBuf>,
    /// The preset that the selector shows. `None` for none.
    preset: Option<PresetFile>,
    /// The state that the photo is shown with, and a project starts with.
    state: PhotoState,
    /// The step that the user has selected.
    selected: Step,
    /// Whether a project is being started.
    is_starting: bool,
    /// Why the last attempt failed.
    problem: Option<String>,
}

/// What the opening panel shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpeningPanel<'a> {
    /// What the preset selector offers.
    pub presets: &'a [PresetItem],
    /// What it shows.
    pub preset: PresetItem,
    /// What to say about what it offers, if anything.
    pub presets_note: Option<String>,
    /// Whether they can start a project now.
    pub can_start: bool,
    /// The project that the raw file already has, if any.
    pub project: Option<PathBuf>,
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

/// A question about a preset with mistakes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetQuestion<'a> {
    /// The name of its file.
    pub file: String,
    /// What is faulty, each in words for the user.
    pub mistakes: &'a [String],
}

/// What could not be done with a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// It could not be opened.
    Opening,
    /// It is open, and no project could be started for it.
    Starting,
    /// It was to be the image file of an export, and was not created.
    Exporting,
    /// It is a preset of which no part can be used.
    UsingPreset,
    /// It was to be a preset, and was not saved.
    SavingPreset,
    /// It was to be a copy of the open project, and was not saved.
    SavingAs,
    /// It is open, and no snapshot could be taken of it.
    TakingSnapshot,
    /// It is the name of a snapshot, which could not be restored.
    RestoringSnapshot,
    /// It is the presets folder, which could not be shown.
    ShowingPresets,
}

/// Something that could not be done with a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The name of the file, or of the snapshot.
    pub file: String,
    /// What is wrong, as a whole sentence.
    pub problem: String,
    /// What could not be done.
    pub failure: Failure,
}

impl Error {
    /// This problem with a file, worded to follow other words.
    fn new(failure: Failure, file: String, problem: &str) -> Self {
        Self {
            file,
            problem: sentence(problem),
            failure,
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
    /// The photo.
    Photo(ShownPhoto),
}

/// How to draw the photo.
#[derive(Debug, Clone)]
pub struct ShownPhoto {
    /// The pictures of it, each over those before it. The last can have only a part of it.
    pub pictures: Vec<Sides<Arc<Picture>>>,
    /// Where the line of the wipe is. `None` while it is hidden, and only the right sides are to be drawn.
    pub wipe: Option<Wipe>,
    /// When the labels of the wipe show.
    pub labels: Labels,
    /// Where the label of each side is now, by its top left corner in logical pixels. `None` for one that is hidden.
    pub label_places: [Option<(f32, f32)>; 2],
    /// The width and height of the finished image at full size: those of its frame.
    pub full: Size,
    /// How large it is shown, and which part of it.
    pub zoom: Zoom,
    /// Whether some of it is out of view.
    pub can_move: bool,
    /// How many physical pixels wide a logical one is.
    pub scale: f32,
    /// Whether a click picks a place for the white balance.
    pub is_picking: bool,
    /// What lies over it while a compose edit is in use.
    pub compose: Option<Box<ComposeView>>,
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
            menu: None,
            scroll: Scroll::default(),
            strip_width: 0.0,
            is_pulled: false,
            is_closing: false,
            quitting: None,
            exporting: None,
            preset_saving: None,
            right_of_way: RightOfWay::default(),
            presets: Presets::default(),
            saves: 0,
            room: (0.0, 0.0),
            scale: 1.0,
        }
    }

    /// Takes in what happened, and gives the work to do next.
    pub fn handle(&mut self, event: Event) -> Option<Action> {
        match event {
            Event::ChooseFile => {
                self.menu = None;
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
                self.menu = None;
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
            Event::MenuToggled(menu) => {
                self.menu = (self.menu != Some(menu)).then_some(menu);
            }
            Event::Escaped => {
                if self.editing_mut().is_some_and(Editing::cancel_drag)
                    || self.editing_mut().is_some_and(Editing::cancel_curve)
                    || self.editing_mut().is_some_and(Editing::cancel_frame)
                    || self.editing_mut().is_some_and(Editing::cancel_protractor)
                    || self.menu.take().is_some()
                {
                    return None;
                }
                if self.question().is_some() {
                    self.cancel_question();
                } else if self.cancel_project_faults() {
                    return None;
                } else if self.comments_question().is_some() {
                    return self.answer_comments(false);
                } else if self.preset_question().is_some() {
                    return self.answer_preset(false);
                } else if self.is_in_snapshots() {
                    return self.cancel_snapshots();
                } else if let Some(photo) = self.photo.as_mut()
                    && let Some(panel) = &mut photo.export_panel
                {
                    if !panel.clear_typed() {
                        photo.export_panel = None;
                    }
                } else if self.error.take().is_none() {
                    let editing = self.editing_mut()?;
                    if !editing.cancel_picker() && !editing.clear_typed() {
                        editing.deselect_point();
                    }
                }
            }
            Event::Read(id, result) => {
                let opening = self.opening.as_mut().filter(|opening| opening.id == id)?;
                match result {
                    Ok(opened) => {
                        opening.was_read(opened);
                        if opening.read.is_some() {
                            self.finish_adjustments();
                            return self.leave();
                        }
                        self.menu = None;
                    }
                    Err(problem) => {
                        self.error =
                            Some(Error::new(Failure::Opening, name(&opening.path), &problem));
                        self.opening = None;
                    }
                }
            }
            Event::ProjectFaults(id, event) => return self.handle_project_faults(id, event),
            Event::StartingPresetRead(id, starting) => {
                return self.starting_preset_read(id, starting);
            }
            Event::PresetsOpened => self.presets.refresh(),
            Event::PresetsListed(list) => {
                let chosen = match self.photo.as_ref().map(|photo| &photo.file) {
                    Some(PhotoFile::Raw(raw)) => raw.preset.as_ref(),
                    _ => None,
                };
                self.presets.listed(list, chosen);
            }
            Event::PresetPicked(item) => return self.pick_preset(item),
            Event::PresetAsked => {
                self.menu = None;
                return self.can_apply_preset().then(|| self.choose_preset(true))?;
            }
            Event::PresetChosen(id, path) => {
                self.is_choosing = false;
                self.photo_mut(id)?;
                return self.read_preset(path?);
            }
            Event::PresetRead(id, path, preset) => self.preset_read(id, &path, preset)?,
            Event::FaultsSkipped(skip) => return self.answer_preset(skip),
            Event::PresetSaveAsked => {
                self.menu = None;
                return self.choose_preset_place();
            }
            Event::PresetPlaceChosen(id, place) => {
                self.is_choosing = false;
                return self.save_preset(id, place?);
            }
            Event::PresetSaved(result) => return self.preset_saved(result),
            Event::CommentsAnswered(may_lose) => return self.answer_comments(may_lose),
            Event::PresetRemembered(result) => {
                self.presets.remembered();
                if let Err(problem) = result {
                    let words = "the last preset used could not be remembered";
                    self.warnings.push(format!("{words}: {problem}"));
                }
                return self.leave();
            }
            Event::PresetsFolderAsked => {
                self.menu = None;
                return Some(Action::ShowPresetsFolder);
            }
            Event::PresetsFolderShown(result) => {
                let problem = result.err()?;
                let error = Error::new(Failure::ShowingPresets, String::new(), &problem);
                self.error = Some(error);
            }
            Event::Developed(id, result) => {
                let photo = self.photo_mut(id)?;
                match result {
                    Ok(finished) => {
                        let warnings = warnings_of(&finished.stage);
                        photo.developed = Some(Developed {
                            stage: finished.stage,
                            finished: finished.image,
                            frame: finished.frame,
                            left: None,
                            steps: finished.steps,
                            kept: Some(KeptImages::default()),
                            // Anything that has changed since it was opened is drawn next.
                            previews: Previews::new(finished.look),
                        });
                        self.warnings.extend(warnings);
                    }
                    Err(problem) => {
                        // A project that was changed already is saved first.
                        let error = Error::new(Failure::Opening, photo.name.clone(), &problem);
                        self.is_closing = true;
                        let next = self.leave();
                        self.error = Some(error);
                        return next;
                    }
                }
            }
            Event::QuickMade(id, ticket, done, ended) => {
                let developed = self.developed_mut(id)?;
                let (kept, pictures, stage) = match done {
                    Some(done) => (done.kept, Some(done.pictures), Some(done.stage)),
                    // Without one, the last stays. What was kept is made again when it is needed.
                    None => (KeptImages::default(), None, None),
                };
                developed.kept = Some(kept);
                if developed.previews.quick_ended(ticket, pictures, ended) {
                    let last = stage.map(|stage| std::mem::replace(&mut developed.stage, stage));
                    self.update_warnings(last);
                }
            }
            Event::ExactMade(id, ticket, result) => {
                let wanted = self.photo.as_ref().and_then(Photo::left_look);
                let developed = self.developed_mut(id)?;
                let pictures = result.as_ref().map(|finished| {
                    let left = finished.left.as_ref();
                    let left = left.map(|left| Arc::clone(&left.picture));
                    let right = finished.picture.clone()?;
                    Some(Sides { left, right })
                });
                if !developed
                    .previews
                    .exact_ended(ticket, pictures.map_err(|_| ()))
                {
                    return None;
                }
                match result {
                    Ok(finished) => {
                        // If none was made, the last one may still be the one to have.
                        match finished.left {
                            Some(left) => developed.keep_left(left),
                            None => {
                                let kept = developed.left.take();
                                developed.left =
                                    kept.filter(|(look, _)| wanted.as_ref() == Some(look));
                            }
                        }
                        developed.finished = finished.image;
                        developed.frame = finished.frame;
                        developed.steps = finished.steps;
                        let last = std::mem::replace(&mut developed.stage, finished.stage);
                        self.update_warnings(Some(last));
                    }
                    // The edits are kept and saved all the same.
                    Err(problem) => {
                        let warning = format!("the photo could not be drawn again: {problem}");
                        self.warnings.push(warning);
                    }
                }
            }
            Event::Reduced(id, ticket, reduced) => {
                // Without one, the last stays.
                let pictures = reduced.as_ref().ok_or(()).map(|reduced| {
                    let left = reduced.left.as_ref();
                    let left = left.map(|done| Arc::clone(&done.left.picture));
                    let right = Arc::clone(&reduced.picture);
                    Some(Sides { left, right })
                });
                let previews = &mut self.developed_mut(id)?.previews;
                if previews.exact_ended(ticket, pictures) {
                    self.take_left(id, reduced?.left?)?;
                }
            }
            Event::LeftMade(id, ticket, done) => {
                let picture = done.as_ref().map(|done| Arc::clone(&done.left.picture));
                let previews = &mut self.developed_mut(id)?.previews;
                if previews.left_ended(ticket, picture) {
                    self.take_left(id, done?)?;
                }
            }
            Event::StartProject => return self.start(None),
            Event::Started(id, result) => {
                let is_leaving = self.is_leaving();
                let photo = self.photo_mut(id)?;
                let as_shot = light_as_shot(&photo.sensor);
                let framing = photo.framing();
                let PhotoFile::Raw(raw) = &mut photo.file else {
                    return None;
                };
                raw.is_starting = false;
                match result {
                    Ok(project) => {
                        let preset = raw.preset.take().map(|file| file.path);
                        photo.name = name(&project.path());
                        let (state, selected) = (raw.state.clone(), raw.selected);
                        let editing = Editing::new(project, state, as_shot, framing, selected);
                        photo.file = PhotoFile::Project(Box::new(editing));
                        self.presets.used(preset);
                    }
                    // Nothing was edited yet, so nothing is lost without a project.
                    Err(_) if is_leaving => {}
                    Err(StartError::Place(problem)) => {
                        raw.problem = Some(sentence(&problem));
                        return self.choose_place();
                    }
                    Err(StartError::Other(problem)) => {
                        let name = photo.name.clone();
                        self.error = Some(Error::new(Failure::Starting, name, &problem));
                    }
                }
                return self.leave();
            }
            Event::PlaceChosen(id, place) => {
                self.is_choosing = false;
                let place = place?;
                if let PhotoFile::Raw(_) = self.photo_mut(id)?.file {
                    return self.start(Some(place));
                }
                self.error
                    .take_if(|error| error.failure == Failure::SavingAs);
                // What is not finished yet goes only there.
                self.finish_adjustments();
                self.editing_mut()?.save_at(place);
            }
            Event::NumberMoved(Number::JpegQuality, place) => {
                self.export_panel_mut()?.move_quality(place);
            }
            Event::NumberMoved(number, place) => self.editing_mut()?.move_number(number, place),
            Event::AdjustmentFinished => {
                self.keep_export_settings();
                let editing = self.editing_mut()?;
                // A key that ends the movement of a slider does not let go of what the pointer holds.
                if !editing.is_holding_curve()
                    && !editing.is_holding_frame()
                    && !editing.is_holding_protractor()
                {
                    editing.finish();
                }
            }
            Event::NumberTyped(Number::JpegQuality, text) => {
                self.export_panel_mut()?.type_quality(text);
            }
            Event::NumberTyped(number, text) => self.editing_mut()?.type_number(number, text),
            Event::NumberEntered => match self.export_panel_mut() {
                Some(panel) => {
                    panel.enter_typed();
                    self.keep_export_settings();
                }
                None => self.editing_mut()?.enter_typed(),
            },
            Event::HotPixelsFixed(enabled) => {
                self.change(|editing| editing.fix_hot_pixels(enabled))?;
            }
            Event::AsShotChosen => self.change(Editing::use_as_shot)?,
            Event::PickerToggled => self.editing_mut()?.toggle_picker(),
            Event::PlacePicked(place) => {
                let developed = self.photo.as_ref()?.developed.as_ref()?;
                // What is shown may still have the frame and the angle of earlier edits. The sensor stage has the whole upright photo.
                let frame = developed.shown_frame();
                let light = developed.stage.neutral_light(frame.photo_pixel(place));
                self.change(|editing| editing.pick(light))?;
            }
            Event::StripPressed(visible) => self.press_strip(visible)?,
            Event::StripHeld(visible, seconds) => self.hold_strip(visible, seconds)?,
            Event::StripReleased(visible) => {
                if let Some(visible) = visible {
                    self.hold_strip(visible, 0.0)?;
                }
                self.editing_mut()?.drop_edit();
            }
            Event::StripRoom(width) => self.strip_width = width,
            Event::StripScrolled(offset) => self.scroll.moved_to(offset),
            Event::NextWaitingAsked => {
                let file = &mut self.photo.as_mut()?.file;
                let next = next_waiting(&file.state().chain, file.selected())?;
                file.select(next);
                self.show_selected()?;
            }
            Event::EditAdded(new) => self.change(|editing| editing.add_edit(new.edit()))?,
            Event::EditRemoved => self.change(Editing::remove_edit)?,
            Event::Deleted => self.change(Editing::delete)?,
            Event::CurvePressed(at) => self.editing_mut()?.press_curve(at),
            Event::CurveDragged(at) => self.editing_mut()?.drag_curve(at),
            Event::CurveReleased(at) => {
                let editing = self.editing_mut()?;
                if let Some(at) = at {
                    editing.drag_curve(at);
                }
                editing.drop_curve();
            }
            Event::PointRemoved => self.change(Editing::remove_point)?,
            Event::HandlesSplit(split) => self.change(|editing| editing.split_handles(split))?,
            Event::FallingAllowed(allowed) => {
                self.change(|editing| editing.allow_falling(allowed))?;
            }
            Event::FramePressed(grip, at) => self.editing_mut()?.press_frame(grip, at),
            Event::FrameDragged(at) => self.editing_mut()?.drag_frame(at),
            Event::FrameReleased(at) => {
                let editing = self.editing_mut()?;
                if let Some(at) = at {
                    editing.drag_frame(at);
                }
                editing.drop_frame();
            }
            Event::StraighteningToggled => self.change(Editing::toggle_straightening)?,
            Event::ProtractorPressed(hand, at) => {
                let at = self.protractor_place(hand, at)?;
                self.editing_mut()?.press_protractor(hand, at);
            }
            Event::ProtractorDragged(hand, at) => {
                let at = self.protractor_place(hand, at)?;
                self.editing_mut()?.drag_protractor(hand, at);
            }
            Event::ProtractorReleased(hand, at) => {
                let at = at.and_then(|at| self.protractor_place(hand, at));
                let editing = self.editing_mut()?;
                if let Some(at) = at {
                    editing.drag_protractor(hand, at);
                }
                editing.drop_protractor();
            }
            Event::FrameUsed => self.change(Editing::use_frame)?,
            Event::RatioChosen(ratio) => self.change(|editing| editing.choose_ratio(ratio))?,
            Event::RatioTyped(text) => self.editing_mut()?.type_ratio(text),
            Event::RatioSwapped => self.change(Editing::swap_ratio)?,
            Event::GuideChosen(guide) => self.change(|editing| editing.choose_guide(guide))?,
            Event::QuarterTurned(clockwise) => {
                self.change(|editing| editing.turn_quarter(clockwise))?;
            }
            Event::EditEnabled(enabled) => self.change(|editing| editing.enable_edit(enabled))?,
            Event::Undo => self.change(Editing::undo)?,
            Event::UndoTyping => {
                match self.export_panel_mut() {
                    Some(panel) => panel.clear_typed(),
                    None => self.editing_mut()?.clear_typed(),
                };
            }
            Event::Redo => self.change(Editing::redo)?,
            Event::Save => {
                self.menu = None;
                let editing = self.editing_mut()?;
                editing.enter_typed();
                editing.save_now();
            }
            Event::Saved(id, result) => {
                self.saves += u64::from(result.is_ok());
                let photo = self.photo_mut(id)?;
                if let PhotoFile::Project(editing) = &mut photo.file {
                    let failed = editing.saved(result);
                    photo.name = name(&editing.project().path());
                    if let Some((place, problem)) = failed {
                        return self.fail(Error::new(Failure::SavingAs, name(&place), &problem));
                    }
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
            Event::SaveAsAsked => {
                self.menu = None;
                return self.can_save_as().then(|| self.choose_place())?;
            }
            Event::Snapshot(event) => return self.handle_snapshot(event),
            Event::CloseWithoutSaving => {
                if self.question()?.is_leaving {
                    self.photo = None;
                    return self.leave();
                }
            }
            Event::QuestionCancelled => self.cancel_question(),
            Event::ExportAsked => {
                self.menu = None;
                if self.can_export() {
                    self.finish_adjustments();
                    let photo = self.photo.as_mut()?;
                    photo.export_panel = Some(ExportPanel::new(photo.file.state().export));
                }
            }
            Event::FormatChosen(format) => {
                self.export_panel_mut()?.choose_format(format);
                self.keep_export_settings();
            }
            Event::SubsamplingChosen(subsampling) => {
                self.export_panel_mut()?.choose_subsampling(subsampling);
                self.keep_export_settings();
            }
            Event::ExportPlaceAsked => return self.choose_export(),
            Event::ExportPlaceChosen(id, place) => {
                self.is_choosing = false;
                return self.export(id, place?);
            }
            Event::ExportPanelClosed => {
                self.finish_adjustments();
                self.photo.as_mut()?.export_panel = None;
            }
            Event::ExportCancelled => self.exporting.as_ref()?.switch.abandon(),
            Event::Exported(id, result) => {
                let export = self.exporting.take_if(|export| export.photo == id)?;
                return self.export_ended(&export, result);
            }
            Event::ZoomedTo(level) => {
                self.menu = None;
                self.zoom(|zoom, full, room| zoom.zoom_to(level, full, room))?;
            }
            Event::ZoomStepped(is_in) => {
                self.menu = None;
                self.zoom(|zoom, full, room| zoom.step(is_in, full, room))?;
            }
            Event::PhotoDragged(right, down) => {
                let moved = (right * self.scale, down * self.scale);
                self.zoom(|zoom, full, room| zoom.move_by(moved, full, room))?;
            }
            Event::PhotoScrolled(right, down) => {
                self.zoom(|zoom, full, room| zoom.move_by((right, down), full, room))?;
            }
            Event::WipeMoved(wipe) => self.photo.as_mut()?.wipe = wipe,
            Event::WipeHeld => self.photo.as_mut()?.labels = Labels::Held,
            Event::WipeReleased(now) => self.photo.as_mut()?.labels = Labels::released(now),
            Event::WipeLabelsOver => {
                let labels = &mut self.photo.as_mut()?.labels;
                // The user may have taken the line again meanwhile.
                if *labels != Labels::Held {
                    *labels = Labels::Hidden;
                }
            }
            Event::Room(width, height) => self.room = (width, height),
            Event::Scale(scale) => self.scale = scale,
            Event::ErrorDismissed => self.error = None,
            Event::WarningsDismissed => {
                self.warnings.clear();
                self.left_out.clear();
            }
        }
        None
    }

    /// The work that is due now besides what [`handle`](Self::handle) gave: saving the project, and previews of its
    /// latest edits. To be called after each event, with the time.
    pub fn due(&mut self, now: Instant) -> Vec<Action> {
        let room = physical_room(self.room, self.scale);
        let scroll = self.scroll.take_wanted().map(Action::ScrollStrip);
        let list = self.presets.next_listing().then_some(Action::ListPresets);
        let last = self.presets.next_to_remember().map(Action::RememberPreset);
        let presets = list.into_iter().chain(last);
        let Some(photo) = &mut self.photo else {
            return presets.collect();
        };
        let save = photo.editing_mut().and_then(Editing::next_save);
        let save = save.map(|save| Action::Save(photo.id, save));
        scroll
            .into_iter()
            .chain(save)
            .chain(presets)
            .chain(photo.next_previews(room, now, &self.right_of_way))
            .collect()
    }

    /// The sensor stage was made again, and `last` is what was kept of it before. In the bar, the warnings about it are
    /// brought up to date. Those about noise are not added there while the user works: the controls that they
    /// concern have a note ([`noise_note`](Self::noise_note)), and a bar that comes and goes would move the photo.
    /// Once the sensor stage is that of a preset or a snapshot that the photo was just given, all warnings are added.
    fn update_warnings(&mut self, last: Option<Arc<KeptStage>>) {
        let Some(photo) = &mut self.photo else {
            return;
        };
        let developed = photo.developed.as_ref();
        if let Some(stage) = developed.map(|developed| &developed.stage)
            && photo
                .unchecked_stage
                .take_if(|settings| settings == stage.settings())
                .is_some()
        {
            let last = last.iter().flat_map(|last| warnings_of(last));
            let now = warnings_of(stage);
            let old: Vec<String> = last.chain(now.clone()).collect();
            self.warnings.retain(|warning| !old.contains(warning));
            self.warnings.extend(now);
            return;
        }
        let (Some(last), Some(developed)) = (last, developed) else {
            return;
        };
        let (last, now) = (last.warnings(), developed.stage.warnings());
        if last == now {
            return;
        }
        let is_about_method = |warning: &Warning| matches!(warning, Warning::OtherLayout(_));
        let is_shown = |warning: &Warning| self.warnings.contains(&warning.to_string());
        let has_noise = last
            .iter()
            .any(|one| !is_about_method(one) && is_shown(one));
        let add = now.iter().filter(|warning| {
            if last.contains(warning) {
                is_shown(warning)
            } else {
                is_about_method(warning) || has_noise
            }
        });
        let add: Vec<String> = add.map(ToString::to_string).collect();
        let old: Vec<String> = last.iter().map(ToString::to_string).collect();
        self.warnings.retain(|warning| !old.contains(warning));
        self.warnings.extend(add);
    }

    /// What to say beside the controls that depend on the photo's noise, if they have no effect.
    pub fn noise_note(&self) -> Option<&'static str> {
        let developed = self.photo.as_ref()?.developed.as_ref()?;
        developed
            .stage
            .warnings()
            .iter()
            .find_map(|warning| match warning {
                Warning::UnknownNoise(_) => {
                    Some("The noise in this photo cannot be measured, so this has no effect.")
                }
                Warning::StepsForOtherLayout(_) => {
                    Some("This photo's sensor is not an X-Trans one, so this has no effect.")
                }
                Warning::OtherLayout(_) => None,
            })
    }

    /// The lightness that reaches the selected tone curve, as of the last exact preview. `None` if another step is
    /// selected, or if there was no such curve yet.
    ///
    /// Patent condition (ADR-0092, ADR-0142): it may only be drawn, and never be used to make or change a curve.
    pub fn histogram(&self) -> Option<&Histogram> {
        let editing = self.editing()?;
        editing.curve()?;
        let Step::Edit(at) = editing.selected() else {
            return None;
        };
        let before = editing.state().chain.edits.iter().take(at);
        let applied = before.filter(|edit| edit.enabled).count();
        let developed = self.photo.as_ref()?.developed.as_ref()?;
        developed.steps.reaching(applied)
    }

    /// The open photo, if it is the one with this number.
    fn photo_mut(&mut self, id: PhotoId) -> Option<&mut Photo> {
        self.photo.as_mut().filter(|photo| photo.id == id)
    }

    /// What is kept of the open photo, if it is the one with this number and developed.
    fn developed_mut(&mut self, id: PhotoId) -> Option<&mut Developed> {
        self.photo_mut(id)?.developed.as_mut()
    }

    /// Keeps what was made for the left side of the wipe.
    fn take_left(&mut self, id: PhotoId, done: LeftDone) -> Option<()> {
        let developed = self.developed_mut(id)?;
        developed.keep_left(done.left);
        // It is another one only if the last quick preview had a sensor stage of its own.
        let last = std::mem::replace(&mut developed.stage, done.stage);
        self.update_warnings(Some(last));
        Some(())
    }

    /// The open project, if there is one.
    fn editing_mut(&mut self) -> Option<&mut Editing> {
        self.photo.as_mut()?.editing_mut()
    }

    /// Changes the open project's edits as the user asked, unless they are first to answer a question or are in the export
    /// panel, and shows the step that is selected then. `None` without a project.
    fn change(&mut self, change: impl FnOnce(&mut Editing)) -> Option<()> {
        self.menu = None;
        if self.question().is_some()
            || self.project_faults().is_some()
            || self.comments_question().is_some()
            || self.preset_question().is_some()
            || self.is_in_snapshots()
            || self.export_panel().is_some()
        {
            return None;
        }
        let editing = self.editing_mut()?;
        change(editing);
        self.show_selected()
    }

    /// Takes into account whether the button beside the strip leaves it less room. It comes and goes with the edits that wait.
    fn fit_strip(&mut self) {
        let waits = |photo: &Photo| photo.file.state().chain.waiting().next().is_some();
        let is_narrower = self.photo.as_ref().is_some_and(waits);
        let taken = if is_narrower { NEXT_WIDTH } else { 0.0 };
        self.scroll.resize((self.strip_width - taken).max(0.0));
    }

    /// Scrolls the strip to the selected step. `None` without a photo.
    fn show_selected(&mut self) -> Option<()> {
        self.fit_strip();
        let file = &self.photo.as_ref()?.file;
        let edits = file.state().chain.edits.len();
        self.scroll.show(file.selected(), edits);
        Some(())
    }

    /// Changes what is visible of the photo, given its full size and that of its area. `None` before it is developed.
    fn zoom(&mut self, change: impl FnOnce(&mut Zoom, Size, Size)) -> Option<()> {
        let room = physical_room(self.room, self.scale);
        let photo = self.photo.as_mut()?;
        let frame = photo.developed.as_ref()?.shown_frame();
        change(photo.zoom_mut(&frame)?, full_size(frame), room);
        Some(())
    }

    /// The place that the pointer has for this part of the protractor: from the pivot, or for the pivot itself in the photo.
    fn protractor_place(&self, hand: Hand, at: [f64; 2]) -> Option<[f64; 2]> {
        match hand {
            Hand::Turn => Some(at),
            Hand::Pivot => self.photo.as_ref()?.photo_place(at),
        }
    }

    /// The pointer was pressed this far into the visible part of the strip: selects the step there, and takes hold of
    /// it if it can be moved.
    fn press_strip(&mut self, visible: f32) -> Option<()> {
        self.fit_strip();
        let file = &mut self.photo.as_mut()?.file;
        let edits = file.state().chain.edits.len();
        let at = self.scroll.place(visible, edits);
        let step = step_at(at, edits)?;
        file.select(step);
        if let (PhotoFile::Project(editing), Step::Edit(edit)) = (file, step) {
            editing.hold_edit(edit, at);
        }
        Some(())
    }

    /// The pointer is held this far into the visible part of the strip, for so many seconds since the last time. An
    /// edit that it drags follows, and at the ends the strip scrolls.
    fn hold_strip(&mut self, visible: f32, seconds: f32) -> Option<()> {
        self.is_pulled = false;
        self.fit_strip();
        let PhotoFile::Project(editing) = &mut self.photo.as_mut()?.file else {
            return None;
        };
        let edits = editing.state().chain.edits.len();
        editing.drag_edit(self.scroll.place(visible, edits));
        if editing.drag()?.has_moved() {
            self.is_pulled = self.scroll.pull(visible, seconds, edits);
            editing.drag_edit(self.scroll.place(visible, edits));
        }
        Some(())
    }

    /// Counts a control that still moves, and a value that was typed, as finished, since the photo may close.
    fn finish_adjustments(&mut self) {
        if let Some(panel) = self.export_panel_mut() {
            panel.enter_typed();
            self.keep_export_settings();
        }
        if let Some(editing) = self.editing_mut() {
            editing.enter_typed();
        }
    }

    fn export_panel_mut(&mut self) -> Option<&mut ExportPanel> {
        self.photo.as_mut()?.export_panel.as_mut()
    }

    /// Takes the settings in the export panel for the photo, if the panel is shown.
    fn keep_export_settings(&mut self) {
        if let Some(photo) = &mut self.photo
            && let Some(panel) = &photo.export_panel
        {
            match &mut photo.file {
                PhotoFile::Raw(raw) => raw.state.export = *panel.settings(),
                PhotoFile::Project(editing) => editing.set_export(*panel.settings()),
            }
        }
    }

    /// Lets the user choose where the export goes, unless a setting in the panel is not allowed.
    fn choose_export(&mut self) -> Option<Action> {
        let is_right = self.export_panel_mut()?.enter_typed();
        self.keep_export_settings();
        if !is_right || self.exporting.is_some() || self.is_leaving() {
            return None;
        }
        let photo = self.photo.as_ref()?;
        let path = match &photo.file {
            PhotoFile::Raw(raw) => raw.path.clone(),
            PhotoFile::Project(editing) => editing.project().path(),
        };
        // A second dialog would only cover the first.
        let is_first = !std::mem::replace(&mut self.is_choosing, true);
        is_first.then(|| Action::ChooseExport(photo.id, path, photo.file.state().export.format))
    }

    /// Starts to export the photo as it is now.
    fn export(&mut self, id: PhotoId, place: ChosenPlace) -> Option<Action> {
        if self.exporting.is_some() {
            return None;
        }
        let photo = self.photo.as_mut().filter(|photo| photo.id == id)?;
        photo.export_panel = None;
        let source: Arc<dyn OpenPhoto> = match &photo.file {
            PhotoFile::Raw(raw) => Arc::<dyn RawPhoto>::clone(&raw.raw),
            PhotoFile::Project(editing) => Arc::<dyn Project>::clone(editing.project()),
        };
        let switch = AbandonSwitch::default();
        let export = Export {
            sensor: Arc::clone(&photo.sensor),
            state: photo.file.state().clone(),
            place,
            workers: Workers::in_background(&self.right_of_way).abandoned_by(&switch),
        };
        let preset = match &photo.file {
            PhotoFile::Raw(raw) => Some(raw.preset.clone()),
            PhotoFile::Project(_) => None,
        };
        self.exporting = Some(Exporting {
            photo: id,
            name: name(&export.place.path),
            switch,
            preset,
        });
        Some(Action::Export(id, source, export))
    }

    /// This export has ended. If the photo waited for that, it closes now, unless the export failed.
    fn export_ended(&mut self, export: &Exporting, result: Result<(), String>) -> Option<Action> {
        let is_cancelled = export.switch.is_abandoned();
        if let (Ok(()), Some(preset)) = (&result, &export.preset) {
            self.presets
                .used(preset.as_ref().map(|file| file.path.clone()));
        }
        match result {
            Ok(()) if is_cancelled => {
                let words = "the export was finished before it could be canceled: ";
                self.warnings.push(format!("{words}{}", export.name));
            }
            Err(problem) if !is_cancelled => {
                let name = export.name.clone();
                return self.fail(Error::new(Failure::Exporting, name, &problem));
            }
            _ => {}
        }
        self.leave()
    }

    /// Something failed that a photo waits for before it closes. The user has to know, so the photo stays open.
    fn fail(&mut self, error: Error) -> Option<Action> {
        self.error = Some(error);
        let is_system = self.quitting == Some(Quitting::System);
        if self.is_leaving() {
            self.cancel_question();
        }
        is_system.then_some(Action::AnswerQuit(false))
    }

    /// Whether the user can export the photo now.
    pub fn can_export(&self) -> bool {
        let Some(photo) = &self.photo else {
            return false;
        };
        let is_starting = matches!(&photo.file, PhotoFile::Raw(raw) if raw.is_starting);
        let is_idle = matches!(photo.preset_step, PresetStep::Idle);
        let is_busy = is_starting || !is_idle || self.is_choosing || self.is_leaving();
        photo.developed.is_some()
            && self.exporting.is_none()
            && !is_busy
            && !self.is_in_snapshots()
            && self.question().is_none()
            && self.project_faults().is_none()
            && self.comments_question().is_none()
    }

    /// The export panel, while it is shown.
    pub fn export_panel(&self) -> Option<&ExportPanel> {
        self.photo.as_ref()?.export_panel.as_ref()
    }

    /// What to say about the export that is running, if any, and whether it can still be canceled.
    pub fn export_sign(&self) -> Option<(&'static str, bool)> {
        let export = self.exporting.as_ref()?;
        Some(if export.switch.is_abandoned() {
            ("Canceling the export…", false)
        } else if self.is_leaving() {
            ("Finishing the export…", true)
        } else {
            ("Exporting the photo…", true)
        })
    }

    /// Starts a project for the raw file, at this place if there is one.
    fn start(&mut self, place: Option<ChosenPlace>) -> Option<Action> {
        let photo = self.photo.as_mut()?;
        let PhotoFile::Raw(raw) = &mut photo.file else {
            return None;
        };
        if raw.is_starting || self.is_choosing || !matches!(photo.preset_step, PresetStep::Idle) {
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

    /// Whether the user can save the open project in another file now.
    pub fn can_save_as(&self) -> bool {
        self.is_project_free()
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
            return None;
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
        if let Some(answer) = self.wait_for_snapshot() {
            return answer;
        }
        if self.exporting.is_some() {
            return None;
        }
        if self.preset_saving.is_some() {
            // As above, if the user has a question to answer.
            let is_system = self.quitting == Some(Quitting::System);
            return (is_system && self.comments_question().is_some()).then(|| {
                self.quitting = Some(Quitting::Window);
                Action::AnswerQuit(false)
            });
        }
        if self.quitting.is_some() && self.presets.is_remembering() {
            return None;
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
        Some(self.show(opening.id, opening.path, opened, opening.decision))
    }

    /// Makes this the open photo, and does what the user decided about its faults.
    fn show(
        &mut self,
        id: PhotoId,
        path: PathBuf,
        opened: Opened,
        decision: Option<Decision>,
    ) -> Action {
        let name = name(&path);
        let (file, state, is_raw) = match opened.source {
            Source::Raw { raw, project } => {
                let state = PhotoState::opening(&opened.sensor);
                let raw = RawFile {
                    path,
                    raw,
                    project,
                    preset: None,
                    selected: Step::first(&state),
                    state: state.clone(),
                    is_starting: false,
                    problem: None,
                };
                (PhotoFile::Raw(Box::new(raw)), state, true)
            }
            Source::Project {
                project,
                state,
                snapshots,
                faults: _,
            } => {
                let remedied = decision.as_ref().and_then(|decision| {
                    let faults = &decision.faults.faults;
                    faults.remedied(state.clone(), decision.remedy)
                });
                let state = remedied.unwrap_or(state);
                let as_shot = light_as_shot(&opened.sensor);
                let framing = Framing::of(&opened.sensor);
                let first = Step::first(&state);
                let editing = Editing::new(project, state.clone(), as_shot, framing, first);
                let mut editing = editing.with_snapshots(snapshots);
                if let Some(Decision { remedy, faults }) = decision {
                    let name = match remedy {
                        Remedy::Skip => Snapshot::IGNORED,
                        Remedy::Update => Snapshot::UPDATED,
                    };
                    editing.keep_loaded(name, faults.time, &faults.text);
                }
                (PhotoFile::Project(Box::new(editing)), state, false)
            }
        };
        self.warnings.clear();
        self.scroll.show(Step::SensorStage, state.chain.edits.len());
        let mut photo = Photo {
            id,
            name,
            file,
            sensor: opened.sensor,
            has_begun: false,
            developed: None,
            preset_step: PresetStep::Idle,
            snapshot_step: SnapshotStep::default(),
            unchecked_stage: None,
            zoom: Zoom::default(),
            composing: Composing::default(),
            wipe: Wipe::default(),
            export_panel: None,
            labels: Labels::default(),
        };
        if !is_raw {
            let develop = photo.develop();
            self.photo = Some(photo);
            return develop;
        }
        photo.preset_step = PresetStep::Starting;
        self.photo = Some(photo);
        self.presets.offer(None);
        self.presets.refresh();
        Action::ReadStartingPreset(id, self.presets.last().cloned())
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
            asking: None,
            decision: None,
        });
        self.error = None;
        self.left_out.clear();
        Action::Read(self.last_id, path)
    }

    /// What to show in the middle of the window.
    pub fn content(&self) -> Content {
        let Some(photo) = &self.photo else {
            return match &self.opening {
                Some(opening) => Content::Busy(format!("Opening {}…", name(&opening.path))),
                None => Content::Empty,
            };
        };
        let shown = photo.developed.as_ref().and_then(|developed| {
            let frame = developed.shown_frame();
            let pictures = developed.previews.pictures().map(|sides| Sides {
                left: sides.left.cloned(),
                right: Arc::clone(sides.right),
            });
            // One with another frame than the newest would be out of place.
            let pictures: Vec<_> = pictures
                .filter(|sides| sides.right.frame() == frame)
                .collect();
            let (full, zoom) = (full_size(frame), photo.shown_zoom(&frame));
            let room = physical_room(self.room, self.scale);
            let can_move = zoom.can_move(full, room);
            let wipe = developed.previews.is_wipe_shown().then_some(photo.wipe);
            let labeled = wipe.filter(|_| photo.labels != Labels::Hidden);
            let line = labeled.and_then(|wipe| wipe.line(&zoom.place(full, room), room));
            let is_picking = self
                .editing()
                .is_some_and(|editing| editing.picker().is_some());
            (!pictures.is_empty()).then_some(ShownPhoto {
                pictures,
                wipe,
                labels: photo.labels,
                label_places: line.map_or([None; 2], |line| line.labels(self.scale)),
                full,
                zoom,
                can_move,
                scale: self.scale,
                is_picking,
                compose: photo.compose_view(&frame).map(Box::new),
            })
        });
        shown.map_or_else(
            || Content::Busy(format!("Developing {}…", photo.name)),
            Content::Photo,
        )
    }

    /// How large the photo is shown. `None` until there is one to zoom.
    pub fn zoom_level(&self) -> Option<Level> {
        let photo = self.photo.as_ref()?;
        let frame = photo.developed.as_ref()?.shown_frame();
        Some(photo.shown_zoom(&frame).level())
    }

    /// Whether the photo shown stays behind its edits for so long that the user needs a sign of it.
    pub fn is_working(&self) -> bool {
        let photo = self.photo.as_ref();
        let developed = photo.and_then(|photo| photo.developed.as_ref());
        developed.is_some_and(|developed| developed.previews.is_working())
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
    pub fn opening_panel(&self) -> Option<OpeningPanel<'_>> {
        let photo = self.photo.as_ref()?;
        let is_idle = matches!(photo.preset_step, PresetStep::Idle);
        match &photo.file {
            PhotoFile::Raw(raw) => Some(OpeningPanel {
                presets: self.presets.items(),
                preset: PresetItem::of(raw.preset.as_ref()),
                presets_note: self.presets.note(),
                can_start: is_idle && !raw.is_starting,
                project: raw.project.clone(),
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

    /// What the strip shows. `None` without a photo.
    pub fn strip(&self) -> Option<Strip> {
        let photo = self.photo.as_ref()?;
        let pictures = photo.developed.as_ref().map(|developed| &developed.steps);
        let edits = &photo.file.state().chain.edits;
        // The edits that the pictures are made with, which a compose edit in use changes.
        let mut applied = 0;
        let look = photo.look();
        let places = look.chain.edits.iter().map(|edit| {
            applied += usize::from(edit.enabled);
            applied
        });
        let places: Vec<usize> = places.collect();
        let picture_after = |at: usize| pictures.map(|pictures| pictures.after(places[at]));
        let parts = photo.strip_parts(|at| picture_after(at).map(|picture| &**picture));
        let sensor_stage = StripStep {
            name: kinds::SENSOR_STAGE,
            picture: pictures.map(|pictures| Arc::clone(pictures.after(0))),
            part: WHOLE,
            is_skipped: false,
            needs_input: false,
        };
        let steps = edits.iter().zip(parts).enumerate();
        let steps = steps.map(|(at, (edit, part))| StripStep {
            name: kinds::name(&edit.kind),
            picture: picture_after(at).filter(|_| part.is_some()).cloned(),
            part: part.unwrap_or(WHOLE),
            is_skipped: !edit.enabled,
            needs_input: edit.need().is_some(),
        });
        let editing = self.editing();
        let drag = editing.and_then(Editing::drag);
        Some(Strip {
            steps: [sensor_stage].into_iter().chain(steps).collect(),
            selected: photo.file.selected(),
            may_change: editing.is_some(),
            has_room: editing.is_some_and(Editing::has_room),
            dragged: drag.and_then(|drag| drag.landing(edits.len())),
            is_pulled: self.is_pulled && drag.is_some(),
        })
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

    /// The menu that is open, if any.
    pub fn menu(&self) -> Option<Menu> {
        self.menu
    }
}

impl PhotoFile {
    /// The state that the photo is shown with.
    fn state(&self) -> &PhotoState {
        match self {
            Self::Raw(raw) => &raw.state,
            Self::Project(editing) => editing.state(),
        }
    }

    /// The step that is selected.
    fn selected(&self) -> Step {
        match self {
            Self::Raw(raw) => raw.selected,
            Self::Project(editing) => editing.selected(),
        }
    }

    /// Selects this step, which finishes what was done to the last one.
    fn select(&mut self, step: Step) {
        match self {
            Self::Raw(raw) => raw.selected = step,
            Self::Project(editing) => editing.select(step),
        }
    }
}

impl Photo {
    /// Begins to develop it as it is to look now.
    fn develop(&mut self) -> Action {
        self.has_begun = true;
        let work = ExactWork {
            sensor: Arc::clone(&self.sensor),
            stage: None,
            look: self.look(),
            // The first preview comes from the finished image, once that tells how large it can be.
            size: None,
            left: None,
        };
        Action::Develop(self.id, work)
    }

    /// The size of the photo and the ratio set in the camera.
    fn framing(&self) -> Framing {
        Framing::of(&self.sensor)
    }

    /// The project, if it has one.
    fn editing_mut(&mut self) -> Option<&mut Editing> {
        match &mut self.file {
            PhotoFile::Project(editing) => Some(editing),
            PhotoFile::Raw(_) => None,
        }
    }

    /// How the image on the left of the wipe is to look. `None` while the wipe is hidden: if both sides would be the
    /// same, or while the white balance picker or a compose edit is in use.
    fn left_look(&self) -> Option<Look> {
        let is_hidden = match &self.file {
            PhotoFile::Raw(_) => false,
            PhotoFile::Project(editing) => {
                let edit = editing.selected_edit();
                editing.picker().is_some() || edit.is_some_and(|edit| edit.kind.sets_frame())
            }
        };
        let look = (!is_hidden).then(|| Look::from(self.file.state()));
        look?.after(self.file.selected())
    }

    /// The previews to make now for an area of this size, in physical pixels. The quick ones get this right of way.
    fn next_previews(&mut self, room: Size, now: Instant, first: &RightOfWay) -> Vec<Action> {
        self.fit_for_composing();
        let (left, look) = (self.left_look(), self.look());
        let selected = self.file.selected();
        let frame = look.frame(&self.framing());
        if let Some(shown) = self.developed.as_ref().map(Developed::shown_frame) {
            self.hold_while_turning(&shown, &frame, room);
        }
        let zoom = self.wanted_zoom(&frame);
        // That of the image to make, which can have another frame than the last.
        let full = full_size(frame);
        let newest = self.developed.as_ref().and_then(|developed| {
            let newest = &developed.previews.pictures().last()?.right;
            Some((newest.frame(), newest.photo()))
        });
        let is_waiting = newest.is_some_and(|(shown, size)| {
            let view = zoom.view(full, room, None);
            let wanted = view.map_or(size, |view| view.size);
            self.is_waiting_for((&shown, size), &frame, wanted)
        });
        let Some(developed) = &mut self.developed else {
            return Vec::new();
        };
        let is_moving = match &self.file {
            PhotoFile::Raw(_) => false,
            PhotoFile::Project(editing) => editing.is_moving(),
        };
        // With and without the frame of a compose edit, or at another angle of one, the photo lies elsewhere. After a
        // turn, it can also get another size.
        let shown = developed.shown_frame();
        let is_urgent = is_waiting || shown != frame && (shown.is_open() || frame.is_open());
        let line = left.as_ref().and_then(|_| {
            let line = self.wipe.line(&zoom.place(full, room), room)?;
            Some(line.x)
        });
        let wanted = Wanted {
            edits: look.clone(),
            left: left.clone(),
            is_moving,
            is_urgent,
            is_costly: !developed.stage.suits(&look.sensor_stage),
            view: zoom.view(full, room, line),
            is_full_size: zoom.level().is_full_size(),
        };
        let jobs = developed.previews.next(wanted, now);
        developed.limit_left(&self.sensor, MAX_KEPT);
        let for_reduced = developed.room_for_reduced(&self.sensor, MAX_KEPT);
        if let Some(kept) = &mut developed.kept {
            kept.limit_to(for_reduced);
        }
        let left_work = |developed: &Developed, size| {
            let look = left.clone()?;
            let kept = developed.left.as_ref().filter(|(kept, _)| *kept == look);
            Some(LeftWork {
                sensor: Arc::clone(&self.sensor),
                stage: Arc::clone(&developed.stage),
                image: kept.map(|(_, image)| Arc::clone(image)),
                look,
                size,
            })
        };
        let actions = jobs.into_iter().filter_map(|job| match job {
            Job::Quick(ticket, view, is_half) => {
                let work = QuickWork {
                    sensor: Arc::clone(&self.sensor),
                    stage: Arc::clone(&developed.stage),
                    kept: developed.kept.take().unwrap_or_default(),
                    look: look.clone(),
                    selected,
                    view,
                    is_half,
                    room: for_reduced,
                    right_of_way: first.clone(),
                };
                Some(Action::MakeQuick(self.id, ticket, work))
            }
            Job::Exact(ticket, size, has_left, switch) => {
                let work = ExactWork {
                    sensor: Arc::clone(&self.sensor),
                    stage: Some(Arc::clone(&developed.stage)),
                    look: look.clone(),
                    size,
                    left: has_left.then_some(selected),
                };
                Some(Action::MakeExact(self.id, ticket, work, switch))
            }
            Job::Reduce(ticket, size, has_left, switch) => {
                let work = ReduceWork {
                    image: Arc::clone(&developed.finished),
                    frame: developed.frame,
                    size,
                    left: left_work(developed, size).filter(|_| has_left),
                };
                Some(Action::Reduce(self.id, ticket, work, switch))
            }
            Job::Left(ticket, size, switch) => {
                let work = left_work(developed, size)?;
                Some(Action::MakeLeft(self.id, ticket, work, switch))
            }
        });
        actions.collect()
    }
}

impl Developed {
    /// The frame of the finished image that is shown.
    fn shown_frame(&self) -> Frame {
        let newest = self.previews.pictures().last();
        newest.map_or(self.frame, |sides| sides.right.frame())
    }

    /// Keeps this full-size image for the left side of the wipe, in place of the last.
    fn keep_left(&mut self, left: Left) {
        self.left = Some((left.look, left.image));
    }

    /// How much memory everything but the reduced images takes, in bytes.
    fn bytes(&self, sensor: &SensorValues) -> usize {
        let sides = self.previews.pictures();
        let pictures = sides.flat_map(|sides| sides.left.into_iter().chain([sides.right]));
        let pictures: usize = pictures.map(|picture| picture.bytes().len()).sum();
        let left = self.left.as_ref().map_or(0, |(_, image)| image.bytes());
        let images = self.stage.bytes() + self.finished.bytes() + left;
        sensor.bytes() + images + self.steps.bytes() + pictures
    }

    /// Drops the full-size image for the left side of the wipe if everything kept would take more than `most` bytes even
    /// without any reduced images.
    fn limit_left(&mut self, sensor: &SensorValues, most: usize) {
        if self.bytes(sensor) > most {
            self.left = None;
        }
    }

    /// How much memory is left for reduced images, in bytes, if everything kept for the photo may take `most`.
    fn room_for_reduced(&self, sensor: &SensorValues, most: usize) -> usize {
        most.saturating_sub(self.bytes(sensor))
    }
}

/// The width and height of a finished image with this frame.
fn full_size(frame: Frame) -> Size {
    let (width, height) = frame.size();
    (width as u32, height as u32)
}

/// The light that the camera found, if its levels suit any.
fn light_as_shot(sensor: &SensorValues) -> Option<Light> {
    let calibration = sensor.calibration();
    Light::from_levels(&calibration.white_balance, &calibration.colors)
}

/// What developing a photo gave to tell the user.
fn warnings_of(stage: &KeptStage) -> Vec<String> {
    stage.warnings().iter().map(ToString::to_string).collect()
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

    use super::*;
    use crate::editing::tests::NoProject;
    use editor_core::snapshot::Snapshots;

    /// A raw file that never gives a project.
    #[derive(Debug)]
    struct NoRaw;

    impl OpenPhoto for NoRaw {
        fn export(&self, _export: &Export) -> Result<(), String> {
            Err("not here".to_owned())
        }
    }

    impl RawPhoto for NoRaw {
        fn start_project(
            &self,
            _state: &PhotoState,
            _place: Option<&ChosenPlace>,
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

    /// The same photo with this width and height instead.
    fn sized(opened: Opened, width: usize, height: usize) -> Result<Opened, SensorError> {
        let sensor = sensor_of(width, height, (3, 2))?;
        Ok(Opened { sensor, ..opened })
    }

    /// The tiny photo, read from the project `name` with this state.
    fn project_photo(name: &'static str, state: PhotoState) -> Result<Opened, SensorError> {
        let project = Arc::new(NoProject(name));
        let snapshots = Snapshots::default();
        let source = Source::Project {
            project,
            state,
            snapshots,
            faults: None,
        };
        sensor().map(|sensor| Opened { sensor, source })
    }

    /// A tiny photo of an even gray, from a made-up camera with a Bayer sensor.
    pub(crate) fn sensor() -> Result<Arc<SensorValues>, SensorError> {
        sensor_of(12, 8, (3, 2))
    }

    /// The same with this width and height, and this ratio set in the camera.
    pub(crate) fn sensor_of(
        width: usize,
        height: usize,
        ratio: (u32, u32),
    ) -> Result<Arc<SensorValues>, SensorError> {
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
            width,
            height,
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
                width: ratio.0,
                height: ratio.1,
            },
        };
        SensorValues::new(vec![200; width * height], width, crop, calibration).map(Arc::new)
    }

    /// What developing the tiny photo warns about.
    const WARNING: &str =
        "This photo's sensor is not an X-Trans one, so hot pixels were not fixed.";

    /// The photo developed with what the work asks for, but with a finished image of an even gray that has this width and
    /// height. It must be the size that the photo has.
    fn finished(work: ExactWork, width: usize, height: usize) -> Result<Finished, String> {
        let workers = Workers::all();
        let size = work.size;
        let finished = work.run(&workers).map_err(|error| error.to_string())?;
        assert_eq!(finished.frame, Frame::whole((width, height)));
        let image = Image::new(width, vec![[0.5; 3]; width * height]).ok_or("no image")?;
        let picture =
            size.map(|size| Picture::new(&image, size, finished.frame, &workers).map(Arc::new));
        Ok(Finished {
            picture: picture.transpose().map_err(|error| error.to_string())?,
            image: Arc::new(image),
            ..finished
        })
    }

    /// The work of developing the tiny photo that this action must be.
    fn developing(action: Option<Action>) -> Result<(PhotoId, ExactWork), String> {
        match action {
            Some(Action::Develop(id, work)) => Ok((id, work)),
            other => Err(format!("{other:?}")),
        }
    }

    /// The place `name`, where nothing is yet.
    fn place(name: &str) -> ChosenPlace {
        ChosenPlace {
            path: name.into(),
            replaces: None,
        }
    }

    /// Starts to open a file, and gives its number.
    fn open(state: &mut State, path: &str) -> Result<PhotoId, String> {
        match state.handle(Event::Opened(path.into())) {
            Some(Action::Read(id, read)) if read == Path::new(path) => Ok(id),
            other => Err(format!("{other:?}")),
        }
    }

    /// Takes in that this file was read. A raw file then opens without a preset.
    fn read(state: &mut State, id: PhotoId, opened: Opened) -> Option<Action> {
        let action = state.handle(Event::Read(id, Ok(opened)));
        without_preset(state, action)
    }

    /// If this action asks for the last preset used, answers that there is none, nor any in the presets folder, and gives
    /// what to do then. Any other is given back.
    fn without_preset(state: &mut State, action: Option<Action>) -> Option<Action> {
        let Some(Action::ReadStartingPreset(id, _)) = action else {
            return action;
        };
        assert!(state.presets.next_listing());
        state.handle(Event::PresetsListed(Ok(PresetList::default())));
        let starting = StartingPreset {
            last: Ok(None),
            preset: None,
        };
        state.handle(Event::StartingPresetRead(id, starting))
    }

    /// Takes in that the last preset used was kept, which must be due, and gives what to do then.
    fn remember(state: &mut State) -> Option<Action> {
        assert!(state.presets.next_to_remember().is_some());
        state.handle(Event::PresetRemembered(Ok(())))
    }

    /// The work that is due, without waiting for a clock.
    fn due(state: &mut State) -> Vec<Action> {
        state.due(Instant::now())
    }

    /// Does the only work that is due, which must be reducing the finished image, and the left side of the wipe if that
    /// is due then. Gives what is due after that.
    fn reduce(state: &mut State) -> Result<Vec<Action>, String> {
        let actions = due(state);
        reduce_with(state, actions)
    }

    /// The same for work that was due before.
    fn reduce_with(state: &mut State, actions: Vec<Action>) -> Result<Vec<Action>, String> {
        match actions.as_slice() {
            [Action::Reduce(id, ticket, work, _)] => {
                let reduced = work.clone().run(&Workers::all());
                let reduced = reduced.map_err(|error| error.to_string())?;
                state.handle(Event::Reduced(*id, *ticket, Some(reduced)));
                let next = due(state);
                make_left(state, next)
            }
            other => Err(format!("{other:?}")),
        }
    }

    /// Makes the left side of the wipe if that is the only work among these actions, and gives what is due then.
    fn make_left(state: &mut State, actions: Vec<Action>) -> Result<Vec<Action>, String> {
        let [Action::MakeLeft(id, ticket, work, _)] = actions.as_slice() else {
            return Ok(actions);
        };
        let done = work.clone().run(&Workers::all());
        let done = done.map_err(|error| error.to_string())?;
        state.handle(Event::LeftMade(*id, *ticket, Some(done)));
        Ok(due(state))
    }

    /// A window of 300 x 300 physical pixels that shows a photo of 600 x 400 from `first.raf`, with a warning.
    fn with_photo() -> Result<(State, PhotoId), Box<dyn StdError>> {
        let mut state = State::new();
        state.handle(Event::Scale(2.0));
        state.handle(Event::Room(150.0, 150.0));
        let id = open(&mut state, "photos/first.raf")?;
        let action = read(&mut state, id, sized(raw_photo()?, 600, 400)?);
        let (develop, work) = developing(action)?;
        assert_eq!(develop, id);
        assert!(due(&mut state).is_empty());
        state.handle(Event::Developed(id, finished(work, 600, 400)));
        assert!(reduce(&mut state)?.is_empty());
        Ok((state, id))
    }

    /// The exposure of the selected edit, in stops.
    fn exposure(state: &State) -> Option<f32> {
        state.editing()?.value(Number::Exposure)
    }

    /// What the field for it shows.
    fn exposure_text(state: &State) -> Option<String> {
        Some(state.editing()?.text(Number::Exposure))
    }

    /// The size of the picture shown, and the size it is drawn at.
    fn shown(state: &State) -> Option<[(u32, u32); 2]> {
        match state.content() {
            Content::Photo(photo) => {
                let room = physical_room(state.room, state.scale);
                let size = photo.zoom.place(photo.full, room).size;
                let last = photo.pictures.last();
                last.map(|sides| [sides.right.photo(), size])
            }
            _ => None,
        }
    }

    #[test]
    fn test_handle_opens_develops_and_shows_a_photo() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        assert!(matches!(state.content(), Content::Empty));
        let id = open(&mut state, "photos/first.raf")?;
        assert!(matches!(state.content(), Content::Busy(words) if words == "Opening first.raf…"));
        read(&mut state, id, raw_photo()?);
        assert!(
            matches!(state.content(), Content::Busy(words) if words == "Developing first.raf…")
        );
        let (state, _) = with_photo()?;
        assert_eq!(shown(&state), Some([(300, 200); 2]));
        assert_eq!(state.photo_name(), Some("first.raf"));
        assert_eq!(state.warnings(), [WARNING]);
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
        assert_eq!(state.warnings(), [WARNING]);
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
        state.handle(Event::Room(100.0, 100.0));
        let late = due(&mut state);
        let second = open(&mut state, "second.raf")?;
        let action = read(&mut state, second, sized(raw_photo()?, 60, 40)?);
        assert_eq!(state.photo_name(), Some("second.raf"));
        assert!(state.warnings().is_empty());
        // Results for the first photo come too late.
        let (_, work) = developing(action)?;
        state.handle(Event::Developed(first, finished(work.clone(), 60, 40)));
        assert!(reduce_with(&mut state, late.clone())?.is_empty());
        assert!(matches!(state.content(), Content::Busy(_)));
        // Also once the second is developed.
        state.handle(Event::Developed(second, finished(work, 60, 40)));
        assert_eq!(reduce_with(&mut state, late)?.len(), 1);
        assert!(matches!(state.content(), Content::Busy(_)));
        Ok(())
    }

    #[test]
    fn test_handle_only_the_last_file_chosen_opens() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        let first = open(&mut state, "first.raf")?;
        let second = open(&mut state, "second.raf")?;
        assert!(read(&mut state, first, raw_photo()?).is_none());
        assert!(
            state
                .handle(Event::Read(first, Err("late".into())))
                .is_none()
        );
        assert!(state.error().is_none());
        assert!(read(&mut state, second, raw_photo()?).is_some());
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
        read(&mut state, id, raw_photo()?);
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
        let late = Event::Reduced(id, Ticket::default(), None);
        assert!(state.handle(late).is_none());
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
        assert!(read(&mut state, id, raw_photo()?).is_none());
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
        state.handle(Event::MenuToggled(Menu::File));
        state.handle(Event::Escaped);
        assert!(state.menu().is_none() && state.error().is_some());
        state.handle(Event::Escaped);
        assert!(state.error().is_none());
        Ok(())
    }

    #[test]
    fn test_handle_follows_the_size_and_scale_of_the_window() -> Result<(), Box<dyn StdError>> {
        let (mut state, _) = with_photo()?;
        state.handle(Event::Room(200.0, 150.0));
        let larger = due(&mut state);
        // Stretched until the picture for the new size is ready. Changes meanwhile wait.
        assert_eq!(shown(&state), Some([(300, 200), (400, 267)]));
        state.handle(Event::Room(100.0, 150.0));
        assert!(due(&mut state).is_empty());
        let last = reduce_with(&mut state, larger)?;
        assert!(reduce_with(&mut state, last)?.is_empty());
        assert_eq!(shown(&state), Some([(200, 133); 2]));
        // Back at a size that it has, and on a screen with another density.
        state.handle(Event::Room(100.0, 150.0));
        assert!(due(&mut state).is_empty());
        state.handle(Event::Scale(1.0));
        reduce(&mut state)?;
        assert_eq!(shown(&state), Some([(100, 67); 2]));
        // Never larger than the photo.
        state.handle(Event::Room(5000.0, 5000.0));
        reduce(&mut state)?;
        assert_eq!(shown(&state), Some([(600, 400); 2]));
        // Nothing to do without any room.
        state.handle(Event::Room(0.0, 300.0));
        assert!(due(&mut state).is_empty());
        Ok(())
    }

    #[test]
    fn test_handle_failure_while_developing_is_an_error() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        let id = open(&mut state, "first.raf")?;
        read(&mut state, id, raw_photo()?);
        state.handle(Event::Developed(id, Err("something went wrong".into())));
        assert_eq!(
            state.error().map(|error| error.file.as_str()),
            Some("first.raf")
        );
        assert!(matches!(state.content(), Content::Empty));
        Ok(())
    }

    mod compose;
    mod composing;
    mod exporting;
    mod faults;
    mod guides;
    mod preset_saving;
    mod presets;
    mod previews;
    mod projects;
    mod sensor_stage;
    mod snapshots;
    mod straightening;
    mod strip;
    mod tone_curve;
    mod waiting;
    mod wipe;
    mod zoom;
}
