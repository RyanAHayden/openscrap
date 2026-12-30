//! Waiting for a service that is busy: how long, how often it is asked, and until when one that has
//! had enough is left alone.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use super::{Http, SearchError};

/// The pauses between the questions of one search, each this many times [`Http::pause`]. With the
/// app's pause of 2 s that is 60 s in all.
const PAUSES: [u32; 10] = [1, 1, 1, 1, 2, 3, 4, 5, 6, 6];
/// After this many pauses another service is tried, if there is one.
const FIRST_PAUSES: usize = 4;
/// A service that wants to be left alone for longer than this is not worth waiting for.
const LONG: Duration = Duration::from_secs(60);
/// How soon a search that is not wanted any more stops waiting.
const STEP: Duration = Duration::from_millis(50);

/// The waiting of one search, over all that it asks.
pub(super) struct Waiting<'a> {
    http: &'a Http,
    /// Is told whether the search waits for a busy service, and says whether it is still wanted.
    wanted: &'a dyn Fn(bool) -> bool,
    pauses: usize,
    /// Whether less was found than there may be, as a service failed on the way.
    pub cut_short: bool,
}

impl<'a> Waiting<'a> {
    pub fn new(http: &'a Http, wanted: &'a dyn Fn(bool) -> bool) -> Waiting<'a> {
        Waiting { http, wanted, pauses: 0, cut_short: false }
    }

    /// One that asks once and does not wait.
    pub fn none(http: &'a Http, wanted: &'a dyn Fn(bool) -> bool) -> Waiting<'a> {
        Waiting { pauses: PAUSES.len(), ..Waiting::new(http, wanted) }
    }

    /// Whether it is time to try another service.
    pub fn is_long(&self) -> bool {
        self.pauses >= FIRST_PAUSES
    }

    /// Whether the search is not wanted any more, so that nothing else is to be asked. `busy` is
    /// whether it is still held up by a busy service.
    pub fn is_over(&self, busy: bool) -> bool {
        !(self.wanted)(busy)
    }

    /// Wait before the busy service is asked again. False when that is no use: it took too long, or
    /// the search is not wanted any more.
    pub fn pause(&mut self) -> bool {
        let Some(times) = PAUSES.get(self.pauses) else { return false };
        self.pauses += 1;
        let mut left = self.http.pause * *times;
        while (self.wanted)(true) {
            if left.is_zero() {
                return true;
            }
            let step = left.min(STEP);
            std::thread::sleep(step);
            left -= step;
        }
        false
    }

    /// Ask the service at this address again while it is busy.
    pub fn ask<T>(
        &mut self,
        address: &str,
        ask: impl Fn() -> Result<T, SearchError>,
    ) -> Result<T, SearchError> {
        self.ask_until(PAUSES.len(), address, ask)
    }

    /// The same, but only until it is time to try another service.
    pub fn ask_briefly<T>(
        &mut self,
        address: &str,
        ask: impl Fn() -> Result<T, SearchError>,
    ) -> Result<T, SearchError> {
        self.ask_until(FIRST_PAUSES, address, ask)
    }

    /// Ask again while the service is busy and the search has made fewer than `most` pauses.
    fn ask_until<T>(
        &mut self,
        most: usize,
        address: &str,
        ask: impl Fn() -> Result<T, SearchError>,
    ) -> Result<T, SearchError> {
        loop {
            let answer = ask();
            let busy = matches!(answer, Err(SearchError::Busy));
            let enough = self.pauses >= most || self.http.refusals.holds(address);
            if !busy || enough || !self.pause() {
                return answer;
            }
        }
    }
}

/// The services that take no more questions for a long time, and until when. Copies share it.
#[derive(Debug, Clone, Default)]
pub(super) struct Refusals(Arc<Mutex<HashMap<String, SystemTime>>>);

impl Refusals {
    /// The service at this address said how many seconds it is to be left alone.
    pub fn note(&self, address: &str, retry_after: &str) {
        let Ok(seconds) = retry_after.trim().parse() else { return };
        let long = Duration::from_secs(seconds);
        if long > LONG
            && let Some(until) = SystemTime::now().checked_add(long)
        {
            let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            all.insert(address.to_string(), until);
        }
    }

    /// Whether the service at this address is still to be left alone.
    pub fn holds(&self, address: &str) -> bool {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(address).is_some_and(|until| SystemTime::now() < *until)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_waits_a_minute_in_all() {
        let pause = Http::default().pause;
        assert_eq!(PAUSES.iter().map(|times| pause * *times).sum::<Duration>().as_secs(), 60);
    }

    #[test]
    fn only_a_long_refusal_is_kept_and_only_until_it_is_over() {
        let refusals = Refusals::default();
        refusals.note("a", "60");
        refusals.note("b", "49509");
        refusals.note("c", "soon");
        refusals.note("d", &u64::MAX.to_string());
        assert_eq!(
            ["a", "b", "c", "d"].map(|one| refusals.holds(one)),
            [false, true, false, false]
        );
        let over = SystemTime::now() - Duration::from_secs(1);
        refusals.0.lock().unwrap().insert("b".to_string(), over);
        assert!(!refusals.holds("b"));
    }

    #[test]
    fn a_search_that_is_not_wanted_stops_waiting_at_once() {
        let http = Http { pause: Duration::from_secs(3600), ..Http::default() };
        assert!(!Waiting::new(&http, &|_| false).pause());
    }
}
