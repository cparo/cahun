//! Choosing a preset: the one that a raw file opens with, in the opening panel, and for the open project.

use std::path::{Path, PathBuf};

use super::{Action, Error, Failure, PhotoFile, PhotoId, PresetQuestion, PresetStep, State, name};
use crate::files::{CheckedPreset, PresetProblem};
use crate::presets::{PresetItem, StartingPreset};

use editor_core::frame::Framing;
use editor_core::state::{State as PhotoState, Step};

impl State {
    /// The preset that the raw file opens with was read. If it can be used as it is, or there is none to use, the photo is
    /// developed now.
    pub(super) fn starting_preset_read(
        &mut self,
        id: PhotoId,
        starting: StartingPreset,
    ) -> Option<Action> {
        let (last, problem) = match starting.last {
            Ok(last) => (last, None),
            Err(problem) => (None, Some(problem)),
        };
        self.presets.last_read(last.clone());
        let photo = self.photo_mut(id)?;
        if !matches!(photo.preset_step, PresetStep::Starting) {
            return None;
        }
        photo.preset_step = PresetStep::Idle;
        if let Some(problem) = problem {
            self.warnings.push(format!(
                "no preset is used, as Cahun's settings cannot be read: {problem}"
            ));
        }
        let file = last.as_deref().map(name).unwrap_or_default();
        match starting.preset {
            Some(Err(PresetProblem::Gone)) => self.warnings.push(format!(
                "no preset is used, as the file of the last one is gone: {file}"
            )),
            Some(preset) => self.take_preset(file, preset),
            None => {}
        }
        self.begin()
    }

    /// Develops the photo, unless that has begun already or the user is to answer a question first.
    fn begin(&mut self) -> Option<Action> {
        let photo = self.photo.as_mut()?;
        let is_idle = matches!(photo.preset_step, PresetStep::Idle);
        (is_idle && !photo.has_begun).then(|| photo.develop())
    }

    /// Whether the user can choose a preset in the selector now.
    pub(super) fn can_pick_preset(&self) -> bool {
        let Some(photo) = &self.photo else {
            return false;
        };
        let is_free = matches!(&photo.file, PhotoFile::Raw(raw) if !raw.is_starting);
        is_free && matches!(photo.preset_step, PresetStep::Idle) && !self.is_choosing
    }

    /// Whether the user can apply a preset to the open project now.
    pub fn can_apply_preset(&self) -> bool {
        self.is_project_free()
    }

    /// Whether the user can begin something new with the open project: there is one, it is not about to close, and no dialog
    /// is open.
    pub(super) fn is_project_free(&self) -> bool {
        let Some(photo) = &self.photo else {
            return false;
        };
        matches!(photo.file, PhotoFile::Project(_))
            && matches!(photo.preset_step, PresetStep::Idle)
            && photo.export_panel.is_none()
            && !self.is_in_snapshots()
            && self.question().is_none()
            && self.project_faults().is_none()
            && self.comments_question().is_none()
            && !self.is_choosing
            && !self.is_leaving()
    }

    /// The user chose this in the selector.
    pub(super) fn pick_preset(&mut self, item: PresetItem) -> Option<Action> {
        if !self.can_pick_preset() {
            return None;
        }
        self.error
            .take_if(|error| error.failure == Failure::UsingPreset);
        match item {
            PresetItem::ChooseFile => self.choose_preset(false),
            // Read again even if it is chosen already, as the user may have changed it in a text editor.
            PresetItem::File(file) => self.read_preset(file.path),
            PresetItem::None => {
                let photo = self.photo.as_mut()?;
                let state = PhotoState::opening(&photo.sensor);
                if let PhotoFile::Raw(raw) = &mut photo.file {
                    raw.preset = None;
                }
                self.give(&state);
                None
            }
        }
    }

    /// Lets the user choose the file of a preset, in the presets folder first if this says so.
    pub(super) fn choose_preset(&mut self, is_in_folder: bool) -> Option<Action> {
        let id = self.photo.as_ref()?.id;
        // A second dialog would only cover the first.
        let is_first = !std::mem::replace(&mut self.is_choosing, true);
        is_first.then_some(Action::ChoosePreset(id, is_in_folder))
    }

    /// Starts to read the preset that the user chose.
    pub(super) fn read_preset(&mut self, path: PathBuf) -> Option<Action> {
        let photo = self.photo.as_mut()?;
        photo.preset_step = PresetStep::Reading(path.clone());
        Some(Action::ReadPreset(photo.id, path))
    }

    /// That preset was read. `None` if it is not wanted any more.
    pub(super) fn preset_read(
        &mut self,
        id: PhotoId,
        path: &Path,
        preset: Result<CheckedPreset, PresetProblem>,
    ) -> Option<()> {
        let photo = self.photo_mut(id)?;
        if !matches!(&photo.preset_step, PresetStep::Reading(read) if read == path) {
            return None;
        }
        photo.preset_step = PresetStep::Idle;
        self.take_preset(name(path), preset);
        Some(())
    }

    /// Uses the preset that was read from the file with this name, or asks first if it has mistakes. If it cannot be used,
    /// everything stays as it is, and an error says why.
    fn take_preset(&mut self, file: String, preset: Result<CheckedPreset, PresetProblem>) {
        match preset {
            Ok(preset) if preset.mistakes.is_empty() => self.use_preset(preset),
            Ok(preset) => {
                if let Some(photo) = &mut self.photo {
                    photo.preset_step = PresetStep::Asking(Box::new(preset));
                }
            }
            Err(problem) => {
                let problem = match &problem {
                    PresetProblem::Gone => "the file is no longer there",
                    PresetProblem::Unusable(problem) => problem,
                };
                self.error = Some(Error::new(Failure::UsingPreset, file, problem));
            }
        }
    }

    /// Gives the open photo this preset.
    fn use_preset(&mut self, preset: CheckedPreset) {
        if self.question().is_some() {
            // A save failed in the instant in which the preset was read. The user has to answer that first.
            let file = name(&preset.file.path);
            self.warnings.push(format!(
                "the preset was not applied, as the project is not saved: {file}"
            ));
            return;
        }
        let Some(photo) = &mut self.photo else {
            return;
        };
        let framing = Framing::of(&photo.sensor);
        let state = match &mut photo.file {
            PhotoFile::Raw(raw) => {
                self.presets.offer(Some(&preset.file));
                raw.preset = Some(preset.file);
                preset.state.suited_to(&framing)
            }
            // That is all it takes to use it there. A raw file's preset is used once it has a project or an export.
            PhotoFile::Project(editing) => {
                self.presets.used(Some(preset.file.path));
                (preset.state).applied_over(editing.state(), &framing)
            }
        };
        self.give(&state);
    }

    /// Gives the open photo all that is in this state, and selects its first step.
    fn give(&mut self, state: &PhotoState) {
        let Some(photo) = &mut self.photo else {
            return;
        };
        match &mut photo.file {
            PhotoFile::Raw(raw) => {
                raw.state = state.clone();
                raw.selected = Step::first(state);
            }
            PhotoFile::Project(editing) => editing.apply_preset(state),
        }
        self.was_given(state);
    }

    /// The open photo was given all that is in this state, and its first step is selected.
    pub(super) fn was_given(&mut self, state: &PhotoState) {
        let Some(photo) = &mut self.photo else {
            return;
        };
        photo.unchecked_stage = Some(state.sensor_stage);
        self.scroll.show(Step::SensorStage, state.chain.edits.len());
        // It may need no other sensor stage than the photo has.
        self.update_warnings(None);
    }

    /// What the user is to decide about a preset with mistakes.
    pub fn preset_question(&self) -> Option<PresetQuestion<'_>> {
        match &self.photo.as_ref()?.preset_step {
            PresetStep::Asking(preset) => Some(PresetQuestion {
                file: name(&preset.file.path),
                mistakes: &preset.mistakes,
            }),
            _ => None,
        }
    }

    /// The user wants to use that preset without what is faulty, or else not at all. Then the last choice stays.
    pub(super) fn answer_preset(&mut self, is_used: bool) -> Option<Action> {
        let photo = self.photo.as_mut()?;
        photo.preset_step = match std::mem::replace(&mut photo.preset_step, PresetStep::Idle) {
            PresetStep::Asking(preset) => {
                if is_used {
                    self.use_preset(*preset);
                }
                return self.begin();
            }
            other => other,
        };
        None
    }
}
