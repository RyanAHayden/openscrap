//! A piece of work done on a thread of its own, so that the window never waits for it.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// Work that is being done. Copies share it. When all are gone, what it gives is dropped.
pub(in crate::app) struct Job<T>(Arc<Mutex<Option<Result<T, String>>>>);

impl<T> Clone for Job<T> {
    fn clone(&self) -> Job<T> {
        Job(self.0.clone())
    }
}

impl<T> PartialEq for Job<T> {
    fn eq(&self, other: &Job<T>) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> std::fmt::Debug for Job<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Job")
    }
}

impl<T: Send + 'static> Job<T> {
    /// Do this work. The window is drawn again once it is done.
    pub fn start(
        ctx: &egui::Context,
        work: impl FnOnce() -> Result<T, String> + Send + 'static,
    ) -> Job<T> {
        let job = Job(Arc::new(Mutex::new(None)));
        let (done, ctx) = (Arc::downgrade(&job.0), ctx.clone());
        std::thread::spawn(move || {
            // Work that breaks must not leave the window waiting.
            let made = catch_unwind(AssertUnwindSafe(work));
            let made = made.unwrap_or_else(|_| Err("The picture is too much for it.".to_string()));
            if let Some(done) = done.upgrade() {
                *lock(&done) = Some(made);
                ctx.request_repaint();
            }
        });
        job
    }

    /// What the work gave, or why it failed; `None` while it is not done. It is given once.
    pub fn take(&self) -> Option<Result<T, String>> {
        lock(&self.0).take()
    }
}

fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}
