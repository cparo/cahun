//! The open project: its edits as they change, what can be undone, and when to save. Like `state`, it does nothing itself.

use std::path::PathBuf;
use std::sync::Arc;

use editor_core::PickError;
use editor_core::develop::WhiteBalanceSetting;
use editor_core::edit::{Edit, EditChain, EditKind};
use editor_core::export::ExportSettings;
use editor_core::frame::Framing;
use editor_core::hot_pixels::HotPixelFix;
use editor_core::snapshot::{Kept, LocalTime, Snapshots};
use editor_core::state::{State, Step};
use editor_core::white_balance::{ChosenLight, Light};

use crate::curve_pointer::Hold;
use crate::files::{ChosenPlace, Project, SaveError};
use crate::history::History;
use crate::numbers::{Number, Shown};
use crate::strip::Drag;

mod compose;
mod curve;
mod straighten;

use compose::HeldFrame;
use straighten::Straightening;

/// What the user types something into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Number(Number),
    /// The ratio of a compose edit.
    Ratio,
}

/// The open project, whose edits the user changes.
#[derive(Debug)]
pub struct Editing {
    project: Arc<dyn Project>,
    /// What the controls show, which changes while one moves.
    state: State,
    /// The light that the camera found, if its levels suit any.
    as_shot: Option<Light>,
    /// The size of the photo and the ratio set in the camera.
    framing: Framing,
    /// The step whose controls are shown.
    selected: Step,
    /// The white balance picker, while it is in use.
    picker: Option<Picker>,
    /// The selected point of the tone curve whose controls are shown, if any.
    point: Option<usize>,
    /// What the pointer holds of that curve, if anything.
    hold: Option<Hold>,
    /// What it holds of the frame of a compose edit, if anything.
    frame: Option<HeldFrame>,
    /// The protractor, and what turns the photo.
    straightening: Straightening,
    /// The edit that the pointer holds in the strip, if any.
    drag: Option<Drag>,
    /// The finished changes.
    history: History,
    /// Whether a control has moved and was not let go yet.
    is_moving: bool,
    /// The state after the last adjustment that was finished, which is what is saved.
    finished: State,
    /// The project's snapshots. Changes to them are no steps to undo.
    snapshots: Snapshots,
    /// What the user has typed into a field and not entered yet.
    typed: Option<(Field, String)>,
    /// Whether that was entered and is not allowed.
    is_typed_wrong: bool,
    /// Whether the finished state or the snapshots are neither in the file nor on its way there.
    is_unsaved: bool,
    /// Whether to start a save as soon as none is running.
    is_due: bool,
    is_saving: bool,
    /// Whether the user agreed that the next save replaces what somebody else did to the file.
    may_replace: bool,
    /// The file that the next save goes to, if the user chose another.
    place: Option<ChosenPlace>,
    /// The save that is running, if it goes to another file although nothing was wrong with this one.
    copying: Option<Copying>,
    /// Why the last save failed, until one succeeds.
    problem: Option<SaveError>,
    /// Whether the user is to say what to do about that.
    is_asking: bool,
}

/// The white balance picker, which waits for the user to click a place in the photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Picker {
    /// Why the last place clicked gave no white balance.
    pub problem: Option<PickError>,
}

/// A save that goes to another file although nothing is wrong with the project's own.
#[derive(Debug)]
struct Copying {
    /// Where it goes.
    place: PathBuf,
    /// Whether the project's own file did not have everything when it began.
    was_unsaved: bool,
}

/// What a save needs.
#[derive(Debug, Clone)]
pub struct Save {
    /// The project to save.
    pub project: Arc<dyn Project>,
    /// The state to save it with.
    pub state: State,
    /// The snapshots to save with it.
    pub snapshots: Snapshots,
    /// Whether to go on even if somebody else has changed or removed the file.
    pub may_replace: bool,
    /// Another file to save it in, if the user chose one.
    pub place: Option<ChosenPlace>,
}

impl Editing {
    /// This project, which was just read or saved with this state. The controls of this step are shown. `as_shot` is
    /// the light that the camera found, and `framing` the size of the photo and the ratio set there.
    pub fn new(
        project: Arc<dyn Project>,
        state: State,
        as_shot: Option<Light>,
        framing: Framing,
        selected: Step,
    ) -> Self {
        Self {
            as_shot,
            framing,
            selected,
            picker: None,
            point: None,
            hold: None,
            frame: None,
            straightening: Straightening::default(),
            drag: None,
            history: History::default(),
            project,
            finished: state.clone(),
            state,
            snapshots: Snapshots::default(),
            is_moving: false,
            typed: None,
            is_typed_wrong: false,
            is_unsaved: false,
            is_due: false,
            is_saving: false,
            may_replace: false,
            place: None,
            copying: None,
            problem: None,
            is_asking: false,
        }
    }

    /// The same project, which has these snapshots in its file.
    pub fn with_snapshots(self, snapshots: Snapshots) -> Self {
        Self { snapshots, ..self }
    }

    /// The project.
    pub fn project(&self) -> &Arc<dyn Project> {
        &self.project
    }

    /// The state that the controls show, in the middle of an adjustment too.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Whether a control has moved and was not let go yet.
    pub fn is_moving(&self) -> bool {
        self.is_moving
    }

    /// The step whose controls are shown.
    pub fn selected(&self) -> Step {
        self.selected
    }

    /// The edit whose controls are shown. `None` for the sensor stage.
    pub fn selected_edit(&self) -> Option<&Edit> {
        match self.selected {
            Step::SensorStage => None,
            Step::Edit(at) => self.state.chain.edits.get(at),
        }
    }

    /// Shows the controls of this step. That finishes what was done to the last one. Of a tone curve, no point is
    /// selected at first.
    pub fn select(&mut self, step: Step) {
        if step != self.selected || self.point.is_some() {
            self.settle();
            self.go_to(step);
            self.point = None;
        }
    }

    /// Selects this step. The picker is of use only for the sensor stage.
    fn go_to(&mut self, step: Step) {
        if step != self.selected {
            self.point = None;
            self.straightening = Straightening::default();
        }
        self.selected = step;
        if step != Step::SensorStage {
            self.picker = None;
        }
    }

    /// Finishes an adjustment, and takes what was typed if it is allowed.
    fn settle(&mut self) {
        self.drop_curve();
        self.drop_frame();
        self.enter_typed();
        self.clear_typed();
    }

    /// The selected step's settings that are numbers.
    pub fn numbers(&self) -> &'static [Number] {
        Number::of_step(&self.state, self.selected, self.point)
    }

    /// What the numbers depend on besides the state.
    fn shown(&self) -> Shown {
        Shown {
            as_shot: self.as_shot,
            point: self.point,
            framing: Some(self.framing),
        }
    }

    /// This number in the selected step. `None` if that has no such setting, or if it is part of a white balance as
    /// shot that suits no light.
    pub fn value(&self, number: Number) -> Option<f32> {
        number.get(&self.state, self.selected, self.shown())
    }

    /// What its field shows when nothing was typed.
    fn shown_text(&self, number: Number) -> String {
        let value = self.value(number);
        value.map_or_else(String::new, |value| number.text(value))
    }

    /// What its field shows.
    pub fn text(&self, number: Number) -> String {
        self.field_text(Field::Number(number))
    }

    /// What this field shows when nothing was typed.
    fn untyped_text(&self, field: Field) -> String {
        match field {
            Field::Number(number) => self.shown_text(number),
            Field::Ratio => self.shown_ratio(),
        }
    }

    /// What this field shows.
    fn field_text(&self, field: Field) -> String {
        match &self.typed {
            Some((typed_for, text)) if *typed_for == field => text.clone(),
            _ => self.untyped_text(field),
        }
    }

    /// Whether what the user entered in this field is not allowed.
    fn is_wrong(&self, field: Field) -> bool {
        let typed = self.typed.as_ref();
        self.is_typed_wrong && typed.is_some_and(|(typed, _)| *typed == field)
    }

    /// What is wrong with what the user entered for it, if anything.
    pub fn problem_with(&self, number: Number) -> Option<String> {
        let is_wrong = self.is_wrong(Field::Number(number));
        let allowed = || number.allowed(&self.state, self.selected, self.shown());
        is_wrong.then(|| format!("Enter {}.", allowed()))
    }

    /// Finishes what was typed into another field than this.
    fn leave_others(&mut self, field: Field) {
        if self
            .typed
            .as_ref()
            .is_some_and(|(typed, _)| *typed != field)
        {
            self.settle();
        }
    }

    /// The slider of this number moved to this place.
    pub fn move_number(&mut self, number: Number, place: f32) {
        self.leave_others(Field::Number(number));
        self.clear_typed();
        let moved = self.set_number(number, true, |editing| {
            let shown = editing.shown();
            number.move_to(&mut editing.state, editing.selected, shown, place)
        });
        self.is_moving |= moved.is_some();
    }

    /// The field of this number now holds this.
    pub fn type_number(&mut self, number: Number, text: String) {
        self.type_in(Field::Number(number), text);
    }

    /// This field now holds this.
    fn type_in(&mut self, field: Field, text: String) {
        self.leave_others(field);
        self.typed = Some((field, text));
        self.is_typed_wrong = false;
    }

    /// Forgets what was typed and not entered. Gives whether there was anything.
    pub fn clear_typed(&mut self) -> bool {
        self.is_typed_wrong = false;
        self.typed.take().is_some()
    }

    /// Takes the number or the ratio that was typed, if it is allowed, and finishes the adjustment.
    pub fn enter_typed(&mut self) {
        if let Some((field, text)) = self.typed.take() {
            // What the field showed already can be a rounded number, which must not replace the exact one. Nor must it
            // replace a white balance as shot.
            let is_shown = text == self.untyped_text(field);
            if !is_shown && self.set_typed(field, &text).is_none() {
                self.is_typed_wrong = true;
                self.typed = Some((field, text));
            }
        }
        self.finish();
    }

    /// Sets what this field is for to what was typed. `None` if that is not allowed.
    fn set_typed(&mut self, field: Field, text: &str) -> Option<()> {
        match field {
            Field::Number(number) => {
                let value = parse_number(text)?;
                self.set_number(number, false, |editing| {
                    let shown = editing.shown();
                    number.set(&mut editing.state, editing.selected, shown, value)
                })
            }
            Field::Ratio => self.set_ratio(text),
        }
    }

    /// The control was let go. If that changed anything, it can be undone and is to be saved.
    pub fn finish(&mut self) {
        self.is_moving = false;
        self.hold = None;
        self.frame = None;
        self.straightening.let_go();
        if self.state != self.finished {
            let from = self.finished.clone();
            self.history.add(from, self.selected, self.selected);
            self.finished_changed();
        }
    }

    /// The state is now what is to be kept and saved. What the pointer held may have another place, so it lets go.
    fn finished_changed(&mut self) {
        self.finished = self.state.clone();
        self.is_unsaved = true;
        self.is_due = true;
        self.drag = None;
        self.hold = None;
        self.frame = None;
        self.straightening.let_go();
    }

    /// Changes the chain as one step that can be undone. `before` is the step to select once it is undone. `change`
    /// gives the one to select now.
    fn change_chain(&mut self, before: Step, change: impl FnOnce(&mut EditChain) -> Step) {
        self.change(before, |state| change(&mut state.chain));
    }

    /// The same for anything in the state.
    fn change(&mut self, before: Step, change: impl FnOnce(&mut State) -> Step) {
        self.settle();
        let after = change(&mut self.state);
        self.go_to(after);
        if self.state != self.finished {
            let from = self.finished.clone();
            self.history.add(from, before, after);
            self.finished_changed();
        }
    }

    /// Whether the chain has room for another edit.
    pub fn has_room(&self) -> bool {
        self.state.chain.edits.len() < EditChain::MAX_EDITS
    }

    /// Adds this edit at the end of the chain, if there is room, and selects it. A compose edit gets the guide that the next one is to have.
    pub fn add_edit(&mut self, mut edit: Edit) {
        if self.has_room() {
            if let EditKind::Compose(compose) = &mut edit.kind {
                *compose = compose.with_guide(self.state.next_guide());
            }
            self.change_chain(self.selected, |chain| {
                chain.edits.push(edit);
                Step::Edit(chain.edits.len() - 1)
            });
        }
    }

    /// Removes the selected edit, and selects the one that takes its place, or else the last step. The sensor stage
    /// stays. If the user never chose a guide on this photo, that of a compose edit is kept as the one last used.
    pub fn remove_edit(&mut self) {
        if let (Step::Edit(at), Some(_)) = (self.selected, self.selected_edit()) {
            self.settle();
            // The next edit can be of the same kind, and has the same place then.
            self.point = None;
            self.straightening = Straightening::default();
            self.change(self.selected, |state| {
                let removed = state.chain.edits.remove(at);
                state.last_guide = state.last_guide.or(removed.kind.guide());
                let last = state.chain.edits.len().checked_sub(1);
                last.map_or(Step::SensorStage, |last| Step::Edit(at.min(last)))
            });
        }
    }

    /// Applies the selected edit, or skips it.
    pub fn enable_edit(&mut self, enabled: bool) {
        if let (Step::Edit(at), Some(_)) = (self.selected, self.selected_edit()) {
            self.change_chain(self.selected, |chain| {
                chain.edits[at].enabled = enabled;
                Step::Edit(at)
            });
        }
    }

    /// Fixes hot pixels, or leaves them.
    pub fn fix_hot_pixels(&mut self, enabled: bool) {
        let version = self.state.sensor_stage.hot_pixel_fix.version();
        if let Ok(fix) = HotPixelFix::new(version, enabled) {
            self.change(self.selected, |state| {
                state.sensor_stage.hot_pixel_fix = fix;
                Step::SensorStage
            });
        }
    }

    /// Whether the white balance is the one that the camera recorded.
    pub fn is_as_shot(&self) -> bool {
        self.state.sensor_stage.white_balance == WhiteBalanceSetting::AsShot
    }

    /// Goes back to the white balance that the camera recorded.
    pub fn use_as_shot(&mut self) {
        self.set_white_balance(WhiteBalanceSetting::AsShot);
    }

    fn set_white_balance(&mut self, white_balance: WhiteBalanceSetting) {
        self.change(self.selected, |state| {
            state.sensor_stage.white_balance = white_balance;
            Step::SensorStage
        });
    }

    /// The white balance picker, while it is in use. Selecting another step puts it away.
    pub fn picker(&self) -> Option<Picker> {
        self.picker
    }

    /// Takes up the white balance picker, or puts it away.
    pub fn toggle_picker(&mut self) {
        self.settle();
        let is_new = self.picker.is_none() && self.selected == Step::SensorStage;
        self.picker = is_new.then(Picker::default);
    }

    /// Puts the picker away. Gives whether it was in use.
    pub fn cancel_picker(&mut self) -> bool {
        self.picker.take().is_some()
    }

    /// The user clicked a place with the picker, which gives this light. Without one, the picker stays in use, so that
    /// the user can try another place.
    pub fn pick(&mut self, light: Result<ChosenLight, PickError>) {
        if self.picker.is_none() {
            return;
        }
        match light {
            Ok(light) => {
                self.picker = None;
                self.set_white_balance(WhiteBalanceSetting::Light(light));
            }
            Err(problem) => {
                self.picker = Some(Picker {
                    problem: Some(problem),
                });
            }
        }
    }

    /// The pointer takes hold of this edit in the strip, at this place.
    pub fn hold_edit(&mut self, edit: usize, at: f32) {
        self.drag = Some(Drag::new(edit, at));
    }

    /// The edit that the pointer holds, if any.
    pub fn drag(&self) -> Option<&Drag> {
        self.drag.as_ref()
    }

    /// The pointer moved to this place in the strip.
    pub fn drag_edit(&mut self, at: f32) {
        if let Some(drag) = &mut self.drag {
            drag.hold(at);
        }
    }

    /// The pointer lets go of the edit, which stays where it lands.
    pub fn drop_edit(&mut self) {
        let drag = self.drag.take();
        let target = drag.and_then(|drag| drag.target(self.state.chain.edits.len()));
        if let Some((from, to)) = target {
            self.change_chain(Step::Edit(from), |chain| {
                let edit = chain.edits.remove(from);
                chain.edits.insert(to, edit);
                Step::Edit(to)
            });
        }
    }

    /// The edit that the pointer holds stays where it was. Gives whether there was one.
    pub fn cancel_drag(&mut self) -> bool {
        self.drag.take().is_some()
    }

    /// Whether there is anything to undo.
    pub fn can_undo(&self) -> bool {
        self.typed.is_some() || self.state != self.finished || self.history.can_undo()
    }

    /// Whether there is anything to redo.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Takes back what was typed and not entered, or else the last change. A control that still moves counts as
    /// finished first, so that redoing brings its movement back.
    pub fn undo(&mut self) {
        let typed = self.typed.as_ref();
        let is_new = typed.is_some_and(|(field, text)| *text != self.untyped_text(*field));
        if self.clear_typed() && is_new {
            return;
        }
        self.finish();
        self.step_through(History::undo);
    }

    /// Makes the change again that was undone last, if nothing was changed since.
    pub fn redo(&mut self) {
        self.clear_typed();
        self.finish();
        self.step_through(History::redo);
    }

    /// Goes back or forth in the history.
    fn step_through(&mut self, go: impl FnOnce(&mut History, &mut State) -> Option<Step>) {
        let count = self.curve().map(|curve| curve.points().len());
        let edits = self.state.chain.edits.len();
        if let Some(step) = go(&mut self.history, &mut self.state) {
            self.go_to(step);
            if self.state.chain.edits.len() != edits || self.placing().is_none() {
                // Another edit can have the same place now.
                self.straightening = Straightening::default();
            }
            self.keep_point_if(count);
            self.finished_changed();
        }
    }

    /// Gives the photo this state, which a preset was made into. All of it is one step that can be undone, but for the export settings.
    pub fn apply_preset(&mut self, preset: &State) {
        self.set_export(preset.export);
        self.change(self.selected, |state| {
            *state = preset.clone();
            Step::first(state)
        });
        // They were about another curve and another white balance, even if the same step is selected.
        self.point = None;
        self.picker = None;
        self.straightening = Straightening::default();
    }

    /// Gives the photo this state, which a snapshot kept. All of it is one step that can be undone, but for the export settings.
    pub fn restore(&mut self, kept: &State) {
        self.settle();
        self.set_export(kept.export);
        let before = self.selected;
        self.state = kept.clone();
        self.go_to(Step::first(kept));
        // Comparing them first would take a zero for the same as a negative zero.
        let from = self.finished.clone();
        self.history.add(from, before, self.selected);
        self.finished_changed();
        // They were about what is gone now, as after a preset.
        self.point = None;
        self.picker = None;
        self.straightening = Straightening::default();
    }

    /// The project's snapshots.
    pub fn snapshots(&self) -> &Snapshots {
        &self.snapshots
    }

    /// Keeps the finished state in a snapshot with this name and time, unless there is no room for another.
    pub fn take_snapshot(&mut self, name: &str, time: LocalTime) {
        self.snapshots.add(name, time, self.finished.clone());
        self.snapshots_changed();
    }

    /// Keeps the state that the project's file has in a snapshot with this name and time, word for word, as the state shown is
    /// another. There must be room for it. Both are to be saved at once.
    pub fn keep_loaded(&mut self, name: &str, time: LocalTime, text: &Arc<str>) {
        let kept = Kept::Loaded(Arc::clone(text));
        self.snapshots.add_kept(name, time, kept);
        self.snapshots_changed();
    }

    /// Gives the snapshot with this number another name.
    pub fn rename_snapshot(&mut self, number: u16, name: &str) {
        if self.snapshots.rename(number, name) {
            self.snapshots_changed();
        }
    }

    /// Deletes the snapshot with this number.
    pub fn delete_snapshot(&mut self, number: u16) {
        if self.snapshots.delete(number) {
            self.snapshots_changed();
        }
    }

    /// They are to be saved like an adjustment.
    fn snapshots_changed(&mut self) {
        self.is_unsaved = true;
        self.is_due = true;
    }

    /// Exports the photo with these settings from now on. They are saved like an adjustment, but are no step to undo.
    pub fn set_export(&mut self, settings: ExportSettings) {
        if self.finished.export != settings {
            self.state.export = settings;
            self.finished.export = settings;
            self.is_unsaved = true;
            self.is_due = true;
        }
    }

    /// Saves as soon as possible, if there is anything to save.
    pub fn save_now(&mut self) {
        self.is_due |= self.is_unsaved;
    }

    /// The save to start now, if one is due and none is running.
    pub fn next_save(&mut self) -> Option<Save> {
        if !self.is_due || self.is_saving {
            return None;
        }
        self.is_due = false;
        self.is_saving = true;
        let was_unsaved = std::mem::replace(&mut self.is_unsaved, false);
        let place = self.place.as_ref().filter(|_| self.problem.is_none());
        self.copying = place.map(|place| Copying {
            place: place.path.clone(),
            was_unsaved,
        });
        Some(Save {
            project: Arc::clone(&self.project),
            state: self.finished.clone(),
            snapshots: self.snapshots.clone(),
            may_replace: std::mem::take(&mut self.may_replace),
            place: self.place.take(),
        })
    }

    /// The save that [`next_save`](Self::next_save) gave has ended. If it went to another file, `result` holds the
    /// project there, which takes the place of this one. If it only failed to make a copy, the user goes on in this one, and
    /// nothing is wrong with it. Then this gives the place of the copy, and why there is none.
    pub fn saved(
        &mut self,
        result: Result<Option<Arc<dyn Project>>, SaveError>,
    ) -> Option<(PathBuf, String)> {
        self.is_saving = false;
        let result = match (result, self.copying.take()) {
            (Err(SaveError::Failed(problem)), Some(copying)) => {
                self.is_unsaved |= copying.was_unsaved;
                self.is_due |= copying.was_unsaved;
                return Some((copying.place, problem));
            }
            (result, _) => result,
        };
        let result = result.map(|project| {
            if let Some(project) = project {
                self.project = project;
            }
        });
        // Somebody else's work is not replaced without asking, each time.
        self.is_asking = matches!(result, Err(SaveError::Changed | SaveError::Gone));
        self.is_unsaved |= result.is_err();
        self.problem = result.err();
        None
    }

    /// Whether a save is running or about to start.
    pub fn is_busy(&self) -> bool {
        self.is_saving || self.is_due
    }

    /// Whether there is anything that closing the project now would lose.
    pub fn is_unsaved(&self) -> bool {
        self.is_unsaved
    }

    /// Why the project is not saved, until it is.
    pub fn problem(&self) -> Option<&SaveError> {
        self.problem.as_ref()
    }

    /// Lets the user say what to do about it.
    pub fn ask(&mut self) {
        self.is_asking = true;
    }

    /// Asks no more, and leaves the project unsaved for now.
    pub fn stop_asking(&mut self) {
        self.is_asking = false;
    }

    /// Whether the user is to say now what to do about it.
    pub fn is_asking(&self) -> bool {
        self.is_asking && self.problem.is_some() && !self.is_busy()
    }

    /// Saves as soon as possible, whatever somebody else did to the file.
    pub fn save_anyway(&mut self) {
        self.may_replace = true;
        self.is_due = true;
    }

    /// Saves in this other file as soon as possible, and goes on in it.
    pub fn save_at(&mut self, place: ChosenPlace) {
        self.place = Some(place);
        self.is_due = true;
    }
}

/// The number that the user typed, with a decimal point or comma, and either kind of minus sign.
pub fn parse_number(text: &str) -> Option<f32> {
    let text = text.trim().replace(',', ".").replace('\u{2212}', "-");
    text.parse().ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::error::Error;
    use std::path::Path;

    use editor_core::compose::Compose;
    use editor_core::export::ExportFormat;
    use editor_core::exposure::Exposure;
    use editor_core::sensor::AspectRatio;
    use editor_core::setting::NumberSetting;
    use editor_core::sharpening::Sharpening;
    use editor_core::tone_curve::ToneCurve;

    use super::*;
    use crate::curve_pointer::place;
    use crate::files::{
        Export, NewPreset, OpenPhoto, PresetSaveError, ReadSnapshot, WantedSnapshot,
    };

    /// A project that is never really saved.
    #[derive(Debug)]
    pub(crate) struct NoProject(pub &'static str);

    impl OpenPhoto for NoProject {
        fn export(&self, _export: &Export) -> Result<(), String> {
            Err("not here".to_owned())
        }
    }

    impl Project for NoProject {
        fn path(&self) -> PathBuf {
            self.0.into()
        }

        fn save(
            &self,
            _state: &State,
            _snapshots: &Snapshots,
            _may_replace: bool,
        ) -> Result<(), SaveError> {
            Ok(())
        }

        fn save_elsewhere(
            &self,
            _place: &ChosenPlace,
            _state: &State,
            _snapshots: &Snapshots,
        ) -> Result<Option<Arc<dyn Project>>, SaveError> {
            Err(SaveError::Failed("not here".to_owned()))
        }

        fn read_snapshot(&self, _wanted: &WantedSnapshot) -> Result<ReadSnapshot, String> {
            Err("not here".to_owned())
        }

        fn save_preset(&self, _preset: &NewPreset) -> Result<(), PresetSaveError> {
            Err(PresetSaveError::Failed("not here".to_owned()))
        }
    }

    /// That of a photo of 600 x 400 pixels.
    pub(crate) fn framing() -> Framing {
        let ratio = AspectRatio {
            width: 3,
            height: 2,
        };
        Framing::new((600, 400), ratio)
    }

    /// The first tone curve of this state.
    pub(crate) fn curve_of(state: &State) -> Option<ToneCurve> {
        state.chain.edits.iter().find_map(|edit| match &edit.kind {
            EditKind::ToneCurve(curve) => Some(curve.clone()),
            _ => None,
        })
    }

    fn editing() -> Editing {
        Editing::new(
            Arc::new(NoProject("a.cahun")),
            State::starting(0.72),
            None,
            framing(),
            Step::Edit(0),
        )
    }

    /// The exposure that this save would keep.
    fn exposure_of(save: Option<Save>) -> Option<f32> {
        Editing::new(
            Arc::new(NoProject("")),
            save?.state,
            None,
            framing(),
            Step::Edit(0),
        )
        .value(Number::Exposure)
    }

    #[test]
    fn test_finish_makes_one_adjustment_of_a_whole_movement() {
        let mut editing = editing();
        for steps in [1.0, 2.0, 4.0] {
            editing.move_number(Number::Exposure, steps);
            assert!(editing.next_save().is_none());
        }
        assert!(editing.is_moving() && !editing.is_unsaved());
        editing.finish();
        assert!(!editing.is_moving() && editing.is_unsaved());
        assert_eq!(exposure_of(editing.next_save()), Some(4.0 / 3.0));
        editing.saved(Ok(None));
        // Back where it was before it was let go, or let go twice.
        editing.move_number(Number::Exposure, 5.0);
        editing.move_number(Number::Exposure, 4.0);
        editing.finish();
        editing.finish();
        assert!(editing.next_save().is_none() && !editing.is_unsaved());
    }

    #[test]
    fn test_set_export_is_saved_and_is_no_step_to_undo() {
        let mut editing = editing();
        let settings = ExportSettings {
            format: ExportFormat::Tiff,
            ..ExportSettings::default()
        };
        editing.set_export(ExportSettings::default());
        assert!(!editing.is_busy());
        editing.move_number(Number::Exposure, 3.0);
        editing.finish();
        assert!(editing.next_save().is_some());
        editing.saved(Ok(None));
        editing.set_export(settings);
        let saved = editing.next_save().map(|save| save.state.export);
        assert_eq!(saved, Some(settings));
        // Undoing takes back the exposure, and redoing brings only that back.
        for go in [Editing::undo, Editing::redo] {
            go(&mut editing);
            assert_eq!(editing.state().export, settings);
        }
        assert_eq!(editing.value(Number::Exposure), Some(1.0));
        editing.undo();
        assert!(!editing.can_undo());
    }

    #[test]
    fn test_enter_typed_accepts_exact_values() {
        for (text, stops) in [
            ("0.125", 0.125),
            (" -1,5 ", -1.5),
            ("\u{2212}2", -2.0),
            ("+5", 5.0),
        ] {
            let mut editing = editing();
            editing.type_number(Number::Exposure, text.to_owned());
            assert_eq!(editing.text(Number::Exposure), text);
            assert!(!editing.is_busy());
            editing.enter_typed();
            assert_eq!(exposure_of(editing.next_save()), Some(stops), "{text}");
            assert!(editing.problem_with(Number::Exposure).is_none());
        }
    }

    #[test]
    fn test_enter_typed_refuses_what_is_not_allowed() {
        for text in ["", "x", "5.01", "NaN", "inf", "1.2.3"] {
            let mut editing = editing();
            editing.type_number(Number::Exposure, text.to_owned());
            editing.enter_typed();
            assert_eq!(editing.value(Number::Exposure), Some(0.0), "{text}");
            assert!(!editing.is_busy());
            let problem = editing.problem_with(Number::Exposure);
            assert_eq!(problem.as_deref(), Some("Enter a number from -5 to 5."));
            assert_eq!(editing.text(Number::Exposure), text);
            // Typing on, or giving up, takes the complaint away.
            editing.type_number(Number::Exposure, "1".to_owned());
            assert!(editing.problem_with(Number::Exposure).is_none());
            assert!(editing.clear_typed());
            assert_eq!(editing.text(Number::Exposure), "0");
        }
    }

    #[test]
    fn test_enter_typed_keeps_the_exact_value_behind_a_rounded_one() {
        let mut editing = editing();
        editing.move_number(Number::Exposure, 1.0);
        editing.finish();
        assert!(editing.next_save().is_some());
        editing.saved(Ok(None));
        assert_eq!(editing.text(Number::Exposure), "0.33");
        editing.type_number(Number::Exposure, "0.33".to_owned());
        editing.enter_typed();
        assert_eq!(editing.value(Number::Exposure), Some(1.0 / 3.0));
        assert!(editing.next_save().is_none());
    }

    #[test]
    fn test_exposure_is_that_of_the_selected_edit() -> Result<(), Box<dyn Error>> {
        let edit = |stops, enabled| -> Result<Edit, Box<dyn Error>> {
            let kind = EditKind::Exposure(Exposure::new(1, stops)?);
            Ok(Edit { kind, enabled })
        };
        let edits = vec![edit(1.0, false)?, edit(2.0, true)?, edit(3.0, true)?];
        let state = State {
            chain: EditChain { edits },
            ..State::default()
        };
        let mut editing = Editing::new(
            Arc::new(NoProject("")),
            state,
            None,
            framing(),
            Step::Edit(0),
        );
        assert_eq!(editing.value(Number::Exposure), Some(1.0));
        editing.select(Step::Edit(1));
        assert_eq!(editing.value(Number::Exposure), Some(2.0));
        assert_eq!(editing.selected(), Step::Edit(1));
        editing.move_number(Number::Exposure, 0.0);
        editing.finish();
        let edits = vec![edit(1.0, false)?, edit(0.0, true)?, edit(3.0, true)?];
        assert_eq!(editing.state().chain.edits, edits);
        Ok(())
    }

    #[test]
    fn test_exposure_missing_from_the_chain_has_no_control_and_no_effect() {
        let mut editing = Editing::new(
            Arc::new(NoProject("")),
            State::default(),
            None,
            framing(),
            Step::SensorStage,
        );
        assert_eq!(editing.value(Number::Exposure), None);
        editing.move_number(Number::Exposure, 3.0);
        editing.finish();
        editing.type_number(Number::Exposure, "1".to_owned());
        editing.enter_typed();
        assert_eq!(*editing.state(), State::default());
        assert!(editing.next_save().is_none() && !editing.is_unsaved());
    }

    /// A project with the starting chain, sharpening and a compose edit, and a light that the camera found. With it come the steps
    /// that have each of the numbers.
    fn with_every_number() -> (Editing, [(Step, &'static [Number]); 5]) {
        let mut state = State::starting(0.72);
        let sharpening = EditKind::Sharpening(Sharpening::default());
        state.chain.edits.push(Edit::new(sharpening));
        let compose = EditKind::Compose(Compose::default());
        state.chain.edits.push(Edit::new(compose));
        let steps = [
            Step::SensorStage,
            Step::Edit(0),
            Step::Edit(1),
            Step::Edit(2),
            Step::Edit(3),
        ];
        let numbers = steps.map(|step| (step, Number::of_step(&state, step, Some(1))));
        let as_shot = Light {
            temperature: 2843.2,
            tint: -3.46,
        };
        let project = Arc::new(NoProject("a.cahun"));
        let editing = Editing::new(project, state, Some(as_shot), framing(), Step::SensorStage);
        (editing, numbers)
    }

    /// Selects this step, and the second point if it is a tone curve.
    fn select(editing: &mut Editing, step: Step) {
        editing.select(step);
        let point = editing.curve().map(|curve| place(curve.points()[1].at));
        if let Some(point) = point {
            editing.press_curve(point);
            editing.drop_curve();
        }
    }

    /// Checks that there is one change to save, and that undoing it gives this state again, which is saved as well.
    fn check_saved_and_undo(editing: &mut Editing, before: &State) {
        assert!(editing.next_save().is_some());
        editing.saved(Ok(None));
        assert!(editing.next_save().is_none());
        editing.undo();
        assert_eq!(editing.state(), before);
        assert!(editing.next_save().is_some());
        editing.saved(Ok(None));
        assert!(!editing.can_undo());
    }

    #[test]
    fn test_every_number_makes_one_change_when_moved_or_typed() {
        let (mut editing, steps) = with_every_number();
        let count: usize = steps.iter().map(|(_, numbers)| numbers.len()).sum();
        assert_eq!(count, Number::ALL.len());
        for (step, numbers) in steps {
            select(&mut editing, step);
            assert_eq!(editing.numbers(), numbers);
            for number in numbers {
                let before = editing.state().clone();
                let NumberSetting { min, max, .. } = number.allowed(&before, step, editing.shown());
                if number.has_slider() {
                    let (mut start, mut end) = number.places().into_inner();
                    let mut expected = max;
                    if editing.value(*number) == Some(max) {
                        // So that the whole movement changes something.
                        (start, end, expected) = (end, start, min);
                    }
                    editing.move_number(*number, start);
                    editing.move_number(*number, end);
                    assert!(editing.is_moving() && editing.next_save().is_none());
                    editing.finish();
                    assert_eq!(editing.value(*number), Some(expected));
                    check_saved_and_undo(&mut editing, &before);
                }
                let typed = min + 0.375 * (max - min);
                editing.type_number(*number, typed.to_string());
                assert!(editing.next_save().is_none());
                editing.enter_typed();
                assert_eq!(editing.value(*number), Some(typed));
                check_saved_and_undo(&mut editing, &before);
            }
        }
    }

    #[test]
    fn test_every_number_refuses_what_is_not_allowed() {
        let (mut editing, steps) = with_every_number();
        let before = editing.state().clone();
        for (step, numbers) in steps {
            select(&mut editing, step);
            for number in numbers {
                let setting = number.allowed(&before, step, editing.shown());
                let (low, high) = (setting.min - 0.1, setting.max + 0.1);
                for text in [low.to_string(), high.to_string(), "x".to_owned()] {
                    editing.type_number(*number, text.clone());
                    editing.enter_typed();
                    let problem = editing.problem_with(*number);
                    assert_eq!(problem, Some(format!("Enter {setting}.")));
                    assert_eq!(editing.text(*number), text);
                    for other in numbers.iter().filter(|other| *other != number) {
                        assert!(editing.problem_with(*other).is_none());
                        assert_ne!(editing.text(*other), text);
                    }
                }
                assert!(editing.clear_typed() && editing.next_save().is_none());
                assert_eq!(*editing.state(), before);
            }
        }
    }

    #[test]
    fn test_number_typed_counts_once_another_is_changed() {
        let (mut editing, _) = with_every_number();
        editing.type_number(Number::Tint, "12".to_owned());
        editing.type_number(Number::NoiseReduction, "0.5".to_owned());
        assert_eq!(editing.value(Number::Tint), Some(12.0));
        editing.move_number(Number::Temperature, -200.0);
        assert_eq!(editing.value(Number::NoiseReduction), Some(0.5));
        // One that is not allowed is dropped.
        editing.type_number(Number::Tint, "1000".to_owned());
        editing.fix_hot_pixels(false);
        assert_eq!(editing.text(Number::Tint), "12");
        // Each was a change of its own.
        for (temperature, tint, amount) in [
            (5000.0, 12.0, 0.5),
            (2843.0, 12.0, 0.5),
            (2843.0, 12.0, 0.0),
            (2843.0, -3.5, 0.0),
        ] {
            editing.undo();
            let now = [Number::Temperature, Number::Tint, Number::NoiseReduction];
            let now = now.map(|number| editing.value(number));
            assert_eq!(now, [Some(temperature), Some(tint), Some(amount)]);
        }
        assert!(editing.is_as_shot() && !editing.can_undo());
    }

    #[test]
    fn test_next_save_waits_for_the_one_before() {
        let mut editing = editing();
        editing.move_number(Number::Exposure, 1.0);
        editing.finish();
        assert_eq!(exposure_of(editing.next_save()), Some(1.0 / 3.0));
        for steps in [2.0, 3.0] {
            editing.move_number(Number::Exposure, steps);
            editing.finish();
            assert!(editing.next_save().is_none());
        }
        editing.saved(Ok(None));
        // One save for both changes.
        assert!(editing.is_unsaved() && editing.is_busy());
        assert_eq!(exposure_of(editing.next_save()), Some(1.0));
        editing.saved(Ok(None));
        assert!(!editing.is_unsaved() && !editing.is_busy());
        assert!(editing.next_save().is_none());
    }

    #[test]
    fn test_saved_with_an_error_waits_for_the_next_change() {
        let mut editing = editing();
        editing.move_number(Number::Exposure, 1.0);
        editing.finish();
        assert!(editing.next_save().is_some());
        editing.saved(Err(SaveError::Failed("no room".to_owned())));
        assert!(editing.is_unsaved() && !editing.is_busy() && !editing.is_asking());
        assert!(editing.next_save().is_none());
        // Saving by hand tries again, and so does a change.
        editing.save_now();
        assert!(editing.next_save().is_some());
        assert!(editing.problem().is_some());
        editing.saved(Err(SaveError::Failed("no room".to_owned())));
        editing.move_number(Number::Exposure, 2.0);
        editing.finish();
        assert_eq!(exposure_of(editing.next_save()), Some(2.0 / 3.0));
        editing.saved(Ok(None));
        assert!(editing.problem().is_none() && !editing.is_unsaved());
        editing.save_now();
        assert!(editing.next_save().is_none());
    }

    #[test]
    fn test_save_at_goes_on_in_the_other_file() {
        let mut editing = editing();
        editing.move_number(Number::Exposure, 1.0);
        editing.finish();
        assert!(editing.next_save().is_some_and(|save| save.place.is_none()));
        // Chosen while another save runs, it is not forgotten.
        let other = ChosenPlace {
            path: "b.cahun".into(),
            replaces: None,
        };
        editing.save_at(other.clone());
        assert!(editing.next_save().is_none());
        editing.saved(Err(SaveError::Failed("no room".to_owned())));
        let place = editing.next_save().and_then(|save| save.place);
        assert_eq!(place, Some(other));
        editing.saved(Ok(Some(Arc::new(NoProject("b.cahun")))));
        assert_eq!(editing.project().path(), Path::new("b.cahun"));
        assert!(editing.problem().is_none() && !editing.is_unsaved());
        editing.move_number(Number::Exposure, 2.0);
        editing.finish();
        let save = editing.next_save();
        assert!(save.is_some_and(
            |save| save.place.is_none() && save.project.path() == Path::new("b.cahun")
        ));
    }

    #[test]
    fn test_save_anyway_counts_for_one_save() {
        let mut editing = editing();
        editing.move_number(Number::Exposure, 1.0);
        editing.finish();
        assert!(editing.next_save().is_some_and(|save| !save.may_replace));
        editing.saved(Err(SaveError::Changed));
        assert!(editing.is_asking());
        editing.save_anyway();
        assert!(!editing.is_asking());
        assert!(editing.next_save().is_some_and(|save| save.may_replace));
        editing.saved(Ok(None));
        editing.move_number(Number::Exposure, 2.0);
        editing.finish();
        assert!(editing.next_save().is_some_and(|save| !save.may_replace));
    }
}
