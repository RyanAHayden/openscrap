//! Whose turn it is on the graphics card. wgpu cannot set the App window up on the card (its size, say)
//! when another thread hands the card work at that very moment. So that others wait while the window
//! has the card alone. See `research/gui-stack.md` (Setting the window up again).

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

struct Turns {
    /// How many are handing the card work now.
    drawing: usize,
    /// The window has the card alone until then, at the longest.
    alone_until: Option<Instant>,
}

static TURNS: Mutex<Turns> = Mutex::new(Turns { drawing: 0, alone_until: None });
static CHANGED: Condvar = Condvar::new();

fn turns() -> MutexGuard<'static, Turns> {
    TURNS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Work is handed to the card as long as this lives.
pub(super) struct Turn(());

impl Turn {
    /// Waits while the window has the card alone.
    pub(super) fn wait() -> Turn {
        let mut turns = turns();
        while let Some(until) = turns.alone_until {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            turns = CHANGED.wait_timeout(turns, left).unwrap_or_else(PoisonError::into_inner).0;
        }
        turns.drawing += 1;
        Turn(())
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        turns().drawing -= 1;
        CHANGED.notify_all();
    }
}

/// Let the window have the card alone until [`share_card`], for this long at most. Waits for those
/// who are handing it work now, no longer than that either.
pub(crate) fn have_card_alone(longest: Duration) {
    let until = Instant::now() + longest;
    let mut turns = turns();
    turns.alone_until = Some(until);
    while turns.drawing > 0 {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        turns = CHANGED.wait_timeout(turns, left).unwrap_or_else(PoisonError::into_inner).0;
    }
}

/// The others go on.
pub(crate) fn share_card() {
    if turns().alone_until.take().is_some() {
        CHANGED.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use vello::Scene;
    use vello::kurbo::{Affine, Rect};
    use vello::peniko::{Color, Fill};
    use vello::wgpu::{PollStatus, PollType};

    use super::super::Gpu;
    use super::*;

    /// There is one card for the whole program, so for one test at a time.
    static ONE: Mutex<()> = Mutex::new(());

    /// wgpu sets a window up only when, after it waited for the card, there is no work on it: else
    /// another thread handed it some meanwhile, and that is an error. A wait asks the same.
    #[test]
    fn no_other_thread_hands_the_card_work_while_the_window_has_it_alone() {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        let mut gpu = match Gpu::headless() {
            Ok(gpu) => gpu,
            Err(e) if std::env::var_os("OPENSCRAP_REQUIRE_GPU").is_none() => {
                return eprintln!("skipped: {e} (set OPENSCRAP_REQUIRE_GPU=1 to fail)");
            }
            Err(e) => panic!("{e}"),
        };
        let device = gpu.device.clone();
        let end = AtomicBool::new(false);
        let mut busy = [0, 0];
        std::thread::scope(|threads| {
            threads.spawn(|| {
                let texture = gpu.texture(64, 64);
                let mut scene = Scene::new();
                let all = Rect::new(0.0, 0.0, 64.0, 64.0);
                scene.fill(Fill::NonZero, Affine::IDENTITY, Color::BLACK, None, &all);
                while !end.load(Ordering::SeqCst) {
                    gpu.render(&scene, &texture).unwrap();
                }
            });
            for round in 0..400 {
                let alone = round % 2;
                if alone == 1 {
                    have_card_alone(Duration::from_secs(60));
                }
                let idle = device.poll(PollType::wait_indefinitely());
                busy[alone] += usize::from(!matches!(idle, Ok(PollStatus::QueueEmpty)));
                share_card();
                std::thread::sleep(Duration::from_millis(1));
            }
            end.store(true, Ordering::SeqCst);
        });
        println!("not idle after a wait: {} of 200, alone {} of 200", busy[0], busy[1]);
        assert_eq!(busy[1], 0);
    }

    #[test]
    fn others_do_not_wait_for_ever_for_a_window_that_is_not_drawn_again() {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        have_card_alone(Duration::from_millis(50));
        let began = Instant::now();
        drop(Turn::wait());
        assert!(began.elapsed() < Duration::from_secs(30));
    }
}
