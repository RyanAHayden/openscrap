//! How long each step of drawing a page takes, for the speed measurements (`tests/speed.rs`,
//! `research/performance.md`). Each thread keeps its own times. A step inside another one counts
//! only for itself, so the times add up to the whole.

use std::cell::RefCell;
use std::time::{Duration, Instant};

/// A step of drawing a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The page's scene is put together: its papers, pictures and texts.
    Scene,
    /// Picture and mask files are read and shrunk to the size they are kept at.
    Read,
    /// Shadows are worked out.
    Shadows,
    /// It is worked out whether all pictures fit on the graphics card, and copies are made that do.
    Fit,
    /// The graphics card is given its work, and waited for where the picture is read back.
    Card,
}

impl Step {
    /// Every step, in the order of [`Step`].
    pub const ALL: [Step; 5] = [Step::Scene, Step::Read, Step::Shadows, Step::Fit, Step::Card];
}

/// The time each step took.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StepTimes([Duration; Step::ALL.len()]);

impl StepTimes {
    /// How long this step took.
    pub fn of(&self, step: Step) -> Duration {
        self.0[step as usize]
    }

    /// How long all steps took together.
    pub fn total(&self) -> Duration {
        self.0.iter().sum()
    }

    /// These times and others together.
    pub fn plus(&self, other: &StepTimes) -> StepTimes {
        StepTimes(std::array::from_fn(|step| self.0[step] + other.0[step]))
    }
}

#[derive(Default)]
struct Clock {
    times: StepTimes,
    /// The step going on, and since when.
    now: Option<(Step, Instant)>,
}

impl Clock {
    /// Go over to this step, or to none. Gives back the one that was going on.
    fn turn_to(&mut self, step: Option<Step>) -> Option<Step> {
        let at = Instant::now();
        let before = std::mem::replace(&mut self.now, step.map(|step| (step, at)));
        before.map(|(step, since)| {
            self.times.0[step as usize] += at - since;
            step
        })
    }
}

thread_local! {
    static CLOCK: RefCell<Clock> = RefCell::new(Clock::default());
}

/// Do this as part of a step.
pub(super) fn during<T>(step: Step, work: impl FnOnce() -> T) -> T {
    let before = CLOCK.with(|clock| clock.borrow_mut().turn_to(Some(step)));
    let done = work();
    CLOCK.with(|clock| clock.borrow_mut().turn_to(before));
    done
}

/// How long each step took on this thread since this was last asked.
pub fn take_step_times() -> StepTimes {
    CLOCK.with(|clock| std::mem::take(&mut clock.borrow_mut().times))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_inside_another_counts_only_for_itself() {
        const LONG: Duration = Duration::from_millis(40);
        take_step_times();
        let began = Instant::now();
        during(Step::Scene, || during(Step::Read, || std::thread::sleep(LONG)));
        let all = began.elapsed();
        let times = take_step_times();
        assert!(times.of(Step::Read) >= LONG);
        assert_eq!(times.total(), times.of(Step::Scene) + times.of(Step::Read));
        assert!(times.total() <= all);
        assert_eq!(take_step_times(), StepTimes::default());
    }
}
