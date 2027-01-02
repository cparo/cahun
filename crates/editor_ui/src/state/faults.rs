//! What to do about edits and settings that this Cahun cannot use: in a project that is being opened, and in a snapshot that is
//! being restored.

use std::ops::Range;
use std::sync::Arc;

use editor_core::state::State as PhotoState;

use super::snapshots::shortened;
use super::{Action, Event, Opening, PhotoId, State, name};
use crate::files::{Faults, Opened, ProjectFaults, Source};

/// The most mistakes that are shown at once. iced lays out every line of a list, even those out of view, and a project can have more
/// than 100,000 mistakes.
const PAGE: usize = 200;

/// How to go on without what is faulty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Remedy {
    /// Every faulty edit is left out, and every faulty setting gets its default.
    Skip,
    /// Current versions take the place of those that are no longer supported. What is faulty all the same is skipped.
    Update,
}

/// Something that the user did about faults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultEvent {
    /// They want to go on in this way, or else not at all.
    Answered(Option<Remedy>),
    /// They want to see the page of mistakes with this number, counted from 0.
    PageTurned(usize),
}

/// What is faulty, and which of the mistakes the user sees.
#[derive(Debug)]
pub struct Asked<T> {
    /// What the question is about.
    pub about: T,
    page: usize,
}

impl<T> Asked<T> {
    /// The question about this, with the first mistakes shown.
    pub fn new(about: T) -> Self {
        Self { about, page: 0 }
    }

    /// Shows this page of these mistakes, if there is one.
    pub fn turn_to(&mut self, page: usize, mistakes: usize) {
        if page < mistakes.div_ceil(PAGE) {
            self.page = page;
        }
    }

    /// The question for the user, about something with this name.
    pub fn question<'a>(&self, name: String, faults: &'a Faults) -> FaultQuestion<'a> {
        let all = &faults.mistakes;
        let start = (self.page * PAGE).min(all.len());
        let shown = start..all.len().min(start + PAGE);
        let updated = faults.updated.as_ref();
        FaultQuestion {
            name,
            mistakes: &all[shown.clone()],
            shown,
            count: all.len(),
            page: self.page,
            can_update: updated.is_some(),
            skips_some: updated.is_some_and(|updated| !updated.is_whole),
        }
    }
}

/// A question about a project or a snapshot that has edits or settings which this Cahun cannot use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaultQuestion<'a> {
    /// The name of the project or the snapshot.
    pub name: String,
    /// The mistakes to show now, each in words for the user.
    pub mistakes: &'a [String],
    /// Which ones of all those are.
    pub shown: Range<usize>,
    /// How many there are.
    pub count: usize,
    /// The number of the page that is shown, counted from 0.
    pub page: usize,
    /// Whether any faulty edit has a current version.
    pub can_update: bool,
    /// Whether something has to be left out even if current versions are used.
    pub skips_some: bool,
}

impl Faults {
    /// The state to go on with. `state` is the one without what is faulty. Gives `None` if there is no current version to use.
    pub(super) fn remedied(&self, state: PhotoState, remedy: Remedy) -> Option<PhotoState> {
        match remedy {
            Remedy::Skip => Some(state),
            Remedy::Update => self.updated.as_ref().map(|updated| updated.state.clone()),
        }
    }
}

/// What the user decided about the faults of a project.
#[derive(Debug, Clone)]
pub struct Decision {
    pub remedy: Remedy,
    /// The faults that they saw.
    pub faults: Arc<ProjectFaults>,
}

/// What is faulty in this file, if it is a project.
fn faults_of(opened: &Opened) -> Option<&Arc<ProjectFaults>> {
    match &opened.source {
        Source::Project { faults, .. } => faults.as_ref(),
        Source::Raw { .. } => None,
    }
}

impl Opening {
    /// The file was read. It is ready to take the place of the open photo, unless the user first has to say what to do about its
    /// faults. What they said about exactly the same ones still counts.
    pub(super) fn was_read(&mut self, opened: Opened) {
        let faults = faults_of(&opened);
        let is_decided = self.decision.as_ref().is_some_and(|decision| {
            faults.is_some_and(|found| {
                (&found.text, &found.faults) == (&decision.faults.text, &decision.faults.faults)
            })
        });
        if !is_decided {
            self.decision = None;
        }
        if faults.is_none() || is_decided {
            self.read = Some(opened);
        } else {
            self.asking = Some(Box::new(Asked::new(opened)));
        }
    }
}

impl State {
    /// What the user is to decide about the project that is being opened.
    pub fn project_faults(&self) -> Option<(PhotoId, FaultQuestion<'_>)> {
        let opening = self.opening.as_ref()?;
        let asked = opening.asking.as_ref()?;
        let faults = &faults_of(&asked.about)?.faults;
        let name = shortened(&name(&opening.path));
        Some((opening.id, asked.question(name, faults)))
    }

    /// The user did this about the faults of the project that is being opened. If they want none of the ways to go on, nothing was
    /// written, and the open photo stays as it is.
    pub(super) fn handle_project_faults(
        &mut self,
        id: PhotoId,
        event: FaultEvent,
    ) -> Option<Action> {
        let opening = self.opening.as_mut().filter(|opening| opening.id == id)?;
        let asked = opening.asking.as_mut()?;
        let faults = Arc::clone(faults_of(&asked.about)?);
        let remedy = match event {
            FaultEvent::PageTurned(page) => {
                asked.turn_to(page, faults.faults.mistakes.len());
                return None;
            }
            FaultEvent::Answered(None) => {
                self.opening = None;
                return None;
            }
            FaultEvent::Answered(Some(remedy)) => remedy,
        };
        if remedy == Remedy::Update && faults.faults.updated.is_none() {
            return None;
        }
        opening.decision = Some(Decision { remedy, faults });
        opening.read = opening.asking.take().map(|asked| asked.about);
        self.finish_adjustments();
        self.leave()
    }

    /// The same as [`Event::ProjectFaults`] with no way to go on, if there is such a question. Gives whether there was.
    pub(super) fn cancel_project_faults(&mut self) -> bool {
        let id = self.project_faults().map(|(id, _)| id);
        if let Some(id) = id {
            self.handle(Event::ProjectFaults(id, FaultEvent::Answered(None)));
        }
        id.is_some()
    }
}
