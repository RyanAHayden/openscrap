//! Publishing: the scrapbook's pages made into files for others to look at.
//!
//! [`images`] makes picture files, [`pdf`] one PDF file and [`html`] web pages; [`print`]
//! lays them out on paper. The work is done away from the window, on a thread of its own, which
//! tells how far it is and is told to stop through a [`Progress`].

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub mod html;
pub mod images;
pub mod pdf;
pub mod print;

/// How far the work is, and whether it is to stop. Its copies are the same one.
#[derive(Debug, Clone, Default)]
pub struct Progress(Arc<State>);

#[derive(Debug, Default)]
struct State {
    /// The share done, as the bits of an `f32`.
    done: AtomicU32,
    stopped: AtomicBool,
}

/// Why the work was not finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishError {
    /// It was told to stop.
    Stopped,
    /// It could not be done, for this reason.
    Failed(String),
}

impl From<String> for PublishError {
    fn from(why: String) -> PublishError {
        PublishError::Failed(why)
    }
}

impl Progress {
    /// The share done, 0 to 1.
    pub fn done(&self) -> f32 {
        f32::from_bits(self.0.done.load(Ordering::Relaxed))
    }

    /// Tell the work to stop. It does at its next step.
    pub fn stop(&self) {
        self.0.stopped.store(true, Ordering::Relaxed);
    }

    /// Whether it was told to stop.
    pub fn stopped(&self) -> bool {
        self.0.stopped.load(Ordering::Relaxed)
    }

    /// The part of the work that is number `index` of `count`.
    pub fn part(&self, index: usize, count: usize) -> Part<'_> {
        Part { progress: self, from: index as f32, count: count.max(1) as f32 }
    }
}

/// One of the equal parts of the work, such as a page.
#[derive(Debug, Clone, Copy)]
pub struct Part<'a> {
    progress: &'a Progress,
    from: f32,
    count: f32,
}

impl Part<'_> {
    /// This share of the part is done, 0 to 1. An error when the work is to stop.
    pub fn at(&self, share: f32) -> Result<(), PublishError> {
        let done = (self.from + share) / self.count;
        self.progress.0.done.store(done.to_bits(), Ordering::Relaxed);
        if self.progress.stopped() { Err(PublishError::Stopped) } else { Ok(()) }
    }
}
