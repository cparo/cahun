//! What the window shows, and how it changes. Nothing here draws, waits or reads a file, so all of it can be
//! tested without a window.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use editor_core::image::{Image, LinearSrgb};
use editor_core::reduce::fitted_size;
use editor_core::sensor::SensorValues;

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
    /// Work began that must not be cut off.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "saving and exporting, which are to send it, are not built yet"
        )
    )]
    WorkBegan,
    /// Such work ended.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "saving and exporting, which are to send it, are not built yet"
        )
    )]
    WorkEnded,
    /// The user pressed the name of the menu.
    MenuToggled,
    /// The user wants nothing of what lies over the photo: an open menu, or else an error.
    Escaped,
    /// A file was read, or says what is wrong with it.
    Read(PhotoId, Result<Arc<SensorValues>, String>),
    /// A photo was developed, or says why it could not be.
    Developed(PhotoId, Result<Finished, String>),
    /// A photo was reduced to the size that was asked for.
    Reduced(PhotoId, Option<Arc<Picture>>),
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

    /// Read and check the file: [`Event::Read`].
    Read(PhotoId, PathBuf),
    /// Develop the photo: [`Event::Developed`].
    Develop(PhotoId, Arc<SensorValues>),
    /// Reduce the photo to this width and height: [`Event::Reduced`].
    Reduce(PhotoId, Arc<Image<LinearSrgb>>, (u32, u32)),
    /// Close the window, which ends the program.
    Quit,
    /// Let the system end the program, as it asked to.
    AgreeToQuit,
}

/// A developed photo at full size, in the colors that an export would have.
#[derive(Debug, Clone)]
pub struct Finished {
    /// The image.
    pub image: Arc<Image<LinearSrgb>>,
    /// What to tell the user.
    pub warnings: Vec<String>,
}

/// Everything the window shows.
#[derive(Debug)]
pub struct State {
    last_id: PhotoId,
    /// The file that is being read, if any.
    opening: Option<(PhotoId, PathBuf)>,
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
    /// How many pieces of work are under way that must not be cut off.
    unfinished: usize,
    /// Who ends the program once there is none, if the program is to end.
    quitting: Option<Quitting>,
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

/// The open photo.
#[derive(Debug)]
struct Photo {
    id: PhotoId,
    /// The name of its file.
    name: String,
    /// Empty until it is developed.
    finished: Option<Arc<Image<LinearSrgb>>>,
    /// The last reduced image, perhaps for another size.
    picture: Option<Arc<Picture>>,
    /// Whether one is being made.
    is_reducing: bool,
}

/// A file that could not be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The name of the file.
    pub file: String,
    /// What is wrong, as a whole sentence.
    pub problem: String,
}

impl Error {
    /// This problem with a file, worded to follow other words.
    fn new(file: String, problem: &str) -> Self {
        let problem = sentence(problem);
        Self { file, problem }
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
            unfinished: 0,
            quitting: None,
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
                self.photo = None;
                self.error = None;
                self.warnings.clear();
                self.left_out.clear();
            }
            Event::CloseWindow => {
                // If the system asked already, it is still owed an answer.
                self.quitting.get_or_insert(Quitting::Window);
                return self.quit();
            }
            Event::QuitAsked => {
                self.quitting = Some(Quitting::System);
                return self.quit();
            }
            Event::WorkBegan => self.unfinished += 1,
            Event::WorkEnded => {
                self.unfinished = self.unfinished.saturating_sub(1);
                if let Some(quit) = self.quit() {
                    return Some(quit);
                }
            }
            Event::MenuToggled => self.is_menu_open = !self.is_menu_open,
            Event::Escaped => {
                if !std::mem::replace(&mut self.is_menu_open, false) {
                    self.error = None;
                }
            }
            Event::Read(id, result) => {
                let (_, path) = self.opening.take_if(|(opening, _)| *opening == id)?;
                let name = name(&path);
                match result {
                    Ok(sensor) => {
                        self.warnings.clear();
                        self.photo = Some(Photo {
                            id,
                            name,
                            finished: None,
                            picture: None,
                            is_reducing: false,
                        });
                        return Some(Action::Develop(id, sensor));
                    }
                    Err(problem) => {
                        self.error = Some(Error::new(name, &problem));
                    }
                }
            }
            Event::Developed(id, result) => {
                let photo = self.photo.as_mut().filter(|photo| photo.id == id)?;
                match result {
                    Ok(finished) => {
                        photo.finished = Some(finished.image);
                        self.warnings.extend(finished.warnings);
                    }
                    Err(problem) => {
                        let file = photo.name.clone();
                        self.photo = None;
                        self.error = Some(Error::new(file, &problem));
                    }
                }
            }
            Event::Reduced(id, picture) => {
                let photo = self.photo.as_mut().filter(|photo| photo.id == id)?;
                photo.is_reducing = false;
                // Without one, the last stays. Trying the same again at once would not help.
                photo.picture = Some(picture?);
            }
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

    /// The way to end the program, if it is to end and no work is under way that must not be cut off.
    fn quit(&self) -> Option<Action> {
        if self.unfinished > 0 {
            return None;
        }
        Some(match self.quitting? {
            Quitting::Window => Action::Quit,
            Quitting::System => Action::AgreeToQuit,
        })
    }

    /// Starts to open the file at `path`. An open photo stays until the file has been read and checked.
    fn open(&mut self, path: PathBuf) -> Action {
        self.last_id.0 += 1;
        self.opening = Some((self.last_id, path.clone()));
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
        let is_made = photo
            .picture
            .as_ref()
            .is_some_and(|made| made.size() == size);
        if is_made || photo.is_reducing || room.0 == 0 || room.1 == 0 {
            return None;
        }
        photo.is_reducing = true;
        let image = Arc::clone(photo.finished.as_ref()?);
        Some(Action::Reduce(photo.id, image, size))
    }

    /// What to show in the middle of the window.
    pub fn content(&self) -> Content {
        let Some(photo) = &self.photo else {
            return match &self.opening {
                Some((_, path)) => Content::Busy(format!("Opening {}…", name(path))),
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
        Ok(Finished {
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
        let action = state.handle(Event::Read(id, Ok(sensor()?)));
        assert!(matches!(action, Some(Action::Develop(develop, _)) if develop == id));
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
        state.handle(Event::Read(id, Ok(sensor()?)));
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
        state.handle(Event::Read(second, Ok(sensor()?)));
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
        assert!(state.handle(Event::Read(first, Ok(sensor()?))).is_none());
        assert!(
            state
                .handle(Event::Read(first, Err("late".into())))
                .is_none()
        );
        assert!(state.error().is_none());
        assert!(state.handle(Event::Read(second, Ok(sensor()?))).is_some());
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
        state.handle(Event::Read(id, Ok(sensor()?)));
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
        assert!(matches!(answer, Some(Action::AgreeToQuit)));
        let (mut state, _) = with_photo()?;
        let answer = state.handle(Event::CloseWindow);
        assert!(matches!(answer, Some(Action::Quit)));
        Ok(())
    }

    #[test]
    fn test_handle_quitting_waits_for_all_pending_work() {
        for (ask, is_system) in [(Event::QuitAsked, true), (Event::CloseWindow, false)] {
            let mut state = State::new();
            state.handle(Event::WorkBegan);
            state.handle(Event::WorkBegan);
            assert!(state.handle(ask.clone()).is_none());
            // Nothing else gives the answer, and neither does asking again.
            assert!(state.handle(Event::Scale(2.0)).is_none());
            assert!(state.handle(ask).is_none());
            assert!(state.handle(Event::WorkEnded).is_none());
            match state.handle(Event::WorkEnded) {
                Some(Action::AgreeToQuit) => assert!(is_system),
                Some(Action::Quit) => assert!(!is_system),
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn test_handle_work_that_ends_does_not_quit_unasked() {
        let mut state = State::new();
        state.handle(Event::WorkBegan);
        assert!(state.handle(Event::WorkEnded).is_none());
    }

    #[test]
    fn test_handle_system_gets_its_answer_when_the_window_closes_too() {
        for asks in [
            [Event::QuitAsked, Event::CloseWindow],
            [Event::CloseWindow, Event::QuitAsked],
        ] {
            let mut state = State::new();
            state.handle(Event::WorkBegan);
            for ask in asks {
                assert!(state.handle(ask).is_none());
            }
            let answer = state.handle(Event::WorkEnded);
            assert!(matches!(answer, Some(Action::AgreeToQuit)));
        }
    }

    #[test]
    fn test_handle_close_abandons_a_file_being_read() -> Result<(), Box<dyn StdError>> {
        let mut state = State::new();
        let id = open(&mut state, "first.raf")?;
        assert!(state.handle(Event::Close).is_none());
        assert!(state.handle(Event::Read(id, Ok(sensor()?))).is_none());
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
        state.handle(Event::Read(id, Ok(sensor()?)));
        state.handle(Event::Developed(id, Err("something went wrong".into())));
        assert_eq!(
            state.error().map(|error| error.file.as_str()),
            Some("first.raf")
        );
        assert!(matches!(state.content(), Content::Empty));
        Ok(())
    }
}
