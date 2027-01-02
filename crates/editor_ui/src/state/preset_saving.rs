//! Saving a preset made from the open project.

use std::sync::Arc;

use super::{Action, Error, Failure, PhotoId, State, name};
use crate::files::{ChosenPlace, NewPreset, PresetSaveError, Project};

/// A preset that is being saved, or waits for an answer. The photo may have been closed without saving meanwhile.
#[derive(Debug)]
pub struct PresetSaving {
    /// The project that it was made from.
    project: Arc<dyn Project>,
    preset: NewPreset,
    /// Whether the user is to say if it may replace a file with comments.
    asking: Option<CommentsQuestion>,
}

/// A question about the comments in a file that a preset is to replace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentsQuestion {
    /// The name of the file.
    pub file: String,
    /// Whether it has comments for certain.
    pub is_certain: bool,
}

impl State {
    /// Whether the user can save a preset now. What applying one needs is needed for this too.
    pub fn can_save_preset(&self) -> bool {
        self.can_apply_preset() && self.preset_saving.is_none()
    }

    /// Lets the user choose where to save a preset made from the open project.
    pub(super) fn choose_preset_place(&mut self) -> Option<Action> {
        if !self.can_save_preset() {
            return None;
        }
        self.finish_adjustments();
        let id = self.photo.as_ref()?.id;
        let project = self.editing()?.project().path();
        self.is_choosing = true;
        Some(Action::ChoosePresetPlace(id, project))
    }

    /// Starts to save a preset at this place, made from the project as it is now.
    pub(super) fn save_preset(&mut self, id: PhotoId, place: ChosenPlace) -> Option<Action> {
        if self.preset_saving.is_some() {
            return None;
        }
        self.photo_mut(id)?;
        self.finish_adjustments();
        let sensor = Arc::clone(&self.photo.as_ref()?.sensor);
        let editing = self.editing()?;
        let project = Arc::clone(editing.project());
        let preset = NewPreset {
            sensor,
            state: editing.state().clone(),
            place,
            may_lose_comments: false,
        };
        self.error
            .take_if(|error| error.failure == Failure::SavingPreset);
        self.preset_saving = Some(PresetSaving {
            project: Arc::clone(&project),
            preset: preset.clone(),
            asking: None,
        });
        Some(Action::SavePreset(project, preset))
    }

    /// That has ended. It may have to ask first.
    pub(super) fn preset_saved(&mut self, result: Result<(), PresetSaveError>) -> Option<Action> {
        let mut saving = self.preset_saving.take()?;
        let file = name(&saving.preset.place.path);
        let is_certain = match result {
            Ok(()) => {
                self.presets.refresh();
                return self.leave();
            }
            Err(PresetSaveError::Failed(problem)) => {
                return self.fail(Error::new(Failure::SavingPreset, file, &problem));
            }
            Err(PresetSaveError::LosesComments) => true,
            Err(PresetSaveError::MayLoseComments) => false,
        };
        saving.asking = Some(CommentsQuestion { file, is_certain });
        self.preset_saving = Some(saving);
        self.leave()
    }

    /// What the user is to decide about the comments in the file that a preset replaces.
    pub fn comments_question(&self) -> Option<CommentsQuestion> {
        self.preset_saving.as_ref()?.asking.clone()
    }

    /// The user agrees to lose the comments, or else wants no preset saved. Then the photo also stays open.
    pub(super) fn answer_comments(&mut self, may_lose: bool) -> Option<Action> {
        let mut saving = self
            .preset_saving
            .take_if(|saving| saving.asking.is_some())?;
        if !may_lose {
            if self.is_leaving() {
                self.cancel_question();
            }
            return None;
        }
        saving.asking = None;
        saving.preset.may_lose_comments = true;
        let action = Action::SavePreset(Arc::clone(&saving.project), saving.preset.clone());
        self.preset_saving = Some(saving);
        Some(action)
    }
}
