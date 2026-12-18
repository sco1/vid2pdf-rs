use std::path::PathBuf;

use eframe::egui;
use vid2pdf_core::{Error, format_timestamp, grab_frame};

use crate::{report::ErrorReport, task::Task};

/// Longest side of a preview frame, in pixels; enough for a sharp image on high-DPI displays.
const FRAME_MAX_EDGE: u32 = 960;

/// Result of grabbing a frame: the decoded image, or why it could not be shown.
type GrabResult = Result<egui::ColorImage, ErrorReport>;

/// A frame to show: where to seek, and what to say about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FrameRequest {
    /// Time of the frame, as passed to ffmpeg.
    pub(super) time: String,
    /// Shown below the frame, e.g. `Start frame at 0:01.033`.
    pub(super) caption: String,
}

impl FrameRequest {
    /// The frame at `seconds`, captioned `what` and its time.
    pub(super) fn at(what: &str, seconds: f64) -> Self {
        let time = format_timestamp(seconds);
        let caption = format!("{what} {time}");
        Self { time, caption }
    }
}

/// A frame grab running on a worker thread.
pub(super) struct Grab {
    pub(super) request: FrameRequest,
    task: Task<GrabResult>,
}

impl Grab {
    /// Grab the frame `request` asks for from `source`, repainting `ctx` once it is ready.
    pub(super) fn start(
        ctx: &egui::Context,
        ffmpeg: PathBuf,
        source: PathBuf,
        request: FrameRequest,
    ) -> Self {
        let time = request.time.clone();
        let task = Task::spawn(ctx, move || {
            grab_frame(&ffmpeg, &source, &time, FRAME_MAX_EDGE)
                .map_err(describe_error)
                .and_then(|png| decode_png(&png))
        });
        Self { request, task }
    }

    /// The decoded frame, or why it could not be shown, once the grab has finished.
    pub(super) fn poll(&self) -> Option<GrabResult> {
        let result = self.task.poll()?;
        Some(result.unwrap_or_else(|_panicked| {
            Err(ErrorReport::new("The preview frame could not be read"))
        }))
    }
}

/// Why a grab failed, with ffmpeg's errors as the details.
fn describe_error(err: Error) -> ErrorReport {
    match err {
        Error::NoFramesExtracted { .. } => ErrorReport {
            message: "No frame at this time".to_owned(),
            details: err.ffmpeg_stderr().map(str::to_owned),
        },
        err => err.into(),
    }
}

/// Decode a PNG frame into an image egui can show.
fn decode_png(png: &[u8]) -> GrabResult {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .map_err(|err| ErrorReport {
            message: "The preview frame could not be decoded".to_owned(),
            details: Some(err.to_string()),
        })?
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        size,
        image.as_raw(),
    ))
}

#[cfg(test)]
#[path = "grab_tests.rs"]
mod tests;
