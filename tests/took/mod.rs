//! How long a frame took, for the tests that no frame waits for slow work. A busy machine makes a
//! frame longer, as it does the slow work itself, so the two are compared, never a frame with a
//! fixed time.

// Each test file that has this module uses a part of it.
#![allow(dead_code)]

use std::fs;
use std::time::{Duration, Instant};

/// How long this thread has worked, without the times it waited; `None` where that is not told.
fn worked() -> Option<Duration> {
    let times = fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    Some(Duration::from_nanos(times.split_whitespace().next()?.parse().ok()?))
}

/// How long something took.
#[derive(Debug, Clone, Copy, Default)]
pub struct Took {
    pub real: Duration,
    /// What this thread worked of it, where that is known.
    pub own: Option<Duration>,
}

impl Took {
    pub fn time_of(work: impl FnOnce()) -> Took {
        let (from, before) = (Instant::now(), worked());
        work();
        let own = before.zip(worked()).map(|(before, after)| after - before);
        Took { real: from.elapsed(), own }
    }

    /// The longer, or the shorter, of each.
    pub fn longer(self, other: Took) -> Took {
        Took { real: self.real.max(other.real), own: self.own.max(other.own) }
    }

    pub fn shorter(self, other: Took) -> Took {
        Took { real: self.real.min(other.real), own: self.own.min(other.own) }
    }

    /// Whether this is a `part`th of `slow` or more, by the thread's own work or by real time.
    pub fn reaches(self, slow: Took, part: u32) -> bool {
        let worked = self.own.zip(slow.own).is_some_and(|(own, slow)| own >= slow / part);
        worked || self.real >= slow.real / part
    }

    /// Whether a frame that took this long read a large picture, or waited for it, when `reading` it
    /// takes that long.
    ///
    /// The thread's own work may be a small part of the reading: a 50th, which is about 15 ms on a
    /// machine with nothing else to do. In a debug build, where a frame is many times slower and the
    /// picture is smaller, a quarter.
    ///
    /// Real time also has the waits, for the reading thread or for other programs: a quarter. In a
    /// debug build it counts only where the own work is not known. A frame can also wait for the
    /// preview's first drawing with a new renderer, and a graphics driver that draws on the processor
    /// needs long for that. It says nothing about reading the picture.
    pub fn holds_up(self, reading: Took) -> bool {
        let part = if cfg!(debug_assertions) { 4 } else { 50 };
        let worked = self.own.zip(reading.own).map(|(own, reading)| own >= reading / part);
        let waited = self.real >= reading.real / 4;
        match worked {
            Some(worked) if cfg!(debug_assertions) => worked,
            Some(worked) => worked || waited,
            None => waited,
        }
    }
}
