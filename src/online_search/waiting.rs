//! Waiting for a service that is busy: how long, how often it is asked, and until when one that has
//! had enough is left alone.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use super::{Http, SearchError};

/// The pauses between the questions of one search, each this many times [`Http::pause`]. With the
/// app's pause of 2 s that is 60 s in all.
const PAUSES: [u32; 10] = [1, 1, 1, 1, 2, 3, 4, 5, 6, 6];
/// After this many pauses another service is tried, if there is one.
const FIRST_PAUSES: usize = 4;
/// The same for a service that is asked beside the busy one, while it has searches to spare.
const SOON: usize = 1;
/// A service with no more searches left than this has none to spare.
const FEW: u32 = 3;
/// How long what a service said of its searches left counts: they are for a day.
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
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

    /// Whether it is time to ask the service at this address beside the busy one: soon, or later
    /// when it has few searches left.
    pub fn is_time_for(&self, address: &str) -> bool {
        let few = self.http.searches_left.are_few(address);
        self.pauses >= if few { FIRST_PAUSES } else { SOON }
    }

    /// Wait for this answer. None when `enough` says so first, or when the search is not wanted any
    /// more.
    pub fn wait_for<T>(
        &self,
        coming: &Coming<T>,
        mut enough: impl FnMut() -> bool,
    ) -> Option<Result<T, SearchError>> {
        loop {
            if let Some(answer) = coming.within(STEP) {
                return Some(answer);
            }
            if enough() || self.is_over(self.pauses > 0) {
                return None;
            }
        }
    }

    /// Whether the search is not wanted any more, so that nothing else is to be asked. `busy` is
    /// whether it is still held up by a busy service.
    pub fn is_over(&self, busy: bool) -> bool {
        !(self.wanted)(busy)
    }

    /// Wait before the busy service is asked again. False when that is no use: it took too long, or
    /// the search is not wanted any more.
    pub fn pause(&mut self) -> bool {
        self.pause_unless(|| false)
    }

    /// The same, but it ends as soon as `enough` says so.
    pub fn pause_unless(&mut self, mut enough: impl FnMut() -> bool) -> bool {
        let Some(times) = PAUSES.get(self.pauses) else { return false };
        self.pauses += 1;
        let mut left = self.http.pause * *times;
        while (self.wanted)(true) {
            if left.is_zero() || enough() {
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

/// An answer that is on its way, asked for on a thread of its own.
pub(super) struct Coming<T>(Receiver<Result<T, SearchError>>);

impl<T: Send + 'static> Coming<T> {
    pub fn of(ask: impl FnOnce() -> Result<T, SearchError> + Send + 'static) -> Coming<T> {
        let (sender, answer) = mpsc::channel();
        std::thread::spawn(move || {
            // Nobody may want it any more.
            let _ = sender.send(ask());
        });
        Coming(answer)
    }
}

impl<T> Coming<T> {
    /// The answer, if it comes within this time. It comes once.
    pub fn within(&self, time: Duration) -> Option<Result<T, SearchError>> {
        match self.0.recv_timeout(time) {
            Ok(answer) => Some(answer),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                Some(Err(SearchError::Broken("Its answer cannot be read.".to_string())))
            }
        }
    }
}

/// How many searches the services said are left today, and when they said so. Copies share it.
#[derive(Debug, Clone, Default)]
pub(super) struct SearchesLeft(Arc<Mutex<HashMap<String, (u32, SystemTime)>>>);

impl SearchesLeft {
    /// The service at this address said how many are left.
    pub fn note(&self, address: &str, left: &str) {
        let Ok(left) = left.trim().parse() else { return };
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert(address.to_string(), (left, SystemTime::now()));
    }

    /// Whether the service at this address has none to spare, as far as is known.
    pub fn are_few(&self, address: &str) -> bool {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(address).is_some_and(|(left, said)| {
            *left <= FEW && said.elapsed().is_ok_and(|since| since < DAY)
        })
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
    fn few_searches_are_left_only_when_the_service_said_so_today() {
        let left = SearchesLeft::default();
        left.note("a", "4");
        left.note("b", "3");
        left.note("c", "some");
        assert_eq!(["a", "b", "c"].map(|one| left.are_few(one)), [false, true, false]);
        left.0.lock().unwrap().insert("b".to_string(), (3, SystemTime::now() - DAY));
        assert!(!left.are_few("b"));
    }

    #[test]
    fn an_answer_that_cannot_come_is_not_waited_for() {
        let coming = Coming::<()>::of(|| panic!("on purpose"));
        let answer = coming.within(Duration::from_secs(60));
        assert!(matches!(answer, Some(Err(SearchError::Broken(_)))));
    }

    #[test]
    fn a_search_that_is_not_wanted_stops_waiting_at_once() {
        let http = Http { pause: Duration::from_secs(3600), ..Http::default() };
        assert!(!Waiting::new(&http, &|_| false).pause());
    }
}
