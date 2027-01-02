//! The open project: its edits as they change, and when to save them. Like `state`, it does nothing itself.

use std::path::PathBuf;
use std::sync::Arc;

use editor_core::edit::EditKind;
use editor_core::exposure::Exposure;
use editor_core::state::{State, Step};

use crate::files::{Project, SaveError};

/// How many steps of the exposure slider make up a stop.
pub const STEPS_PER_STOP: f32 = 3.0;

/// The open project, whose edits the user changes.
#[derive(Debug)]
pub struct Editing {
    project: Arc<dyn Project>,
    /// What the controls show, which changes while one moves.
    state: State,
    /// Whether a control has moved and was not let go yet.
    is_moving: bool,
    /// The state after the last adjustment that was finished, which is what is saved.
    finished: State,
    /// What the user has typed for the exposure and not entered yet.
    typed: Option<String>,
    /// Whether that was entered and is not allowed.
    is_typed_wrong: bool,
    /// Whether the finished state is neither in the file nor on its way there.
    is_unsaved: bool,
    /// Whether to start a save as soon as none is running.
    is_due: bool,
    is_saving: bool,
    /// Whether the user agreed that the next save replaces what somebody else did to the file.
    may_replace: bool,
    /// The file that the next save goes to, if the user chose another.
    place: Option<PathBuf>,
    /// Why the last save failed, until one succeeds.
    problem: Option<SaveError>,
    /// Whether the user is to say what to do about that.
    is_asking: bool,
}

/// What a save needs.
#[derive(Debug, Clone)]
pub struct Save {
    /// The project to save.
    pub project: Arc<dyn Project>,
    /// The state to save it with.
    pub state: State,
    /// Whether to go on even if somebody else has changed or removed the file.
    pub may_replace: bool,
    /// Another file to save it in, if the user chose one.
    pub place: Option<PathBuf>,
}

impl Editing {
    /// This project, which was just read or saved with this state.
    pub fn new(project: Arc<dyn Project>, state: State) -> Self {
        Self {
            project,
            finished: state.clone(),
            state,
            is_moving: false,
            typed: None,
            is_typed_wrong: false,
            is_unsaved: false,
            is_due: false,
            is_saving: false,
            may_replace: false,
            place: None,
            problem: None,
            is_asking: false,
        }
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

    /// The step whose controls are shown: so far that of the exposure.
    pub fn selected(&self) -> Step {
        let mut edits = self.state.chain.edits.iter();
        let at = edits.position(|edit| edit.enabled && matches!(edit.kind, EditKind::Exposure(_)));
        at.map_or(Step::SensorStage, Step::Edit)
    }

    /// The exposure that the control is for: that of the first exposure edit that is not skipped. `None` if the
    /// chain has none, and so there is no control.
    pub fn exposure(&self) -> Option<f32> {
        let mut edits = self.state.chain.edits.iter().filter(|edit| edit.enabled);
        edits.find_map(|edit| match &edit.kind {
            EditKind::Exposure(exposure) => Some(exposure.stops()),
            _ => None,
        })
    }

    /// What the field for the exposure shows.
    pub fn exposure_text(&self) -> String {
        let shown = || self.exposure().map(stops_text);
        self.typed.clone().or_else(shown).unwrap_or_default()
    }

    /// What is wrong with what the user entered, if anything.
    pub fn exposure_problem(&self) -> Option<String> {
        let allowed = || format!("Enter {}.", Exposure::STOPS);
        self.is_typed_wrong.then(allowed)
    }

    /// Changes the exposure to this, as far as it is allowed. Gives whether it is.
    fn set_exposure(&mut self, stops: f32) -> bool {
        let edits = self.state.chain.edits.iter_mut();
        for edit in edits.filter(|edit| edit.enabled) {
            if let EditKind::Exposure(exposure) = &mut edit.kind {
                let changed = Exposure::new(exposure.version(), stops);
                return changed.map(|changed| *exposure = changed).is_ok();
            }
        }
        false
    }

    /// The slider moved to this number of steps from 0.
    pub fn move_exposure(&mut self, steps: f32) {
        self.clear_typed();
        self.is_moving |= self.set_exposure(steps / STEPS_PER_STOP);
    }

    /// The field for the exposure now holds this.
    pub fn type_exposure(&mut self, text: String) {
        self.typed = Some(text);
        self.is_typed_wrong = false;
    }

    /// Forgets what was typed and not entered. Gives whether there was anything.
    pub fn clear_typed(&mut self) -> bool {
        self.is_typed_wrong = false;
        self.typed.take().is_some()
    }

    /// Takes what was typed as the exposure, if it is allowed, and finishes the adjustment.
    pub fn enter_typed(&mut self) {
        if let Some(typed) = &self.typed {
            // What the field showed already can be a rounded number, which must not replace the exact one.
            let is_shown = self.exposure().map(stops_text).as_ref() == Some(typed);
            let stops = parse_stops(typed);
            if is_shown || stops.is_some_and(|stops| self.set_exposure(stops)) {
                self.typed = None;
            } else {
                self.is_typed_wrong = true;
            }
        }
        self.finish();
    }

    /// The control was let go. If that changed anything, it is to be saved.
    pub fn finish(&mut self) {
        self.is_moving = false;
        if self.state != self.finished {
            self.finished = self.state.clone();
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
        self.is_unsaved = false;
        Some(Save {
            project: Arc::clone(&self.project),
            state: self.finished.clone(),
            may_replace: std::mem::take(&mut self.may_replace),
            place: self.place.take(),
        })
    }

    /// The save that [`next_save`](Self::next_save) gave has ended. If it went to another file, `result` holds the
    /// project there, which takes the place of this one.
    pub fn saved(&mut self, result: Result<Option<Arc<dyn Project>>, SaveError>) {
        self.is_saving = false;
        let result = result.map(|project| {
            if let Some(project) = project {
                self.project = project;
            }
        });
        // Somebody else's work is not replaced without asking, each time.
        self.is_asking = matches!(result, Err(SaveError::Changed | SaveError::Gone));
        self.is_unsaved |= result.is_err();
        self.problem = result.err();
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
    pub fn save_at(&mut self, place: PathBuf) {
        self.place = Some(place);
        self.is_due = true;
    }
}

/// An exposure as the field shows it: a third of a stop with two decimals, and anything else exactly.
fn stops_text(stops: f32) -> String {
    let steps = stops * STEPS_PER_STOP;
    let is_step = steps.round() / STEPS_PER_STOP == stops;
    if is_step && steps.round() % STEPS_PER_STOP != 0.0 {
        format!("{stops:.2}")
    } else {
        // Without the sign of a negative zero.
        format!("{}", stops + 0.0)
    }
}

/// The number that the user typed, with a decimal point or comma, and either kind of minus sign.
fn parse_stops(text: &str) -> Option<f32> {
    let text = text.trim().replace(',', ".").replace('\u{2212}', "-");
    text.parse().ok()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::error::Error;
    use std::path::Path;

    use editor_core::edit::{Edit, EditChain};

    use super::*;

    /// A project that is never really saved.
    #[derive(Debug)]
    pub(crate) struct NoProject(pub &'static str);

    impl Project for NoProject {
        fn path(&self) -> PathBuf {
            self.0.into()
        }

        fn save(&self, _state: &State, _may_replace: bool) -> Result<(), SaveError> {
            Ok(())
        }

        fn save_elsewhere(
            &self,
            _place: &Path,
            _state: &State,
        ) -> Result<Arc<dyn Project>, String> {
            Err("not here".to_owned())
        }
    }

    fn editing() -> Editing {
        Editing::new(Arc::new(NoProject("a.cahun")), State::starting(0.72))
    }

    /// The exposure that this save would keep.
    fn exposure_of(save: Option<Save>) -> Option<f32> {
        Editing::new(Arc::new(NoProject("")), save?.state).exposure()
    }

    #[test]
    fn test_finish_makes_one_adjustment_of_a_whole_movement() {
        let mut editing = editing();
        for steps in [1.0, 2.0, 4.0] {
            editing.move_exposure(steps);
            assert!(editing.next_save().is_none());
        }
        assert!(editing.is_moving() && !editing.is_unsaved());
        editing.finish();
        assert!(!editing.is_moving() && editing.is_unsaved());
        assert_eq!(exposure_of(editing.next_save()), Some(4.0 / 3.0));
        editing.saved(Ok(None));
        // Back where it was before it was let go, or let go twice.
        editing.move_exposure(5.0);
        editing.move_exposure(4.0);
        editing.finish();
        editing.finish();
        assert!(editing.next_save().is_none() && !editing.is_unsaved());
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
            editing.type_exposure(text.to_owned());
            assert_eq!(editing.exposure_text(), text);
            assert!(!editing.is_busy());
            editing.enter_typed();
            assert_eq!(exposure_of(editing.next_save()), Some(stops), "{text}");
            assert!(editing.exposure_problem().is_none());
        }
    }

    #[test]
    fn test_enter_typed_refuses_what_is_not_allowed() {
        for text in ["", "x", "5.01", "NaN", "inf", "1.2.3"] {
            let mut editing = editing();
            editing.type_exposure(text.to_owned());
            editing.enter_typed();
            assert_eq!(editing.exposure(), Some(0.0), "{text}");
            assert!(!editing.is_busy());
            let problem = editing.exposure_problem();
            assert_eq!(problem.as_deref(), Some("Enter a number from -5 to 5."));
            assert_eq!(editing.exposure_text(), text);
            // Typing on, or giving up, takes the complaint away.
            editing.type_exposure("1".to_owned());
            assert!(editing.exposure_problem().is_none());
            assert!(editing.clear_typed());
            assert_eq!(editing.exposure_text(), "0");
        }
    }

    #[test]
    fn test_enter_typed_keeps_the_exact_value_behind_a_rounded_one() {
        let mut editing = editing();
        editing.move_exposure(1.0);
        editing.finish();
        assert!(editing.next_save().is_some());
        editing.saved(Ok(None));
        assert_eq!(editing.exposure_text(), "0.33");
        editing.type_exposure("0.33".to_owned());
        editing.enter_typed();
        assert_eq!(editing.exposure(), Some(1.0 / 3.0));
        assert!(editing.next_save().is_none());
    }

    #[test]
    fn test_stops_text_rounds_only_steps() {
        for (stops, text) in [
            (0.0, "0"),
            (-0.0, "0"),
            (1.0, "1"),
            (-2.0 / 3.0, "-0.67"),
            (4.0 / 3.0, "1.33"),
            (0.125, "0.125"),
            (-0.37, "-0.37"),
            (5.0, "5"),
        ] {
            assert_eq!(stops_text(stops), text);
        }
    }

    #[test]
    fn test_exposure_is_that_of_the_first_edit_in_use() -> Result<(), Box<dyn Error>> {
        let edit = |stops, enabled| -> Result<Edit, Box<dyn Error>> {
            let kind = EditKind::Exposure(Exposure::new(1, stops)?);
            Ok(Edit { kind, enabled })
        };
        let edits = vec![edit(1.0, false)?, edit(2.0, true)?, edit(3.0, true)?];
        let state = State {
            chain: EditChain { edits },
            ..State::default()
        };
        let mut editing = Editing::new(Arc::new(NoProject("")), state);
        assert_eq!(editing.exposure(), Some(2.0));
        assert_eq!(editing.selected(), Step::Edit(1));
        editing.move_exposure(0.0);
        editing.finish();
        let edits = vec![edit(1.0, false)?, edit(0.0, true)?, edit(3.0, true)?];
        assert_eq!(editing.state().chain.edits, edits);
        Ok(())
    }

    #[test]
    fn test_exposure_missing_from_the_chain_has_no_control_and_no_effect() {
        let mut editing = Editing::new(Arc::new(NoProject("")), State::default());
        assert_eq!(editing.exposure(), None);
        editing.move_exposure(3.0);
        editing.finish();
        editing.type_exposure("1".to_owned());
        editing.enter_typed();
        assert_eq!(*editing.state(), State::default());
        assert!(editing.next_save().is_none() && !editing.is_unsaved());
    }

    #[test]
    fn test_next_save_waits_for_the_one_before() {
        let mut editing = editing();
        editing.move_exposure(1.0);
        editing.finish();
        assert_eq!(exposure_of(editing.next_save()), Some(1.0 / 3.0));
        for steps in [2.0, 3.0] {
            editing.move_exposure(steps);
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
        editing.move_exposure(1.0);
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
        editing.move_exposure(2.0);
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
        editing.move_exposure(1.0);
        editing.finish();
        assert!(editing.next_save().is_some_and(|save| save.place.is_none()));
        // Chosen while another save runs, it is not forgotten.
        editing.save_at("b.cahun".into());
        assert!(editing.next_save().is_none());
        editing.saved(Err(SaveError::Failed("no room".to_owned())));
        let place = editing.next_save().and_then(|save| save.place);
        assert_eq!(place, Some("b.cahun".into()));
        editing.saved(Ok(Some(Arc::new(NoProject("b.cahun")))));
        assert_eq!(editing.project().path(), Path::new("b.cahun"));
        assert!(editing.problem().is_none() && !editing.is_unsaved());
        editing.move_exposure(2.0);
        editing.finish();
        let save = editing.next_save();
        assert!(save.is_some_and(
            |save| save.place.is_none() && save.project.path() == Path::new("b.cahun")
        ));
    }

    #[test]
    fn test_save_anyway_counts_for_one_save() {
        let mut editing = editing();
        editing.move_exposure(1.0);
        editing.finish();
        assert!(editing.next_save().is_some_and(|save| !save.may_replace));
        editing.saved(Err(SaveError::Changed));
        assert!(editing.is_asking());
        editing.save_anyway();
        assert!(!editing.is_asking());
        assert!(editing.next_save().is_some_and(|save| save.may_replace));
        editing.saved(Ok(None));
        editing.move_exposure(2.0);
        editing.finish();
        assert!(editing.next_save().is_some_and(|save| !save.may_replace));
    }
}
