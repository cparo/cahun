//! Sharing work out over the processor's cores, and giving it up.
//!
//! A step divides its work into pieces, which [`Workers::share`] hands to threads as they come free. So slow
//! cores take fewer pieces than fast ones. For the result not to depend on the number of threads, the
//! pieces must not depend on it either, and each must write only its own part of the result.

use std::num::NonZeroUsize;
use std::panic::resume_unwind;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use crate::error::Abandoned;

/// How many pixels make up a piece where each is worked on by itself.
const PIXELS: usize = 1 << 14;

/// How many rows make up a piece where a whole row is worked on at a time.
pub(crate) const ROWS: usize = 8;

/// The threads that a calculation may use, and the switch that abandons it, if it has one.
///
/// Threads are started for each step and have ended when it returns.
#[derive(Debug, Clone)]
pub struct Workers {
    threads: NonZeroUsize,
    switch: Option<AbandonSwitch>,
    gives_way_to: Option<RightOfWay>,
}

impl Workers {
    /// As many threads as the processor has cores for.
    pub fn all() -> Self {
        Self::limited_to(thread::available_parallelism().unwrap_or(NonZeroUsize::MIN))
    }

    /// At most this many threads, the calling one included.
    pub fn limited_to(threads: NonZeroUsize) -> Self {
        Self {
            threads,
            switch: None,
            gives_way_to: None,
        }
    }

    /// Half as many, for long work that the user does not wait for, such as an export. That leaves cores for other work.
    /// While anyone has the right of way, these wait before they take the next piece.
    pub fn in_background(right_of_way: &RightOfWay) -> Self {
        let half = Self::all().threads.get() / 2;
        Self {
            gives_way_to: Some(right_of_way.clone()),
            ..Self::limited_to(NonZeroUsize::new(half).unwrap_or(NonZeroUsize::MIN))
        }
    }

    /// The same threads, for work that this switch abandons.
    pub fn abandoned_by(self, switch: &AbandonSwitch) -> Self {
        Self {
            switch: Some(switch.clone()),
            ..self
        }
    }

    /// Does `work` on every piece. Each thread has a state of its own from `start`, for room to work in.
    /// Pieces are taken in order, but finished in any.
    ///
    /// A piece that panics stops the others soon, and the panic goes on in the caller.
    ///
    /// # Errors
    ///
    /// When the work was abandoned. Some pieces may then not be done, so the result must not be used.
    pub(crate) fn share<Piece: Send, State>(
        &self,
        pieces: impl Iterator<Item = Piece> + Send,
        start: impl Fn() -> State + Sync,
        work: impl Fn(&mut State, Piece) + Sync,
    ) -> Result<(), Abandoned> {
        let most = pieces.size_hint().1.unwrap_or(usize::MAX);
        let helpers = self.threads.get().min(most).saturating_sub(1);
        let pieces = Mutex::new(pieces);
        let panicked = AtomicBool::new(false);
        let run = || {
            let _notice = PanicNotice(&panicked);
            let mut state = None;
            while self.may_go_on() && !panicked.load(Ordering::Relaxed) {
                // Released before the work starts. Only the iterator can panic while it is held.
                let piece = pieces.lock().unwrap_or_else(PoisonError::into_inner).next();
                let Some(piece) = piece else { break };
                work(state.get_or_insert_with(&start), piece);
            }
        };
        thread::scope(|scope| {
            // With fewer threads than wanted, the work only takes longer.
            let helpers: Vec<_> = (0..helpers)
                .map_while(|_| thread::Builder::new().spawn_scoped(scope, run).ok())
                .collect();
            run();
            for helper in helpers {
                if let Err(panic) = helper.join() {
                    resume_unwind(panic);
                }
            }
        });
        if self.is_abandoned() {
            return Err(Abandoned);
        }
        Ok(())
    }

    /// Does `work` on the rows of an image `width` pixels wide, several at a time. It gets the number of the
    /// first and the rows themselves.
    pub(crate) fn share_rows<T: Send>(
        &self,
        values: &mut [T],
        width: usize,
        work: impl Fn(usize, &mut [T]) + Sync,
    ) -> Result<(), Abandoned> {
        let pieces = values.chunks_mut(ROWS * width).enumerate();
        self.share(pieces, || (), |(), (piece, rows)| work(piece * ROWS, rows))
    }

    /// Does `work` on runs of values, which do not need to be rows. It gets the place of the first and the run.
    ///
    /// # Errors
    ///
    /// When the work was abandoned. Some values may then be unchanged, so they must not be used.
    pub fn share_runs<T: Send>(
        &self,
        values: &mut [T],
        work: impl Fn(usize, &mut [T]) + Sync,
    ) -> Result<(), Abandoned> {
        let pieces = values.chunks_mut(PIXELS).enumerate();
        self.share(pieces, || (), |(), (piece, run)| work(piece * PIXELS, run))
    }

    /// What `work` gives for each number below `count`, in order.
    pub(crate) fn collect<T: Send>(
        &self,
        count: usize,
        work: impl Fn(usize) -> T + Sync,
    ) -> Result<Vec<T>, Abandoned> {
        let mut results: Vec<Option<T>> = (0..count).map(|_| None).collect();
        let pieces = results.iter_mut().enumerate();
        self.share(pieces, || (), |(), (at, result)| *result = Some(work(at)))?;
        Ok(results.into_iter().flatten().collect())
    }

    /// Whether the work may go on, which is so unless it was abandoned. First waits while other work has the right of way.
    /// Work that is not shared out has to ask now and then.
    pub fn may_go_on(&self) -> bool {
        // Asked often enough that nobody notices. This way, abandoning needs to wake no one.
        const WAIT: Duration = Duration::from_millis(1);
        while let Some(right) = &self.gives_way_to
            && right.is_taken()
            && !self.is_abandoned()
        {
            thread::sleep(WAIT);
        }
        !self.is_abandoned()
    }

    /// Whether the work was abandoned.
    pub fn is_abandoned(&self) -> bool {
        self.switch
            .as_ref()
            .is_some_and(AbandonSwitch::is_abandoned)
    }
}

/// Abandons the work of every [`Workers`] that was given a copy of it. It cannot be turned back.
#[derive(Debug, Clone, Default)]
pub struct AbandonSwitch(Arc<AtomicBool>);

impl AbandonSwitch {
    /// Abandons the work. It ends with [`Abandoned`] as soon as the pieces that were started are done.
    pub fn abandon(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Whether the work was abandoned.
    pub fn is_abandoned(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Lets work that the user waits for go before the work of every [`Workers::in_background`] that was given a copy of it.
#[derive(Debug, Clone, Default)]
pub struct RightOfWay(Arc<AtomicUsize>);

impl RightOfWay {
    /// Takes it until the value that this gives is dropped. Several can have it at once.
    pub fn take(&self) -> HasRightOfWay {
        self.0.fetch_add(1, Ordering::Relaxed);
        HasRightOfWay(self.clone())
    }

    fn is_taken(&self) -> bool {
        self.0.load(Ordering::Relaxed) > 0
    }
}

/// Has the right of way while it exists.
#[derive(Debug)]
pub struct HasRightOfWay(RightOfWay);

impl Drop for HasRightOfWay {
    fn drop(&mut self) {
        self.0.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Notes if the thread that holds it panics.
struct PanicNotice<'a>(&'a AtomicBool);

impl Drop for PanicNotice<'_> {
    fn drop(&mut self) {
        if thread::panicking() {
            self.0.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use super::*;

    /// Workers with 1, 2, 3 and 8 threads.
    fn each_count() -> impl Iterator<Item = Workers> {
        let counts = [1, 2, 3, 8].into_iter().filter_map(NonZeroUsize::new);
        counts.map(Workers::limited_to)
    }

    /// Counts how many of it exist.
    struct Counted<'a>(&'a AtomicUsize);

    impl<'a> Counted<'a> {
        fn new(count: &'a AtomicUsize) -> Self {
            count.fetch_add(1, Ordering::SeqCst);
            Self(count)
        }
    }

    impl Drop for Counted<'_> {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn test_share_rows_and_runs_cover_everything_once() -> Result<(), Abandoned> {
        for workers in each_count() {
            for rows in [1, ROWS, 3 * ROWS + 1] {
                let mut values = vec![0; rows * 5];
                workers.share_rows(&mut values, 5, |first, rows| {
                    for (at, value) in rows.iter_mut().enumerate() {
                        *value += first + at / 5 + 1;
                    }
                })?;
                assert!((0..rows * 5).all(|at| values[at] == at / 5 + 1));
            }
            for count in [0, 1, PIXELS, 3 * PIXELS + 1] {
                let mut values = vec![0; count];
                workers.share_runs(&mut values, |first, run| {
                    for (at, value) in (first..).zip(run) {
                        *value += at + 1;
                    }
                })?;
                assert!((0..count).all(|at| values[at] == at + 1));
            }
            let squares: Vec<usize> = (0..100).map(|n| n * n).collect();
            assert_eq!(workers.collect(100, |n| n * n)?, squares);
        }
        Ok(())
    }

    #[test]
    fn test_share_uses_at_most_the_threads_it_may() -> Result<(), Abandoned> {
        for workers in each_count() {
            let (states, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let start = || {
                let state = Counted::new(&states);
                most.fetch_max(states.load(Ordering::SeqCst), Ordering::SeqCst);
                state
            };
            workers.share(0..64, start, |_, _| {
                thread::sleep(Duration::from_micros(200))
            })?;
            assert!(most.into_inner() <= workers.threads.get());
            assert_eq!(states.into_inner(), 0);
        }
        Ok(())
    }

    #[test]
    fn test_share_stops_soon_when_abandoned_and_leaves_no_thread() {
        for workers in each_count() {
            let switch = AbandonSwitch::default();
            let workers = workers.abandoned_by(&switch);
            let (threads, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let result = workers.share(
                0..1_000_000,
                || Counted::new(&threads),
                |_, piece| {
                    if piece == 20 {
                        switch.abandon();
                    }
                    done.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_micros(50));
                },
            );
            assert_eq!(result, Err(Abandoned));
            assert_eq!(threads.into_inner(), 0);
            assert!(done.into_inner() < 10_000);
            // Nothing is started any more.
            let result = workers.collect(3, |_| done_after_abandoning());
            assert_eq!(result, Err(Abandoned));
        }
    }

    /// Never called, since the work it stands for was abandoned before.
    fn done_after_abandoning() {
        panic!("abandoned work was started");
    }

    #[test]
    fn test_work_in_background_waits_while_another_has_the_right_of_way()
    -> Result<(), Box<dyn Error>> {
        let right = RightOfWay::default();
        let switch = AbandonSwitch::default();
        let workers = Workers::in_background(&right).abandoned_by(&switch);
        assert!(2 * workers.threads.get() <= Workers::all().threads.get().max(2));
        let done = AtomicUsize::new(0);
        let count = || workers.collect(4, |_| done.fetch_add(1, Ordering::SeqCst));
        thread::scope(|scope| {
            let (first, second) = (right.take(), right.take());
            let waiting = scope.spawn(count);
            drop(first);
            thread::sleep(Duration::from_millis(20));
            assert_eq!(done.load(Ordering::SeqCst), 0);
            // Other work goes on meanwhile.
            assert_eq!(Workers::all().collect(2, |at| at), Ok(vec![0, 1]));
            drop(second);
            assert!(waiting.join().is_ok_and(|result| result.is_ok()));
            assert_eq!(done.load(Ordering::SeqCst), 4);
            // Abandoning does not wait for anyone.
            let _taken = right.take();
            let waiting = scope.spawn(count);
            switch.abandon();
            assert!(waiting.join().is_ok_and(|result| result == Err(Abandoned)));
            assert_eq!(done.load(Ordering::SeqCst), 4);
        });
        Ok(())
    }

    #[test]
    fn test_share_reports_abandoning_during_the_last_piece() {
        let switch = AbandonSwitch::default();
        let workers = Workers::all().abandoned_by(&switch);
        let result = workers.collect(1, |_| switch.abandon());
        assert_eq!(result, Err(Abandoned));
    }

    #[test]
    fn test_share_passes_on_a_panic_and_leaves_no_thread() -> Result<(), Box<dyn Error>> {
        for workers in each_count() {
            let (threads, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
            let work = |_: &mut Counted<'_>, piece| {
                if piece == 20 {
                    panic!("this message belongs to a test that passes");
                }
                done.fetch_add(1, Ordering::SeqCst);
                thread::sleep(Duration::from_micros(50));
            };
            let share = || workers.share(0..1_000_000, || Counted::new(&threads), work);
            let panic = catch_unwind(AssertUnwindSafe(share)).err();
            let panic = panic.ok_or("no panic")?;
            let message = panic.downcast_ref::<&str>();
            assert_eq!(message, Some(&"this message belongs to a test that passes"));
            assert_eq!(threads.into_inner(), 0);
            assert!(done.into_inner() < 10_000);
        }
        Ok(())
    }

    #[test]
    fn test_abandon_reaches_only_the_workers_with_the_switch() {
        let switch = AbandonSwitch::default();
        let with = Workers::all().abandoned_by(&switch);
        let copy = with.clone();
        switch.abandon();
        for workers in [with, copy] {
            assert_eq!(workers.collect(2, |at| at), Err(Abandoned));
        }
        let other = Workers::all().abandoned_by(&AbandonSwitch::default());
        for workers in [Workers::all(), other] {
            assert_eq!(workers.collect(2, |at| at), Ok(vec![0, 1]));
        }
    }
}
