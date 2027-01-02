//! Which preview to calculate next, and which to show. Nothing here calculates, waits or reads a clock, so all of it
//! can be tested with made-up work and times.
//!
//! [`Previews`] is told what the user wants after everything that happens, and gives the jobs to start. Each job has
//! a [`Ticket`], with which its result comes back.
//!
//! Where the wipe is shown, there are two pictures: the finished image on its right, and the image after the selected step
//! on its left. Both sides of a [`Layer`] always have the same edits, and one never replaces the other's partner.

use std::time::{Duration, Instant};

use editor_core::part::Part;
use editor_core::workers::AbandonSwitch;

/// If a quick preview takes longer than this, the next ones have half the width and height.
const SLOW: Duration = Duration::from_millis(100);

/// A width and height in pixels.
pub type Size = (u32, u32);

/// What is visible of a photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    /// How many pixels the whole photo is to have. Above 100%, these are fewer than it takes on the screen.
    pub size: Size,
    /// The part of them that is visible.
    pub part: Part,
    /// What is visible of the image after the selected step, to the left of the wipe's line. `None` while that is hidden.
    pub left: Option<Part>,
    /// What is visible of the finished image: all of `part` while the wipe is hidden.
    pub right: Part,
}

impl View {
    /// A view of this part without the wipe.
    pub fn new(size: Size, part: Part) -> Self {
        Self {
            size,
            part,
            left: None,
            right: part,
        }
    }

    /// The photo's size as `editor_core` takes it.
    pub fn photo(&self) -> (usize, usize) {
        (self.size.0 as usize, self.size.1 as usize)
    }

    /// Whether everything that `other` shows is visible here too, on the same side of the wipe and in pixels of any size.
    fn holds(&self, other: &Self) -> bool {
        let holds = |part: Part, other_part: &Part| {
            let part = part.resized(self.photo(), other.photo());
            part.holds(other_part)
        };
        let holds_left = match (self.left, &other.left) {
            (_, None) => true,
            (Some(part), Some(other_part)) => holds(part, other_part),
            (None, Some(_)) => false,
        };
        holds_left && holds(self.right, &other.right)
    }
}

/// Tells one job from the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Ticket(u64);

/// The same place in both sides of the wipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sides<P> {
    /// The image after the selected step. `None` if that was not asked for.
    pub left: Option<P>,
    /// The finished image.
    pub right: P,
}

/// What the user wants to see now.
#[derive(Debug, Clone)]
pub struct Wanted<E> {
    /// Everything that changes how the photo looks.
    pub edits: E,
    /// The same for the left side of the wipe. `None` while that is hidden.
    pub left: Option<E>,
    /// Whether a control is moving, and was not let go yet.
    pub is_moving: bool,
    /// Whether new edits, or the last ones in another size, get a quick preview even without a movement, since what is shown is no
    /// stand-in for them.
    pub is_urgent: bool,
    /// Whether there is no shortcut for a quick preview of these edits, so that it takes long at any size.
    pub is_costly: bool,
    /// What is visible of the photo, on each side of the wipe if one is wanted. `None` while there is no room for it.
    pub view: Option<View>,
    /// Whether the photo's own pixels are shown, and not fewer. Quick previews are then never made with fewer either.
    pub is_full_size: bool,
}

/// Something to calculate.
#[derive(Debug, Clone)]
pub enum Job {
    /// A quick preview of the edits wanted now for this view, or with half its width and height, and of the left side if
    /// one is wanted now: [`Previews::quick_ended`].
    Quick(Ticket, View, bool),
    /// The finished image with the edits wanted now, and the exact preview of the whole photo in this size, if there is
    /// any room for one: [`Previews::exact_ended`]. The switch abandons it.
    Exact(Ticket, Option<Size>, HasLeft, AbandonSwitch),
    /// An exact preview of the whole photo in this size from the finished image that there is already: [`Previews::exact_ended`]. The
    /// switch abandons it.
    Reduce(Ticket, Size, HasLeft, AbandonSwitch),
    /// Only the left side that is wanted now, for the finished image that is shown in this size already:
    /// [`Previews::left_ended`]. The switch abandons it.
    Left(Ticket, Size, AbandonSwitch),
}

/// Whether a job is to make the exact preview of the left side that is wanted now as well.
pub type HasLeft = bool;

/// The previews of one photo. `E` is everything that changes how it looks, and `P` a picture to show.
///
/// Edits are numbered by versions, which go up with every change, so that an older picture never takes the place of
/// a newer one.
#[derive(Debug)]
pub struct Previews<E, P> {
    /// The edits wanted last.
    edits: E,
    /// The edits wanted last for the left side of the wipe, unless that is hidden.
    left: Option<E>,
    version: u64,
    /// Whether this version is to get a quick preview, as a moving control gave it or it is urgent.
    has_quick: bool,
    is_urgent: bool,
    is_costly: bool,
    /// The edits that the finished image was made with, and the last version in which they were wanted.
    finished: (E, u64),
    /// The adjustment under way, or else the last. They are counted.
    adjustment: u64,
    is_moving: bool,
    is_full_size: bool,
    /// The adjustment in which a quick preview was slow.
    slow: Option<u64>,
    last_ticket: Ticket,
    quick_job: Option<QuickJob<E>>,
    exact_job: Option<ExactJob<E>>,
    /// What the last quick preview, finished image and exact preview were started for. None is tried twice.
    tried_quick: Option<(u64, View)>,
    tried_finished: Option<u64>,
    tried_exact: Option<(u64, Size, Option<E>)>,
    /// The last pictures. The quick one is there only while it is the newer.
    quick: Option<Layer<E, P>>,
    exact: Option<(Size, Layer<E, P>)>,
}

/// A picture of the finished image, and one of the image after a step of the same version. That is the step that was
/// selected when they were made.
#[derive(Debug)]
struct Layer<E, P> {
    version: u64,
    /// The left side, with the edits that it was made with.
    left: Option<(E, P)>,
    right: P,
}

impl<E: PartialEq, P> Layer<E, P> {
    /// Whether its left side is the one with these edits.
    fn has_left(&self, edits: &E) -> bool {
        self.left.as_ref().is_some_and(|(made, _)| made == edits)
    }

    fn sides(&self) -> Sides<&P> {
        Sides {
            left: self.left.as_ref().map(|(_, picture)| picture),
            right: &self.right,
        }
    }
}

/// A quick preview being calculated.
#[derive(Debug)]
struct QuickJob<E> {
    ticket: Ticket,
    version: u64,
    left: Option<E>,
    adjustment: u64,
    is_costly: bool,
    started: Instant,
}

/// An exact preview being calculated.
#[derive(Debug)]
struct ExactJob<E> {
    ticket: Ticket,
    version: u64,
    size: Option<Size>,
    left: LeftJob<E>,
    /// Whether the left side is all that it makes.
    is_left_only: bool,
    switch: AbandonSwitch,
}

/// What a job does about the left side.
#[derive(Debug, PartialEq)]
enum LeftJob<E> {
    /// Nothing, as none is wanted.
    None,
    /// Nothing, as the one that is shown already is the one to have.
    Keep,
    /// Makes the one with these edits.
    Make(E),
}

impl<E: Clone + PartialEq, P> Previews<E, P> {
    /// The previews of a photo whose finished image was made with these edits.
    pub fn new(edits: E) -> Self {
        Self {
            finished: (edits.clone(), 0),
            edits,
            left: None,
            version: 0,
            has_quick: false,
            is_urgent: false,
            is_costly: false,
            adjustment: 0,
            is_moving: false,
            is_full_size: false,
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
        self.is_urgent = wanted.is_urgent;
        self.is_costly = wanted.is_costly;
        self.is_full_size = wanted.is_full_size;
        if wanted.edits != self.edits {
            self.change(wanted.edits, wanted.is_urgent);
        }
        self.left = wanted.left;
        let quick = wanted.view.and_then(|view| self.next_quick(view, now));
        let exact = self.next_exact(wanted.view.map(|view| view.size));
        quick.into_iter().chain(exact).collect()
    }

    /// Makes these the edits that are wanted, with a quick preview if it `is_urgent`.
    fn change(&mut self, edits: E, is_urgent: bool) {
        self.version += 1;
        self.has_quick = self.is_moving || is_urgent;
        if let Some(job) = self.exact_job.take() {
            job.switch.abandon();
        }
        self.tried_exact = None;
        if edits == self.finished.0 {
            // Back to what there is already.
            if let Some((_, layer)) = &mut self.exact
                && layer.version == self.finished.1
            {
                layer.version = self.version;
                self.quick = None;
            }
            self.finished.1 = self.version;
        }
        self.edits = edits;
    }

    /// The quick preview to start now, if one is due and none is running.
    fn next_quick(&mut self, view: View, now: Instant) -> Option<Job> {
        let tried = self.tried_quick;
        let tried = tried.filter(|(version, _)| *version == self.version);
        // Moving around the photo, or the line of the wipe, can show a part that the last one does not have.
        let holds = tried.is_some_and(|(_, tried)| tried.holds(&view));
        let is_due = if self.is_moving || self.is_urgent {
            let is_resized = tried.is_some_and(|(_, tried)| tried.size != view.size);
            (!holds || is_resized) && (self.is_moving || !self.is_costly)
        } else {
            // The last position of a control that was let go. Without a shortcut, the exact preview is as fast.
            !holds && !self.is_costly
        };
        let is_wanted = self.has_quick && !self.is_finished();
        if !is_due || !is_wanted || self.quick_job.is_some() {
            return None;
        }
        self.tried_quick = Some((self.version, view));
        let ticket = self.ticket();
        self.quick_job = Some(QuickJob {
            ticket,
            version: self.version,
            left: self.left.clone(),
            adjustment: self.adjustment,
            is_costly: self.is_costly,
            started: now,
        });
        let is_slow = self.slow == Some(self.adjustment);
        let is_half = is_slow && !self.is_costly && !self.is_full_size;
        Some(Job::Quick(ticket, view, is_half))
    }

    /// The exact preview to start now, if one is due and none is running.
    fn next_exact(&mut self, size: Option<Size>) -> Option<Job> {
        let is_useless = |job: &mut ExactJob<E>| {
            let is_wanted =
                matches!(&job.left, LeftJob::Make(left) if Some(left) == self.left.as_ref());
            job.is_left_only && !is_wanted
        };
        if let Some(job) = self.exact_job.take_if(is_useless) {
            job.switch.abandon();
            self.tried_exact = None;
        }
        if self.exact_job.is_some() {
            return None;
        }
        let switch = AbandonSwitch::default();
        let make = |left: &Option<E>| left.clone().map_or(LeftJob::None, LeftJob::Make);
        let (left, is_left_only, job) = if self.is_finished() {
            let size = size?;
            let shown = (self.exact.as_ref())
                .filter(|(shown, layer)| (layer.version, *shown) == (self.version, size))
                .map(|(_, layer)| layer);
            // Where there is no line to see yet, the finished image does not wait for the left side.
            let left = match shown {
                Some(layer) => {
                    let missing = self.left.as_ref().filter(|left| !layer.has_left(left));
                    Some(missing?.clone())
                }
                None => self.left.clone().filter(|_| self.is_wipe_shown()),
            };
            let is_left_only = shown.is_some();
            let wanted = Some((self.version, size, left.clone()));
            if self.tried_exact == wanted {
                return None;
            }
            self.tried_exact = wanted;
            let (ticket, switch) = (self.ticket(), switch.clone());
            let job = if is_left_only {
                Job::Left(ticket, size, switch)
            } else {
                Job::Reduce(ticket, size, left.is_some(), switch)
            };
            (make(&left), is_left_only, job)
        } else {
            if self.is_moving || self.tried_finished == Some(self.version) {
                return None;
            }
            self.tried_finished = Some(self.version);
            let has_it = |left: &E| {
                let exact = self.exact.as_ref();
                exact.is_some_and(|(shown, layer)| Some(*shown) == size && layer.has_left(left))
            };
            let left = match &self.left {
                Some(left) if has_it(left) => LeftJob::Keep,
                left => make(&left.clone().filter(|_| size.is_some())),
            };
            let has_left = matches!(left, LeftJob::Make(_));
            let job = Job::Exact(self.ticket(), size, has_left, switch.clone());
            (left, false, job)
        };
        self.exact_job = Some(ExactJob {
            ticket: self.last_ticket,
            version: self.version,
            size,
            left,
            is_left_only,
            switch,
        });
        Some(job)
    }

    /// A quick preview has ended at this time, with a picture of each side that was asked for unless it failed. Gives
    /// whether they are shown now, which they are unless there is an exact preview of the same or later edits.
    pub fn quick_ended(&mut self, ticket: Ticket, made: Option<Sides<P>>, now: Instant) -> bool {
        let Some(job) = self.quick_job.take_if(|job| job.ticket == ticket) else {
            return false;
        };
        if now.saturating_duration_since(job.started) > SLOW && !job.is_costly {
            self.slow = Some(job.adjustment);
        }
        let exact = self.exact.as_ref().map(|(_, layer)| layer.version);
        let is_newer = exact.is_none_or(|version| job.version > version);
        let Some(Sides { left, right }) = made.filter(|_| is_newer) else {
            return false;
        };
        self.quick = Some(Layer {
            version: job.version,
            left: job.left.zip(left),
            right,
        });
        true
    }

    /// A finished image or an exact preview has ended, with a picture of each side that was asked for if there was room
    /// for one, or has failed. Gives whether it was still wanted. If not, its image must not be used either.
    pub fn exact_ended(&mut self, ticket: Ticket, result: Result<Option<Sides<P>>, ()>) -> bool {
        let is_it = |job: &mut ExactJob<E>| job.ticket == ticket && !job.is_left_only;
        let Some(job) = self.exact_job.take_if(is_it) else {
            return false;
        };
        if let Ok(made) = result {
            // Any change of the edits abandons the job, so they are still the same.
            self.finished = (self.edits.clone(), job.version);
            if let (Some(made), Some(size)) = (made, job.size) {
                let left = match job.left {
                    LeftJob::None => None,
                    LeftJob::Keep => self.exact.take().and_then(|(_, layer)| layer.left),
                    LeftJob::Make(edits) => made.left.map(|left| (edits, left)),
                };
                let layer = Layer {
                    version: job.version,
                    left,
                    right: made.right,
                };
                self.exact = Some((size, layer));
                self.quick = None;
            }
        }
        true
    }

    /// The left side alone has ended, with a picture unless it failed. Gives whether it was still wanted.
    pub fn left_ended(&mut self, ticket: Ticket, picture: Option<P>) -> bool {
        let is_it = |job: &mut ExactJob<E>| job.ticket == ticket && job.is_left_only;
        let Some(job) = self.exact_job.take_if(is_it) else {
            return false;
        };
        // Nothing else can have changed the exact preview meanwhile.
        if let (LeftJob::Make(edits), Some(picture), Some((_, layer))) =
            (job.left, picture, &mut self.exact)
        {
            layer.left = Some((edits, picture));
        }
        true
    }

    /// Every picture that is kept, and is to be shown, each over those before it. They can be for another size, or for
    /// earlier edits or another step selected then, but both sides of each belong together. The exact one has the whole photo.
    /// The quick one is newer, but can have only a part of the photo.
    pub fn pictures(&self) -> impl Iterator<Item = Sides<&P>> {
        let exact = self.exact.iter().map(|(_, layer)| layer);
        exact.chain(&self.quick).map(Layer::sides)
    }

    /// Whether to show the wipe: it is wanted, and the newest picture has a left side.
    pub fn is_wipe_shown(&self) -> bool {
        let last = self.pictures().last();
        self.left.is_some() && last.is_some_and(|sides| sides.left.is_some())
    }

    /// Whether the picture shown stays behind what the user wants for so long that they need a sign of it.
    pub fn is_working(&self) -> bool {
        let exact = self.exact.as_ref().map(|(_, layer)| layer);
        let shown = self.quick.as_ref().or(exact);
        self.is_costly && shown.map(|layer| layer.version) != Some(self.version)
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

    /// The whole photo in this size.
    fn whole(size: Size) -> View {
        let part = Part::whole((size.0 as usize, size.1 as usize));
        View::new(size, part)
    }

    /// Made-up work on a made-up clock. Edits are numbers, and a picture is words that say what it was made from.
    struct Bench {
        previews: Previews<u32, String>,
        wanted: Wanted<u32>,
        now: Instant,
        /// The jobs started and not ended, with the edits that they were started for, and those of the left side.
        running: Vec<(Job, u32, Option<u32>)>,
    }

    impl Bench {
        /// A photo that was opened with the edits 0, and is shown with them.
        fn new() -> Self {
            let wanted = Wanted {
                edits: 0,
                left: None,
                is_moving: false,
                is_urgent: false,
                is_costly: false,
                view: Some(whole(SIZE)),
                is_full_size: false,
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
            let (edits, left) = (self.wanted.edits, self.wanted.left);
            self.running
                .extend(jobs.into_iter().map(|job| (job, edits, left)));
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
            self.look_at(whole(size));
        }

        fn look_at(&mut self, view: View) {
            self.wanted.view = Some(view);
            self.next();
        }

        /// What is being calculated, in the order it was started.
        fn running(&self) -> Vec<String> {
            self.running.iter().map(Self::words).collect()
        }

        fn words((job, edits, left): &(Job, u32, Option<u32>)) -> String {
            match job {
                Job::Quick(_, _, false) => format!("quick {edits}"),
                Job::Quick(_, _, true) => format!("half {edits}"),
                Job::Exact(..) => format!("exact {edits}"),
                Job::Reduce(..) => format!("reduce {edits}"),
                Job::Left(..) => format!("left {}", left.unwrap_or(0)),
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
            let left = job.2.map(|left| format!("left {left}"));
            let sides = |has_left: bool| {
                is_made.then(|| Sides {
                    left: left.clone().filter(|_| has_left),
                    right: words.clone(),
                })
            };
            match job.0 {
                Job::Quick(ticket, ..) => {
                    self.previews.quick_ended(ticket, sides(true), self.now);
                }
                Job::Exact(ticket, _, has_left, _) | Job::Reduce(ticket, _, has_left, _) => {
                    let sides = sides(has_left).map(Some).ok_or(());
                    self.previews.exact_ended(ticket, sides);
                }
                Job::Left(ticket, ..) => {
                    self.previews.left_ended(ticket, left.filter(|_| is_made));
                }
            }
            self.next();
            words
        }

        fn shown(&self) -> &str {
            let last = self.previews.pictures().last();
            last.map_or("nothing", |sides| sides.right.as_str())
        }

        /// What is to the left of the wipe. `None` while it is hidden.
        fn left(&self) -> Option<&str> {
            let last = self.previews.pictures().last()?;
            let left = last.left.filter(|_| self.previews.is_wipe_shown());
            left.map(String::as_str)
        }

        /// Wants the left side with these edits, or none.
        fn select(&mut self, left: Option<u32>) {
            self.wanted.left = left;
            self.next();
        }

        /// Ends every job until none is left.
        fn end_all(&mut self) {
            while !self.running.is_empty() {
                self.end("");
            }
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
        let Some((Job::Exact(ticket, ..), ..)) = bench.running.first().cloned() else {
            panic!("no exact preview among {:?}", bench.running());
        };
        // Taking hold of the control changes nothing yet.
        bench.wanted.is_moving = true;
        bench.next();
        assert!(bench.previews.exact_job.is_some());
        bench.drag(2);
        assert!(bench.previews.exact_job.is_none());
        assert_eq!(bench.running(), ["exact 1", "quick 2"]);
        let late = Ok(Some(Sides {
            left: None,
            right: "late".to_owned(),
        }));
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
        let size = |job: &(Job, u32, Option<u32>)| match &job.0 {
            Job::Quick(_, view, _) => Some(view.size),
            Job::Reduce(_, size, ..) | Job::Left(_, size, _) => Some(*size),
            Job::Exact(_, size, ..) => *size,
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
        bench.wanted.view = None;
        bench.drag(2);
        bench.release();
        assert_eq!(bench.running(), ["exact 2"]);
        let Some((Job::Exact(ticket, None, ..), ..)) = bench.running.pop() else {
            panic!("there is a size");
        };
        assert!(bench.previews.exact_ended(ticket, Ok(None)));
        assert_eq!(bench.shown(), "reduce 1");
        bench.resize(SIZE);
        bench.end("reduce");
        assert_eq!(bench.shown(), "reduce 2");
    }

    /// A photo of 6000 x 4000 pixels at 100%, with the visible part starting at this column.
    fn zoomed(left: usize) -> View {
        let part = Part {
            left,
            top: 1000,
            width: 300,
            height: 200,
        };
        View::new((6000, 4000), part)
    }

    #[test]
    fn test_next_makes_a_quick_preview_of_each_part_that_comes_into_view() {
        let mut bench = Bench::new();
        bench.wanted.is_full_size = true;
        bench.look_at(zoomed(1000));
        bench.end("reduce");
        // With every edit in place, moving around needs nothing.
        bench.look_at(zoomed(1100));
        assert!(bench.running.is_empty());
        bench.drag(1);
        bench.end("quick");
        // Zoomed in further, the same pixels are still there.
        let closer = View::new(
            zoomed(0).size,
            Part {
                width: 100,
                ..zoomed(1150).part
            },
        );
        bench.look_at(closer);
        assert!(bench.running.is_empty());
        bench.look_at(zoomed(1101));
        assert_eq!(bench.running(), ["quick 1"]);
        bench.look_at(zoomed(3000));
        assert_eq!(bench.running(), ["quick 1"]);
        bench.end("quick");
        assert_eq!(bench.running(), ["quick 1"]);
        bench.end("quick");
        // Also after the control was let go, until the exact preview is there.
        bench.release();
        assert_eq!(bench.running(), ["exact 1"]);
        bench.look_at(zoomed(2000));
        assert_eq!(bench.running(), ["exact 1", "quick 1"]);
        bench.end("quick");
        bench.look_at(whole(SIZE));
        assert_eq!(bench.running(), ["exact 1", "quick 1"]);
        // The exact one stays under the quick one, for what that does not have.
        let pictures: Vec<&String> = bench.previews.pictures().map(|one| one.right).collect();
        assert_eq!(pictures, ["reduce 0", "quick 1"]);
        bench.end("exact");
        bench.end("quick");
        bench.end("reduce");
        bench.look_at(zoomed(1000));
        bench.end("reduce");
        assert!(bench.running.is_empty());
        let pictures: Vec<&String> = bench.previews.pictures().map(|one| one.right).collect();
        assert_eq!(pictures, ["reduce 1"]);
    }

    #[test]
    fn test_next_never_halves_the_photo_s_own_pixels() {
        let mut bench = Bench::new();
        bench.wanted.is_full_size = true;
        bench.look_at(zoomed(1000));
        bench.end("reduce");
        for edits in 1..4 {
            bench.drag(edits);
            bench.wait(500);
            assert_eq!(bench.end("quick"), format!("quick {edits}"));
        }
        // It was slow all the same, so that it is halved once zoomed out.
        bench.wanted.is_full_size = false;
        bench.look_at(whole(SIZE));
        assert_eq!(bench.running(), ["half 3"]);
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
        let Some((Job::Exact(.., switch), ..)) = bench.running.pop() else {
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

    #[test]
    fn test_selecting_a_step_makes_only_the_left_side() {
        let mut bench = Bench::new();
        bench.select(Some(10));
        assert_eq!(bench.left(), None);
        assert_eq!(bench.end("left"), "left 10");
        assert_eq!(bench.left(), Some("left 10"));
        assert!(bench.running.is_empty());
        // Until the next one is there, the last stays.
        bench.select(Some(20));
        assert_eq!(bench.left(), Some("left 10"));
        assert_eq!(bench.end("left"), "left 20");
        assert_eq!(bench.left(), Some("left 20"));
        // Hidden and shown again, nothing is needed.
        for left in [None, Some(20)] {
            bench.select(left);
            assert_eq!(bench.left().is_some(), left.is_some());
            assert!(bench.running.is_empty());
        }
        // One that nobody will see is given up for the next, or for none.
        bench.select(Some(30));
        bench.select(Some(40));
        assert_eq!(bench.running(), ["left 30", "left 40"]);
        bench.end("left 30");
        assert_eq!(bench.left(), Some("left 20"));
        bench.select(None);
        bench.end("left 40");
        bench.select(Some(20));
        assert!(bench.running.is_empty());
        assert_eq!(bench.left(), Some("left 20"));
        // One that failed is not tried again.
        bench.select(Some(50));
        bench.end_with("left", false);
        assert!(bench.running.is_empty());
        assert_eq!((bench.shown(), bench.left()), ("reduce 0", Some("left 20")));
    }

    #[test]
    fn test_photo_does_not_wait_for_a_wipe_that_is_not_there_yet() {
        let mut bench = Bench::new();
        bench.wanted.left = Some(10);
        bench.resize((200, 133));
        assert_eq!(bench.running(), ["reduce 0"]);
        bench.select(Some(20));
        bench.end("left 10");
        bench.end("reduce");
        assert_eq!(bench.running(), ["left 20"]);
        bench.end("left");
        // Once it is there, both sides get another size together.
        bench.resize(SIZE);
        assert!(matches!(
            bench.running.as_slice(),
            [(Job::Reduce(_, SIZE, true, _), ..)]
        ));
        bench.end("reduce");
        assert!(bench.running.is_empty());
        assert_eq!(bench.left(), Some("left 20"));
    }

    #[test]
    fn test_left_side_that_stays_the_same_is_not_made_again() {
        let mut bench = Bench::new();
        bench.select(Some(10));
        bench.end("left");
        // A change behind the selected step.
        bench.wanted.edits = 1;
        bench.next();
        assert!(matches!(
            bench.running.as_slice(),
            [(Job::Exact(_, _, false, _), ..)]
        ));
        bench.end("exact");
        assert_eq!((bench.shown(), bench.left()), ("exact 1", Some("left 10")));
        // While the wipe is hidden, nothing is made for it, and the last one is of no use any more.
        bench.wanted.edits = 2;
        bench.select(None);
        bench.end("exact");
        bench.select(Some(20));
        assert_eq!(bench.left(), None);
        bench.end_all();
        assert_eq!((bench.shown(), bench.left()), ("exact 2", Some("left 20")));
    }

    #[test]
    fn test_both_sides_always_have_the_same_edits() {
        /// The edits that words like these end with.
        fn edits(words: &str) -> Option<u32> {
            words.split(' ').next_back()?.parse().ok()
        }
        let mut bench = Bench::new();
        let (mut random, mut shown) = (1_u32, 0);
        let mut last_edits = 0;
        for number in 0..20_000 {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let choice = random >> 16;
            // The left side after a step belongs to the edits times 10.
            let step = bench.wanted.left.map(|left| left % 10);
            match choice % 8 {
                0 | 1 => {
                    last_edits += 1;
                    bench.wanted.left = step.map(|step| last_edits * 10 + step);
                    if choice % 8 == 0 {
                        bench.drag(last_edits);
                    } else {
                        bench.wanted.edits = last_edits;
                        bench.release();
                    }
                }
                2 => bench.release(),
                3 => {
                    let step = (choice / 8) % 5;
                    bench.select((step < 4).then_some(bench.wanted.edits * 10 + step));
                }
                4 => bench.resize([SIZE, (200, 133)][(choice / 8 % 2) as usize]),
                _ if bench.running.is_empty() => {}
                _ => {
                    let job = (choice / 8) as usize % bench.running.len();
                    let words = Bench::words(&bench.running[job]);
                    bench.end_with(&words, choice % 11 > 0);
                }
            }
            for sides in bench.previews.pictures() {
                if let Some(left) = sides.left {
                    let left = edits(left).map(|left| left / 10);
                    assert_eq!(left, edits(sides.right), "{number}: {sides:?}");
                }
            }
            shown += u32::from(bench.left().is_some());
        }
        assert!(shown > 5000, "{shown}");
        bench.wanted.edits = last_edits + 1;
        bench.wanted.left = Some(bench.wanted.edits * 10);
        bench.release();
        bench.end_all();
        assert_eq!(edits(bench.shown()), Some(last_edits + 1));
        assert_eq!(bench.left().and_then(edits), bench.wanted.left);
    }

    #[test]
    fn test_quick_preview_is_made_again_for_what_moving_the_line_shows() {
        /// The part seen at [`zoomed`] 1000, with the line this many columns to the right of its left edge.
        fn divided(line: usize) -> View {
            let view = zoomed(1000);
            let part = view.part;
            let left = Part {
                width: line,
                ..part
            };
            let right = Part {
                left: part.left + line,
                width: part.width - line,
                ..part
            };
            View {
                left: Some(left),
                right,
                ..view
            }
        }
        let mut bench = Bench::new();
        bench.wanted.is_full_size = true;
        bench.wanted.left = Some(10);
        bench.look_at(divided(100));
        bench.end_all();
        // With every edit in place, moving the line needs nothing.
        bench.look_at(divided(50));
        assert!(bench.running.is_empty());
        bench.drag(1);
        bench.end("quick");
        bench.release();
        assert_eq!(bench.running(), ["exact 1"]);
        for line in [60, 40] {
            bench.look_at(divided(line));
            assert_eq!(bench.running(), ["exact 1", "quick 1"]);
            bench.end("quick");
            bench.look_at(divided(line));
            assert_eq!(bench.running(), ["exact 1"]);
        }
        // Without the line, all of the finished image is seen.
        bench.wanted.left = None;
        bench.look_at(zoomed(1000));
        assert_eq!(bench.running(), ["exact 1", "quick 1"]);
        bench.end_all();
        assert_eq!(bench.shown(), "exact 1");
    }
}
