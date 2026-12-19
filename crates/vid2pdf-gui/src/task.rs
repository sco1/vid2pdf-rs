use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use eframe::egui;

/// The worker thread of a [`Task`] ended without a result, i.e. it panicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Panicked;

/// Work running on a worker thread, whose single result is picked up by polling on redraw.
pub struct Task<T> {
    receiver: Receiver<T>,
}

impl<T: Send + 'static> Task<T> {
    /// Run `work` on a new thread, repainting `ctx` once its result is ready.
    ///
    /// Dropping the task abandons the work: it runs to the end, but its result is discarded.
    pub fn spawn(ctx: &egui::Context, work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        let ctx = ctx.clone();
        thread::spawn(move || {
            // Sending fails only if the task was dropped; discard the result in this case
            let _ = sender.send(work());
            ctx.request_repaint();
        });
        Self { receiver }
    }
}

impl<T> Task<T> {
    /// The result, once the work has finished; `None` while it is still running.
    ///
    /// The result is returned once; drop the task after taking it.
    pub fn poll(&self) -> Option<Result<T, Panicked>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(Ok(result)),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(Panicked)),
        }
    }

    /// A task finished by sending on the returned sender, for tests that need no worker thread.
    #[cfg(test)]
    pub fn pending() -> (Self, mpsc::Sender<T>) {
        let (sender, receiver) = mpsc::channel();
        (Self { receiver }, sender)
    }
}

#[cfg(test)]
#[path = "task_tests.rs"]
mod tests;
