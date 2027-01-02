//! Taking snapshots of the open project, and the list in which the user restores, renames and deletes them.

use std::sync::Arc;

use editor_core::printable::printable;
use editor_core::snapshot::{LocalTime, Snapshot};
use editor_core::state::State as PhotoState;

use super::faults::{Asked, FaultEvent, FaultQuestion};
use super::{Action, Error, Failure, PhotoFile, PhotoId, Quitting, State};
use crate::files::{Faults, Project, ReadSnapshot, WantedSnapshot};

/// The most characters of a name that the user types. A name in a file can be longer.
const MAX_TYPED: usize = 200;

/// The most characters of a name that are shown.
const MAX_SHOWN: usize = 60;

/// Something that happened to the snapshots, or to the dialogs about them.
#[derive(Debug, Clone)]
pub enum SnapshotEvent {
    /// The user wants to take a snapshot.
    Asked,
    /// This is the time to take it at, if nothing went wrong.
    Timed(PhotoId, Result<LocalTime, String>),
    /// The field of the name now holds this.
    NameTyped(String),
    /// The user wants the snapshot with this name, or the selected one to have it.
    NameEntered,
    /// The user wants to see all snapshots.
    ListAsked,
    /// The list was scrolled this far down, in logical pixels.
    Scrolled(f32),
    /// The user selected the snapshot with this number.
    Selected(u16),
    /// The user wants to rename the selected one.
    RenameAsked,
    /// The user wants to delete it, and is to confirm that.
    DeleteAsked,
    /// The user confirmed that.
    DeleteConfirmed,
    /// The user wants to restore it.
    RestoreAsked,
    /// The snapshot with this number was read, or says why it cannot be used. This is the time now.
    Read(PhotoId, u16, Result<ReadSnapshot, String>, LocalTime),
    /// The user did this about what is faulty in it.
    Faults(FaultEvent),
    /// The user wants to restore it although no snapshot has the photo as it is now. This says whether to take one first.
    RestoreConfirmed(bool),
    /// The user wants to go back, or to close the dialog if there is nothing to go back to.
    Cancelled,
}

/// What the user does with snapshots now.
#[derive(Debug, Default)]
pub enum SnapshotStep {
    /// Nothing.
    #[default]
    Idle,
    /// A snapshot is to be taken, and the time is not known yet.
    Timing,
    /// The user gives it a name.
    Naming {
        /// When it is taken.
        time: LocalTime,
        name: String,
    },
    /// The list is open.
    List(List),
}

/// The list of all snapshots.
#[derive(Debug)]
pub struct List {
    /// The number of the one that is selected.
    selected: Option<u16>,
    /// How far down the list is scrolled.
    scroll: f32,
    step: ListStep,
}

/// What the user does in the list.
#[derive(Debug)]
enum ListStep {
    /// They choose what to do.
    Choosing,
    /// They type another name for the selected one.
    Renaming(String),
    /// They are to say whether to delete it.
    Deleting,
    /// It is being read, to restore it.
    Reading,
    /// It has faults, and they are to say what to do about those. That comes before any question about the present state.
    Faulty(Box<Asked<Faulty>>),
    /// It has this state, and they are to say what to do about the present one. It is this time now.
    Asking(Box<PhotoState>, LocalTime),
}

/// A snapshot with faults that was read.
#[derive(Debug)]
struct Faulty {
    /// What it has without them.
    state: PhotoState,
    faults: Faults,
    /// Whether any snapshot keeps the present state.
    is_current_kept: bool,
    /// The time now.
    now: LocalTime,
}

/// The dialog about snapshots that is shown.
#[derive(Debug)]
pub enum SnapshotDialog<'a> {
    /// The name of a new snapshot, or a new name for one.
    Name {
        /// What the field holds.
        name: &'a str,
        /// Whether the snapshot is new.
        is_new: bool,
    },
    /// The list.
    List {
        /// All of them, the oldest first.
        snapshots: &'a [Snapshot],
        /// The number of the one that is selected.
        selected: Option<u16>,
        /// How far down the list is scrolled.
        scroll: f32,
        /// Whether the selected one is being read, so that nothing else can be done.
        is_reading: bool,
    },
    /// The question whether to delete this one.
    Delete(&'a Snapshot),
    /// The question what to do about the faults of the one to restore.
    Faults(FaultQuestion<'a>),
    /// The question what to do about the present state before this one is restored.
    Restore {
        /// The one to restore.
        snapshot: &'a Snapshot,
        /// Whether there is room for another.
        can_take: bool,
    },
}

/// What to call a snapshot in the window: the start of its name, on one line.
pub fn shown_name(snapshot: &Snapshot) -> String {
    shortened(&snapshot.name)
}

/// The start of this name, on one line.
pub(super) fn shortened(name: &str) -> String {
    let (name, is_cut) = cut(name, MAX_SHOWN);
    match (name.trim().is_empty(), is_cut) {
        (true, false) => "(no name)".to_owned(),
        (_, true) => format!("{name}…"),
        (false, false) => name,
    }
}

/// The start of this name with at most so many characters, and whether that is not all of it.
fn cut(name: &str, most: usize) -> (String, bool) {
    let end = name.char_indices().nth(most).map(|(at, _)| at);
    (printable(&name[..end.unwrap_or(name.len())]), end.is_some())
}

/// What the field holds first when the user renames this one.
fn name_to_change(snapshot: &Snapshot) -> String {
    cut(&snapshot.name, MAX_TYPED).0
}

impl State {
    /// Whether the user can take, restore, rename or delete snapshots now.
    pub fn can_use_snapshots(&self) -> bool {
        self.is_project_free()
    }

    /// Whether the user can take a snapshot now.
    pub fn can_take_snapshot(&self) -> bool {
        let is_full = |editing: &crate::editing::Editing| editing.snapshots().is_full();
        self.can_use_snapshots() && !self.editing().is_some_and(is_full)
    }

    /// Whether a dialog about snapshots is open or about to open.
    pub(super) fn is_in_snapshots(&self) -> bool {
        let step = self.photo.as_ref().map(|photo| &photo.snapshot_step);
        step.is_some_and(|step| !matches!(step, SnapshotStep::Idle))
    }

    fn snapshot_step(&mut self) -> Option<&mut SnapshotStep> {
        Some(&mut self.photo.as_mut()?.snapshot_step)
    }

    fn snapshot_list(&mut self) -> Option<&mut List> {
        match self.snapshot_step()? {
            SnapshotStep::List(list) => Some(list),
            _ => None,
        }
    }

    /// The list, while the user chooses what to do in it.
    fn free_list(&mut self) -> Option<&mut List> {
        self.snapshot_list()
            .filter(|list| matches!(list.step, ListStep::Choosing))
    }

    /// The snapshot that is selected in the list.
    fn selected_snapshot(&self) -> Option<&Snapshot> {
        match &self.photo.as_ref()?.snapshot_step {
            SnapshotStep::List(list) => self.editing()?.snapshots().get(list.selected?),
            _ => None,
        }
    }

    /// The dialog about snapshots that is shown, if any.
    pub fn snapshot_dialog(&self) -> Option<SnapshotDialog<'_>> {
        let snapshots = self.editing()?.snapshots();
        let list = match &self.photo.as_ref()?.snapshot_step {
            SnapshotStep::Idle | SnapshotStep::Timing => return None,
            SnapshotStep::Naming { name, .. } => {
                return Some(SnapshotDialog::Name { name, is_new: true });
            }
            SnapshotStep::List(list) => list,
        };
        Some(match &list.step {
            ListStep::Choosing | ListStep::Reading => SnapshotDialog::List {
                snapshots: snapshots.all(),
                selected: list.selected,
                scroll: list.scroll,
                is_reading: matches!(list.step, ListStep::Reading),
            },
            ListStep::Renaming(name) => SnapshotDialog::Name {
                name,
                is_new: false,
            },
            ListStep::Deleting => SnapshotDialog::Delete(self.selected_snapshot()?),
            ListStep::Faulty(asked) => {
                let name = shown_name(self.selected_snapshot()?);
                SnapshotDialog::Faults(asked.question(name, &asked.about.faults))
            }
            ListStep::Asking(..) => SnapshotDialog::Restore {
                snapshot: self.selected_snapshot()?,
                can_take: !snapshots.is_full(),
            },
        })
    }

    /// Takes in what happened, and gives the work to do next.
    pub(super) fn handle_snapshot(&mut self, event: SnapshotEvent) -> Option<Action> {
        match event {
            SnapshotEvent::Asked => {
                self.menu = None;
                if self.can_take_snapshot() {
                    self.finish_adjustments();
                    *self.snapshot_step()? = SnapshotStep::Timing;
                    return Some(Action::TellTime(self.photo.as_ref()?.id));
                }
            }
            SnapshotEvent::Timed(id, time) => {
                let photo = self.photo_mut(id)?;
                if !matches!(photo.snapshot_step, SnapshotStep::Timing) {
                    return None;
                }
                match time {
                    Ok(time) => {
                        let name = time.to_string();
                        photo.snapshot_step = SnapshotStep::Naming { time, name };
                        return Some(Action::TypeSnapshotName);
                    }
                    Err(problem) => {
                        photo.snapshot_step = SnapshotStep::Idle;
                        let name = photo.name.clone();
                        self.error = Some(Error::new(Failure::TakingSnapshot, name, &problem));
                    }
                }
            }
            SnapshotEvent::NameTyped(text) => {
                let letters = text.chars().filter(|letter| !letter.is_control());
                let text = letters.take(MAX_TYPED).collect();
                match self.snapshot_step()? {
                    SnapshotStep::Naming { name, .. }
                    | SnapshotStep::List(List {
                        step: ListStep::Renaming(name),
                        ..
                    }) => *name = text,
                    _ => {}
                }
            }
            SnapshotEvent::NameEntered => return self.name_entered(),
            SnapshotEvent::ListAsked => {
                self.menu = None;
                if self.can_use_snapshots() {
                    self.finish_adjustments();
                    let newest = self.editing()?.snapshots().all().last();
                    let list = List {
                        selected: newest.map(Snapshot::number),
                        scroll: 0.0,
                        step: ListStep::Choosing,
                    };
                    *self.snapshot_step()? = SnapshotStep::List(list);
                }
            }
            SnapshotEvent::Scrolled(scroll) => self.snapshot_list()?.scroll = scroll,
            SnapshotEvent::Selected(number) => self.free_list()?.selected = Some(number),
            SnapshotEvent::RenameAsked => {
                let name = name_to_change(self.selected_snapshot()?);
                self.free_list()?.step = ListStep::Renaming(name);
                return Some(Action::TypeSnapshotName);
            }
            SnapshotEvent::DeleteAsked => {
                self.selected_snapshot()?;
                self.free_list()?.step = ListStep::Deleting;
            }
            SnapshotEvent::DeleteConfirmed => return self.delete_snapshot(),
            SnapshotEvent::RestoreAsked => return self.read_snapshot(),
            SnapshotEvent::Read(id, number, read, now) => {
                return self.snapshot_read(id, number, read, now);
            }
            SnapshotEvent::Faults(event) => return self.faults_handled(event),
            SnapshotEvent::RestoreConfirmed(takes_first) => {
                return self.restore_asked(takes_first);
            }
            SnapshotEvent::Cancelled => return self.cancel_snapshots(),
        }
        None
    }

    /// The list shows again, as it was.
    fn show_list(&mut self) -> Option<Action> {
        let list = self.snapshot_list()?;
        list.step = ListStep::Choosing;
        Some(Action::ScrollSnapshots(list.scroll))
    }

    /// Takes the snapshot with the name in the field, or gives the selected one that name.
    fn name_entered(&mut self) -> Option<Action> {
        match std::mem::take(self.snapshot_step()?) {
            SnapshotStep::Naming { time, name } => {
                self.editing_mut()?.take_snapshot(&name, time);
                None
            }
            SnapshotStep::List(List {
                selected,
                scroll,
                step: ListStep::Renaming(name),
            }) => {
                *self.snapshot_step()? = SnapshotStep::List(List {
                    selected,
                    scroll,
                    step: ListStep::Choosing,
                });
                let snapshot = self.selected_snapshot()?;
                // The field can have less than the whole name, which then must not replace it.
                if name != name_to_change(snapshot) {
                    let number = snapshot.number();
                    self.editing_mut()?.rename_snapshot(number, &name);
                }
                self.show_list()
            }
            other => {
                *self.snapshot_step()? = other;
                None
            }
        }
    }

    /// Deletes the selected one, as the user confirmed, and selects its neighbor.
    fn delete_snapshot(&mut self) -> Option<Action> {
        if !matches!(self.snapshot_list()?.step, ListStep::Deleting) {
            return None;
        }
        let number = self.selected_snapshot()?.number();
        let editing = self.editing_mut()?;
        editing.delete_snapshot(number);
        let all = editing.snapshots().all();
        // The one below it in the list, which shows the newest first, or else the one above.
        let older = all.iter().rfind(|other| other.number() < number);
        let selected = older.or(all.first()).map(Snapshot::number);
        self.snapshot_list()?.selected = selected;
        self.show_list()
    }

    /// Starts to read the selected one, to restore it.
    fn read_snapshot(&mut self) -> Option<Action> {
        let snapshot = self.selected_snapshot()?.clone();
        self.free_list()?.step = ListStep::Reading;
        self.error
            .take_if(|error| error.failure == Failure::RestoringSnapshot);
        let id = self.photo.as_ref()?.id;
        let editing = self.editing()?;
        let wanted = WantedSnapshot {
            snapshot,
            current: editing.state().clone(),
            snapshots: editing.snapshots().clone(),
        };
        let project: Arc<dyn Project> = Arc::clone(editing.project());
        Some(Action::ReadSnapshot(id, project, wanted))
    }

    /// That was done. Restores it, unless the user is first to say what to do about the present state.
    fn snapshot_read(
        &mut self,
        id: PhotoId,
        number: u16,
        read: Result<ReadSnapshot, String>,
        now: LocalTime,
    ) -> Option<Action> {
        self.photo_mut(id)?;
        let is_asking = self.question().is_some();
        let list = self.snapshot_list()?;
        if !matches!(list.step, ListStep::Reading) || list.selected != Some(number) {
            return None;
        }
        match read {
            // A save failed meanwhile. The user has to answer that first, and can then try again.
            _ if is_asking => {
                list.step = ListStep::Choosing;
                return None;
            }
            Ok(ReadSnapshot {
                state,
                faults: Some(faults),
                is_current_kept,
                ..
            }) => {
                let faulty = Faulty {
                    state,
                    faults,
                    is_current_kept,
                    now,
                };
                list.step = ListStep::Faulty(Box::new(Asked::new(faulty)));
            }
            Ok(read) if read.is_current => *self.snapshot_step()? = SnapshotStep::Idle,
            Ok(read) => self.restore_or_ask(read.state, read.is_current_kept, now)?,
            Err(problem) => {
                let name = shown_name(self.selected_snapshot()?);
                *self.snapshot_step()? = SnapshotStep::Idle;
                return self.fail(Error::new(Failure::RestoringSnapshot, name, &problem));
            }
        }
        self.leave()
    }

    /// Restores this state if a snapshot keeps the present one, or else asks what to do about that.
    fn restore_or_ask(
        &mut self,
        state: PhotoState,
        is_current_kept: bool,
        now: LocalTime,
    ) -> Option<()> {
        if is_current_kept {
            return self.restore(&state);
        }
        self.snapshot_list()?.step = ListStep::Asking(Box::new(state), now);
        Some(())
    }

    /// The user did this about the faults of the snapshot to restore, which itself stays as it is.
    fn faults_handled(&mut self, event: FaultEvent) -> Option<Action> {
        let ListStep::Faulty(asked) = &mut self.snapshot_list()?.step else {
            return None;
        };
        let remedy = match event {
            FaultEvent::PageTurned(page) => {
                let mistakes = asked.about.faults.mistakes.len();
                asked.turn_to(page, mistakes);
                return None;
            }
            FaultEvent::Answered(None) => return self.cancel_snapshots(),
            FaultEvent::Answered(Some(remedy)) => remedy,
        };
        let Faulty {
            state,
            faults,
            is_current_kept,
            now,
        } = &asked.about;
        let state = faults.remedied(state.clone(), remedy)?;
        let (is_current_kept, now) = (*is_current_kept, *now);
        if self.editing()?.state() == &state {
            // Nothing that can be used in it differs from what is shown.
            *self.snapshot_step()? = SnapshotStep::Idle;
        } else {
            self.restore_or_ask(state, is_current_kept, now)?;
        }
        self.leave()
    }

    /// The user wants to restore it in any case, and this says whether to take a snapshot of the present state first.
    fn restore_asked(&mut self, takes_first: bool) -> Option<Action> {
        let list = self.snapshot_list()?;
        let (state, now) = match std::mem::replace(&mut list.step, ListStep::Choosing) {
            ListStep::Asking(state, now) => (state, now),
            other => {
                list.step = other;
                return None;
            }
        };
        if takes_first {
            self.editing_mut()?.take_snapshot(&now.to_string(), now);
        }
        self.restore(&state)?;
        self.leave()
    }

    /// Gives the photo all that is in this state, which a snapshot kept, and closes the list.
    fn restore(&mut self, state: &PhotoState) -> Option<()> {
        *self.snapshot_step()? = SnapshotStep::Idle;
        if let PhotoFile::Project(editing) = &mut self.photo.as_mut()?.file {
            editing.restore(state);
        }
        self.was_given(state);
        Some(())
    }

    /// Goes back to the list from what the user does in it, or else closes the dialog.
    pub(super) fn cancel_snapshots(&mut self) -> Option<Action> {
        if self.is_asking_to_restore() && self.is_leaving() {
            self.cancel_question();
        }
        match self.snapshot_step()? {
            SnapshotStep::List(list) if !matches!(list.step, ListStep::Choosing) => {
                self.show_list()
            }
            step => {
                *step = SnapshotStep::Idle;
                None
            }
        }
    }

    /// Whether the user is to answer a question before a snapshot is restored.
    fn is_asking_to_restore(&self) -> bool {
        let dialog = self.snapshot_dialog();
        matches!(
            dialog,
            Some(SnapshotDialog::Restore { .. } | SnapshotDialog::Faults(_))
        )
    }

    /// Whether the photo waits for a snapshot that the user wants to restore before it closes, and what to tell the
    /// system then, if anything.
    pub(super) fn wait_for_snapshot(&mut self) -> Option<Option<Action>> {
        if self.is_asking_to_restore() {
            // macOS waits only so long for an answer, and the user may take longer.
            let is_system = self.quitting == Some(Quitting::System);
            return Some(is_system.then(|| {
                self.quitting = Some(Quitting::Window);
                Action::AnswerQuit(false)
            }));
        }
        let list = self.snapshot_list()?;
        matches!(list.step, ListStep::Reading).then_some(None)
    }
}
