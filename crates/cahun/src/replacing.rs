//! Which file an export or a preset may replace, and which never.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use editor_ui::{ChosenPlace, SeenFile};

use crate::platform::file_id;

/// A file that the open photo is in or came from.
#[derive(Debug)]
struct OpenFile {
    path: PathBuf,
    /// Tells it from every other file, if it was asked for when the file was opened. So the file is known even if it was
    /// moved since.
    id: Option<(u64, u64)>,
}

/// The files that no export and no preset may replace.
#[derive(Debug, Clone, Default)]
pub struct OpenFiles(Vec<Arc<OpenFile>>);

impl OpenFiles {
    /// These files and the raw file at `path`, which Cahun never changes.
    pub fn and_raw(&self, path: &Path) -> Self {
        self.and(path, file_id(path).ok())
    }

    /// These files and the project at `path`. Each save puts another file there, so that only its path tells.
    pub fn and_project(&self, path: &Path) -> Self {
        self.and(path, None)
    }

    fn and(&self, path: &Path, id: Option<(u64, u64)>) -> Self {
        let path = path.to_owned();
        let new = Arc::new(OpenFile { path, id });
        Self(self.0.iter().cloned().chain([new]).collect())
    }

    /// Whether `path` leads to one of them, through a link or under another name too.
    pub fn contain(&self, path: &Path) -> bool {
        let Ok(found) = file_id(path) else {
            return false;
        };
        let is_it = |open: &Arc<OpenFile>| {
            open.id == Some(found) || file_id(&open.path).is_ok_and(|id| id == found)
        };
        self.0.iter().any(is_it)
    }
}

/// The place that the user chose, with the file that is there now. To be called as soon as the dialog closes: what is
/// there then is what the dialog asked about.
pub fn chosen(path: PathBuf) -> ChosenPlace {
    let replaces = seen(&path);
    ChosenPlace { path, replaces }
}

/// What the file at `path` looks like now. `None` if there is none, or something that is no file. The dialog does not
/// ask about a link that leads nowhere either.
pub fn seen(path: &Path) -> Option<SeenFile> {
    let found = std::fs::metadata(path).ok()?;
    found.is_file().then_some(())?;
    Some(SeenFile {
        id: file_id(path).ok()?,
        length: found.len(),
        modified: found.modified().ok(),
    })
}

/// The same place with this ending, given without its dot, added to the name. The user has not agreed to replace a file
/// with that name.
pub fn with_ending(place: &ChosenPlace, ending: &str) -> ChosenPlace {
    let mut path = place.path.as_os_str().to_owned();
    path.push(".");
    path.push(ending);
    ChosenPlace {
        path: path.into(),
        replaces: None,
    }
}
