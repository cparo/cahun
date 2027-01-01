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
    /// The user chose a file to open.
    Chosen(PathBuf),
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

/// Work to do away from the window's thread. Each gives the event that it is named with.
#[derive(Debug, Clone)]
pub enum Work {
    /// Read and check the file: [`Event::Read`].
    Read(PhotoId, PathBuf),
    /// Develop the photo: [`Event::Developed`].
    Develop(PhotoId, Arc<SensorValues>),
    /// Reduce the photo to this width and height: [`Event::Reduced`].
    Reduce(PhotoId, Arc<Image<LinearSrgb>>, (u32, u32)),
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
    warnings: Vec<String>,
    /// The width and height of the area for the photo, in logical pixels.
    room: (f32, f32),
    scale: f32,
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
    /// What is wrong.
    pub problem: String,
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
            room: (0.0, 0.0),
            scale: 1.0,
        }
    }

    /// Takes in what happened, and gives the work to do next.
    pub fn handle(&mut self, event: Event) -> Option<Work> {
        match event {
            Event::Chosen(path) => {
                self.last_id.0 += 1;
                self.opening = Some((self.last_id, path.clone()));
                self.error = None;
                return Some(Work::Read(self.last_id, path));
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
                        return Some(Work::Develop(id, sensor));
                    }
                    Err(problem) => {
                        self.error = Some(Error {
                            file: name,
                            problem,
                        });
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
                        self.error = Some(Error { file, problem });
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
            Event::WarningsDismissed => self.warnings.clear(),
        }
        self.reduce()
    }

    /// The width and height available to the photo, in physical pixels.
    fn physical_room(&self) -> (u32, u32) {
        let physical = |side: f32| ((side * self.scale).round() as u32).min(MAX_PICTURE_SIDE);
        (physical(self.room.0), physical(self.room.1))
    }

    /// The work of making a picture that fits the window, unless there is one or another is being made.
    fn reduce(&mut self) -> Option<Work> {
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
        Some(Work::Reduce(photo.id, image, size))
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
    pub fn warnings(&self) -> &[String] {
        &self.warnings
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
