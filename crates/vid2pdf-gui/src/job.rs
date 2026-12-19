use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, TryRecvError},
    },
    thread::{self, JoinHandle},
};

use eframe::egui;
use vid2pdf_core::{ExtractOptions, Extraction, Outcome, RequestSize, build_pdf, extract_frames};

use crate::report::ErrorReport;

/// Everything needed to run one conversion.
#[derive(Debug, Clone)]
pub struct JobRequest {
    /// Working ffmpeg executable.
    pub ffmpeg: PathBuf,
    /// Source video.
    pub source: PathBuf,
    /// PDF to write.
    pub out_file: PathBuf,
    /// What to extract.
    pub options: ExtractOptions,
    /// Estimated size, for the confirmation prompt and the extraction progress bar.
    pub size: RequestSize,
}

/// Conversion pipeline progress status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    /// ffmpeg is starting; no frames reported yet.
    Starting,
    /// ffmpeg has extracted this many frames.
    Extracting { frames: u64 },
    /// `done` of `total` pages added; the PDF is written once `done == total`.
    Building { done: usize, total: usize },
}

/// Conversion pipeline result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobResult {
    /// The PDF was written; `cleanup_error` is set if the temporary frames could not be removed.
    Written {
        out_file: PathBuf,
        cleanup_error: Option<String>,
    },
    /// The user cancelled the conversion; nothing was written.
    Cancelled,
    /// The conversion failed; nothing was written.
    Failed(ErrorReport),
}

/// A message from the worker thread.
enum Message {
    Progress(Progress),
    Finished(JobResult),
}

/// A conversion running on a worker thread.
pub struct Job {
    cancel: Arc<AtomicBool>,
    receiver: Receiver<Message>,
    handle: Option<JoinHandle<()>>,
    progress: Progress,
    estimated_frames: Option<u64>,
}

impl Job {
    /// Start converting on a new thread; `ctx` is asked to repaint whenever there is news.
    pub fn start(request: JobRequest, ctx: egui::Context) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::channel();
        let estimated_frames = request.size.estimated_frames();

        let worker_cancel = Arc::clone(&cancel);
        let handle = thread::spawn(move || {
            let send = |message| {
                // The receiver is only dropped once the job is finished with, so ignore failures
                let _ = sender.send(message);
                ctx.request_repaint();
            };
            let result = run(&request, &worker_cancel, &|p| send(Message::Progress(p)));
            send(Message::Finished(result));
        });

        Self {
            cancel,
            receiver,
            handle: Some(handle),
            progress: Progress::Starting,
            estimated_frames,
        }
    }

    /// Ask the conversion to stop; it finishes as [`JobResult::Cancelled`] shortly after.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// Whether cancellation has been requested.
    pub fn is_cancelling(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    /// Latest progress reported by the worker.
    pub fn progress(&self) -> Progress {
        self.progress
    }

    /// Expected number of extracted frames, if known.
    pub fn estimated_frames(&self) -> Option<u64> {
        self.estimated_frames
    }

    /// Apply the worker's pending updates, returning its result once it has finished.
    pub fn poll(&mut self) -> Option<JobResult> {
        loop {
            match self.receiver.try_recv() {
                Ok(Message::Progress(progress)) => self.progress = progress,
                Ok(Message::Finished(result)) => {
                    self.join();
                    return Some(result);
                }
                Err(TryRecvError::Empty) => return None,
                // The worker panicked before reporting a result
                Err(TryRecvError::Disconnected) => {
                    self.join();
                    return Some(JobResult::Failed(ErrorReport::new(
                        "the conversion stopped unexpectedly",
                    )));
                }
            }
        }
    }

    /// Cancel the conversion and wait for the worker to stop and clean up.
    pub fn cancel_and_wait(mut self) {
        self.cancel();
        self.join();
    }

    /// Wait for the worker thread to exit.
    fn join(&mut self) {
        if let Some(handle) = self.handle.take() {
            // A panic has already been reported as a failure, or the job is being abandoned
            let _ = handle.join();
        }
    }
}

/// Extract frames and build the PDF, reporting progress through `report`.
fn run(request: &JobRequest, cancel: &AtomicBool, report: &dyn Fn(Progress)) -> JobResult {
    let mut on_frames = |frames| report(Progress::Extracting { frames });
    let extraction = extract_frames(
        &request.ffmpeg,
        &request.source,
        &request.options,
        Some(cancel),
        Some(&mut on_frames),
    );
    let frames = match extraction {
        Ok(Extraction::Complete(frames)) => frames,
        Ok(Extraction::Cancelled) => return JobResult::Cancelled,
        Err(err) => return JobResult::Failed(err.into()),
    };

    let mut on_pages = |done, total| report(Progress::Building { done, total });
    let outcome = build_pdf(
        &frames,
        &request.out_file,
        Some(cancel),
        Some(&mut on_pages),
    );
    let cleanup = frames.close();

    match outcome {
        Ok(Outcome::Written) => JobResult::Written {
            out_file: request.out_file.clone(),
            cleanup_error: cleanup.err().map(|err| ErrorReport::from(err).message),
        },
        Ok(Outcome::Cancelled) => JobResult::Cancelled,
        Err(err) => JobResult::Failed(err.into()),
    }
}

#[cfg(test)]
#[path = "job_tests.rs"]
mod tests;
