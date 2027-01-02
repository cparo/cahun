//! Which preview to calculate next, and which to show. Nothing here calculates, waits or reads a clock, so all of it
//! can be tested with made-up work and times.
//!
//! [`Previews`] is told what the user wants after everything that happens, and gives the jobs to start. Each job has
//! a [`Ticket`], with which its result comes back.

use std::time::{Duration, Instant};

use editor_core::workers::AbandonSwitch;

/// If a quick preview takes longer than this, the next ones have half the width and height.
const SLOW: Duration = Duration::from_millis(100);

/// A width and height in pixels.
pub type Size = (u32, u32);

/// Tells one job from the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ticket(u64);

/// What the user wants to see now.
#[derive(Debug, Clone)]
pub struct Wanted<E> {
    /// Everything that changes how the photo looks.
    pub edits: E,
    /// Whether a control is moving, and was not let go yet.
    pub is_moving: bool,
    /// Whether there is no shortcut for a quick preview of these edits, so that it takes long at any size.
    pub is_costly: bool,
    /// How large the photo is shown. `None` while there is no room for it.
    pub size: Option<Size>,
}

/// Something to calculate.
#[derive(Debug, Clone)]
pub enum Job {
    /// A quick preview of the edits wanted now for this size, or with half its width and height:
    /// [`Previews::quick_ended`].
    Quick(Ticket, Size, bool),
    /// The finished image with the edits wanted now, and the exact preview of this size, if there is any room for
    /// one: [`Previews::exact_ended`]. The switch abandons it.
    Exact(Ticket, Option<Size>, AbandonSwitch),
    /// An exact preview of this size from the finished image that there is already: [`Previews::exact_ended`]. The
    /// switch abandons it.
    Reduce(Ticket, Size, AbandonSwitch),
}

/// The previews of one photo. `E` is everything that changes how it looks, and `P` a picture to show.
///
/// Edits are numbered by versions, which go up with every change, so that an older picture never takes the place of
/// a newer one.
#[derive(Debug)]
pub struct Previews<E, P> {
    /// The edits wanted last.
    edits: E,
    version: u64,
    /// Whether a moving control gave this version.
    is_from_movement: bool,
    is_costly: bool,
    /// The edits that the finished image was made with, and the last version in which they were wanted.
    finished: (E, u64),
    /// The adjustment under way, or else the last. They are counted.
    adjustment: u64,
    is_moving: bool,
    /// The adjustment in which a quick preview was slow.
    slow: Option<u64>,
    last_ticket: Ticket,
    quick_job: Option<QuickJob>,
    exact_job: Option<ExactJob>,
    /// What the last quick preview, finished image and exact preview were started for. None is tried twice.
    tried_quick: Option<(u64, Size)>,
    tried_finished: Option<u64>,
    tried_exact: Option<(u64, Size)>,
    /// The last pictures, each with its version. The quick one is there only while it is the newer.
    quick: Option<(u64, P)>,
    exact: Option<(u64, Size, P)>,
}

/// A quick preview being calculated.
#[derive(Debug)]
struct QuickJob {
    ticket: Ticket,
    version: u64,
    adjustment: u64,
    is_costly: bool,
    started: Instant,
}

/// An exact preview being calculated.
#[derive(Debug)]
struct ExactJob {
    ticket: Ticket,
    version: u64,
    size: Option<Size>,
    switch: AbandonSwitch,
}

impl<E: Clone + PartialEq, P> Previews<E, P> {
    /// The previews of a photo whose finished image was made with these edits.
    pub fn new(edits: E) -> Self {
        Self {
            finished: (edits.clone(), 0),
            edits,
            version: 0,
            is_from_movement: false,
            is_costly: false,
            adjustment: 0,
            is_moving: false,
            slow: None,
            last_ticket: Ticket::default(),
            quick_job: None,
            exact_job: None,
            tried_quick: None,
            tried_finished: None,
            tried_exact: None,
            quick: None,
            exact: None,
        }
    }

    /// The jobs to start now. To be called after everything that happens, a job that ended included.
    pub fn next(&mut self, wanted: Wanted<E>, now: Instant) -> Vec<Job> {
        if wanted.is_moving && !self.is_moving {
            self.adjustment += 1;
        }
        self.is_moving = wanted.is_moving;
        self.is_costly = wanted.is_costly;
        if wanted.edits != self.edits {
            self.change(wanted.edits);
        }
        let quick = wanted.size.and_then(|size| self.next_quick(size, now));
        let exact = self.next_exact(wanted.size);
        quick.into_iter().chain(exact).collect()
    }

    /// Makes these the edits that are wanted.
    fn change(&mut self, edits: E) {
        self.version += 1;
        self.is_from_movement = self.is_moving;
        if let Some(job) = self.exact_job.take() {
            job.switch.abandon();
        }
        self.tried_exact = None;
        if edits == self.finished.0 {
            // Back to what there is already.
            if let Some((version, ..)) = &mut self.exact
                && *version == self.finished.1
            {
                *version = self.version;
                self.quick = None;
            }
            self.finished.1 = self.version;
        }
        self.edits = edits;
    }

    /// The quick preview to start now, if one is due and none is running.
    fn next_quick(&mut self, size: Size, now: Instant) -> Option<Job> {
        let tried = self.tried_quick;
        let is_new = tried.is_none_or(|(version, _)| version != self.version);
        let is_due = if self.is_moving {
            tried != Some((self.version, size))
        } else {
            // The last position of a control that was let go. Without a shortcut, the exact preview is as fast.
            is_new && !self.is_costly
        };
        let is_wanted = self.is_from_movement && !self.is_finished();
        if !is_due || !is_wanted || self.quick_job.is_some() {
            return None;
        }
        self.tried_quick = Some((self.version, size));
        let ticket = self.ticket();
        self.quick_job = Some(QuickJob {
            ticket,
            version: self.version,
            adjustment: self.adjustment,
            is_costly: self.is_costly,
            started: now,
        });
        let is_half = self.slow == Some(self.adjustment) && !self.is_costly;
        Some(Job::Quick(ticket, size, is_half))
    }

    /// The exact preview to start now, if one is due and none is running.
    fn next_exact(&mut self, size: Option<Size>) -> Option<Job> {
        if self.exact_job.is_some() {
            return None;
        }
        let switch = AbandonSwitch::default();
        let job = if self.is_finished() {
            let size = size?;
            let shown = self
                .exact
                .as_ref()
                .map(|(version, size, _)| (*version, *size));
            let wanted = Some((self.version, size));
            if shown == wanted || self.tried_exact == wanted {
                return None;
            }
            self.tried_exact = wanted;
            Job::Reduce(self.ticket(), size, switch.clone())
        } else {
            if self.is_moving || self.tried_finished == Some(self.version) {
                return None;
            }
            self.tried_finished = Some(self.version);
            Job::Exact(self.ticket(), size, switch.clone())
        };
        self.exact_job = Some(ExactJob {
            ticket: self.last_ticket,
            version: self.version,
            size,
            switch,
        });
        Some(job)
    }

    /// A quick preview has ended at this time, with a picture unless it failed. Gives whether that is shown now,
    /// which it is unless there is an exact preview of the same or later edits.
    pub fn quick_ended(&mut self, ticket: Ticket, picture: Option<P>, now: Instant) -> bool {
        let Some(job) = self.quick_job.take_if(|job| job.ticket == ticket) else {
            return false;
        };
        if now.saturating_duration_since(job.started) > SLOW && !job.is_costly {
            self.slow = Some(job.adjustment);
        }
        let is_newer = (self.exact.as_ref()).is_none_or(|(version, ..)| job.version > *version);
        let shown = picture.filter(|_| is_newer);
        let is_shown = shown.is_some();
        if let Some(picture) = shown {
            self.quick = Some((job.version, picture));
        }
        is_shown
    }

    /// A finished image or an exact preview has ended, with a picture if there was room for one, or has failed. Gives
    /// whether it was still wanted. If not, its image must not be used either.
    pub fn exact_ended(&mut self, ticket: Ticket, result: Result<Option<P>, ()>) -> bool {
        let Some(job) = self.exact_job.take_if(|job| job.ticket == ticket) else {
            return false;
        };
        if let Ok(picture) = result {
            // Any change of the edits abandons the job, so they are still the same.
            self.finished = (self.edits.clone(), job.version);
            if let (Some(picture), Some(size)) = (picture, job.size) {
                self.exact = Some((job.version, size, picture));
                self.quick = None;
            }
        }
        true
    }

    /// The picture to show, perhaps for another size or for earlier edits. `None` until there is one.
    pub fn picture(&self) -> Option<&P> {
        let exact = self.exact.as_ref().map(|(_, _, picture)| picture);
        self.quick.as_ref().map(|(_, picture)| picture).or(exact)
    }

    /// Every picture that is kept.
    pub fn pictures(&self) -> impl Iterator<Item = &P> {
        let exact = self.exact.iter().map(|(_, _, picture)| picture);
        self.quick.iter().map(|(_, picture)| picture).chain(exact)
    }

    /// Whether the picture shown stays behind what the user wants for so long that they need a sign of it.
    pub fn is_working(&self) -> bool {
        let quick = self.quick.as_ref().map(|(version, _)| *version);
        let shown = quick.or(self.exact.as_ref().map(|(version, ..)| *version));
        self.is_costly && shown != Some(self.version)
    }

    /// Whether the finished image has the edits that are wanted.
    fn is_finished(&self) -> bool {
        self.finished.1 == self.version
    }

    /// A new ticket.
    fn ticket(&mut self) -> Ticket {
        self.last_ticket.0 += 1;
        self.last_ticket
    }
}

/// Nobody waits for the previews of a photo that was closed.
impl<E, P> Drop for Previews<E, P> {
    fn drop(&mut self) {
        if let Some(job) = &self.exact_job {
            job.switch.abandon();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Size = (300, 200);

    /// Made-up work on a made-up clock. Edits are numbers, and a picture is words that say what it was made from.
    struct Bench {
        previews: Previews<u32, String>,
        wanted: Wanted<u32>,
        now: Instant,
        /// The jobs started and not ended, with the edits that they were started for.
        running: Vec<(Job, u32)>,
    }

    impl Bench {
        /// A photo that was opened with the edits 0, and is shown with them.
        fn new() -> Self {
            let wanted = Wanted {
                edits: 0,
                is_moving: false,
                is_costly: false,
                size: Some(SIZE),
            };
            let mut bench = Self {
                previews: Previews::new(0),
                wanted,
                now: Instant::now(),
                running: Vec::new(),
            };
            bench.next();
            assert_eq!(bench.end("reduce"), "reduce 0");
            assert_eq!(bench.shown(), "reduce 0");
            bench
        }

        fn next(&mut self) {
            let jobs = self.previews.next(self.wanted.clone(), self.now);
            let edits = self.wanted.edits;
            self.running
                .extend(jobs.into_iter().map(|job| (job, edits)));
        }

        fn wait(&mut self, milliseconds: u64) {
            self.now += Duration::from_millis(milliseconds);
        }

        /// The control moves to these edits.
        fn drag(&mut self, edits: u32) {
            self.wanted.is_moving = true;
            self.wanted.edits = edits;
            self.next();
        }

        fn release(&mut self) {
            self.wanted.is_moving = false;
            self.next();
        }

        fn resize(&mut self, size: Size) {
            self.wanted.size = Some(size);
            self.next();
        }

        /// What is being calculated, in the order it was started.
        fn running(&self) -> Vec<String> {
            self.running.iter().map(Self::words).collect()
        }

        fn words((job, edits): &(Job, u32)) -> String {
            match job {
                Job::Quick(_, _, false) => format!("quick {edits}"),
                Job::Quick(_, _, true) => format!("half {edits}"),
                Job::Exact(..) => format!("exact {edits}"),
                Job::Reduce(..) => format!("reduce {edits}"),
            }
        }

        /// Ends the oldest job of this kind, and gives what it was. A job that was abandoned ends with a picture all
        /// the same, as if it had been done just before.
        fn end(&mut self, kind: &str) -> String {
            self.end_with(kind, true)
        }

        fn end_with(&mut self, kind: &str, is_made: bool) -> String {
            let found = self
                .running
                .iter()
                .position(|job| Self::words(job).starts_with(kind));
            let Some(at) = found else {
                return format!("no {kind} among {:?}", self.running());
            };
            let job = self.running.remove(at);
            let words = Self::words(&job);
            let picture = is_made.then(|| words.clone());
            match job.0 {
                Job::Quick(ticket, ..) => {
                    self.previews.quick_ended(ticket, picture, self.now);
                }
                Job::Exact(ticket, ..) | Job::Reduce(ticket, ..) => {
                    self.previews
                        .exact_ended(ticket, picture.map(Some).ok_or(()));
                }
            }
            self.next();
            words
        }

        fn shown(&self) -> &str {
            self.previews.picture().map_or("nothing", String::as_str)
        }
    }

    #[test]
    fn test_next_finishes_a_quick_preview_and_skips_positions_in_between() {
        let mut bench = Bench::new();
        bench.drag(1);
        for edits in [2, 3, 4] {
            bench.wait(10);
            bench.drag(edits);
            assert_eq!(bench.running(), ["quick 1"]);
        }
        assert_eq!(bench.shown(), "reduce 0");
        bench.end("quick");
        assert_eq!(bench.shown(), "quick 1");
        assert_eq!(bench.running(), ["quick 4"]);
        bench.end("quick");
        assert_eq!(bench.shown(), "quick 4");
        // Held still, there is nothing more to do, and no exact preview yet.
        assert!(bench.running.is_empty());
    }

    #[test]
    fn test_next_halves_the_size_while_quick_previews_are_slow() {
        let mut bench = Bench::new();
        bench.drag(1);
        bench.wait(100);
        bench.drag(2);
        bench.end("quick");
        // That was just fast enough.
        assert_eq!(bench.running(), ["quick 2"]);
        bench.wait(101);
        bench.end("quick");
        // The position that is shown is not made coarser.
        assert!(bench.running.is_empty());
        bench.drag(3);
        assert_eq!(bench.running(), ["half 3"]);
        bench.wait(5);
        bench.drag(4);
        bench.end("half");
        assert_eq!(bench.shown(), "half 3");
        // Fast again, but only because it is half.
        assert_eq!(bench.running(), ["half 4"]);
        bench.drag(5);
        bench.release();
        bench.end("half");
        // The last position still belongs to that movement.
        assert_eq!(bench.running(), ["exact 5", "half 5"]);
        bench.end("half");
        bench.drag(6);
        assert_eq!(bench.running().last().map(String::as_str), Some("quick 6"));
    }

    #[test]
    fn test_exact_preview_starts_at_once_when_a_control_is_let_go() {
        let mut bench = Bench::new();
        bench.drag(1);
        bench.drag(2);
        bench.release();
        // The quick one is not waited for.
        assert_eq!(bench.running(), ["quick 1", "exact 2"]);
        bench.end("quick");
        assert_eq!(bench.shown(), "quick 1");
        assert_eq!(bench.running(), ["exact 2", "quick 2"]);
        bench.end("exact");
        assert_eq!(bench.shown(), "exact 2");
        // A quick preview that comes after the exact one does not replace it.
        bench.end("quick");
        assert_eq!(bench.shown(), "exact 2");
        assert!(bench.running.is_empty());
        // A value that was typed needs no quick one.
        bench.wanted.edits = 3;
        bench.next();
        assert_eq!(bench.running(), ["exact 3"]);
    }

    #[test]
    fn test_exact_preview_is_abandoned_by_a_movement_and_never_shown() {
        let mut bench = Bench::new();
        bench.drag(1);
        bench.end("quick");
        bench.release();
        let Some((Job::Exact(ticket, _, _), _)) = bench.running.first().cloned() else {
            panic!("no exact preview among {:?}", bench.running());
        };
        // Taking hold of the control changes nothing yet.
        bench.wanted.is_moving = true;
        bench.next();
        assert!(bench.previews.exact_job.is_some());
        bench.drag(2);
        assert!(bench.previews.exact_job.is_none());
        assert_eq!(bench.running(), ["exact 1", "quick 2"]);
        let late = Ok(Some("late".to_owned()));
        assert!(!bench.previews.exact_ended(ticket, late));
        assert_eq!(bench.shown(), "quick 1");
        bench.end("quick");
        assert_eq!(bench.end("exact"), "exact 1");
        assert_eq!(bench.shown(), "quick 2");
        bench.release();
        bench.end("exact");
        assert_eq!(bench.shown(), "exact 2");
    }

    #[test]
    fn test_change_back_to_the_finished_edits_shows_them_at_once() {
        let mut bench = Bench::new();
        bench.drag(1);
        bench.end("quick");
        bench.drag(2);
        bench.drag(0);
        assert_eq!(bench.shown(), "reduce 0");
        bench.end("quick");
        assert_eq!(bench.shown(), "reduce 0");
        bench.release();
        assert!(bench.running.is_empty());
        // Not when they were only on their way.
        bench.drag(3);
        bench.end("quick");
        bench.release();
        bench.drag(4);
        bench.drag(3);
        bench.release();
        bench.end("quick");
        bench.end("exact");
        assert_eq!(bench.shown(), "quick 4");
        bench.end("exact");
        assert_eq!(bench.shown(), "exact 3");
    }

    #[test]
    fn test_next_follows_the_size() {
        let mut bench = Bench::new();
        bench.resize((200, 133));
        // Changes meanwhile wait.
        bench.resize((100, 67));
        assert_eq!(bench.running(), ["reduce 0"]);
        bench.end("reduce");
        let size = |job: &(Job, u32)| match &job.0 {
            Job::Quick(_, size, _) | Job::Reduce(_, size, _) => Some(*size),
            Job::Exact(_, size, _) => *size,
        };
        assert_eq!(bench.running.first().and_then(size), Some((100, 67)));
        bench.end("reduce");
        assert!(bench.running.is_empty());
        // While a control is held.
        bench.drag(1);
        bench.end("quick");
        bench.resize(SIZE);
        assert_eq!(bench.running(), ["quick 1"]);
        assert_eq!(bench.running.first().and_then(size), Some(SIZE));
        bench.release();
        bench.resize((200, 133));
        bench.end("quick");
        // The exact preview comes for the old size first.
        bench.end("exact");
        assert_eq!(bench.shown(), "exact 1");
        assert_eq!(bench.running(), ["reduce 1"]);
        bench.end("reduce");
        assert_eq!(bench.shown(), "reduce 1");
        // Without any room, edits still give a finished image.
        bench.wanted.size = None;
        bench.drag(2);
        bench.release();
        assert_eq!(bench.running(), ["exact 2"]);
        let Some((Job::Exact(ticket, None, _), _)) = bench.running.pop() else {
            panic!("there is a size");
        };
        assert!(bench.previews.exact_ended(ticket, Ok(None)));
        assert_eq!(bench.shown(), "reduce 1");
        bench.resize(SIZE);
        bench.end("reduce");
        assert_eq!(bench.shown(), "reduce 2");
    }

    #[test]
    fn test_costly_edits_keep_their_size_and_show_that_work_is_going_on() {
        let mut bench = Bench::new();
        assert!(!bench.previews.is_working());
        bench.wanted.is_costly = true;
        bench.drag(1);
        assert!(bench.previews.is_working());
        bench.wait(600);
        bench.drag(2);
        bench.end("quick");
        assert_eq!(bench.shown(), "quick 1");
        assert!(bench.previews.is_working());
        assert_eq!(bench.running(), ["quick 2"]);
        // Let go, the exact preview is as fast, so that no other quick one starts.
        bench.drag(3);
        bench.release();
        bench.end("quick");
        assert_eq!(bench.running(), ["exact 3"]);
        assert!(bench.previews.is_working());
        bench.end("exact");
        assert!(!bench.previews.is_working());
    }

    #[test]
    fn test_work_that_failed_is_not_tried_again() {
        let mut bench = Bench::new();
        bench.drag(1);
        bench.end_with("quick", false);
        assert!(bench.running.is_empty());
        bench.release();
        bench.end_with("exact", false);
        assert!(bench.running.is_empty());
        assert_eq!(bench.shown(), "reduce 0");
        bench.drag(2);
        bench.end("quick");
        assert_eq!(bench.shown(), "quick 2");
        bench.drag(0);
        bench.release();
        bench.resize((30, 20));
        bench.end_with("reduce", false);
        assert!(bench.running.is_empty());
        assert_eq!(bench.shown(), "reduce 0");
    }

    #[test]
    fn test_drop_abandons_the_exact_preview() {
        let mut bench = Bench::new();
        bench.wanted.edits = 1;
        bench.next();
        let Some((Job::Exact(_, _, switch), _)) = bench.running.pop() else {
            panic!("no exact preview");
        };
        let is_abandoned = || {
            let workers = editor_core::workers::Workers::all().abandoned_by(&switch);
            workers.share_runs(&mut [0], |_, _| {}).is_err()
        };
        assert!(!is_abandoned());
        drop(bench);
        assert!(is_abandoned());
    }
}
