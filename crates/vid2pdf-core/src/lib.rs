//! Convert a video into a PDF series of stills.
//!
//! The conversion process utilizes ffmpeg, located by [`resolve_ffmpeg`], in three steps:
//!
//! 1. [`estimate_request`] attempts to size the requested range, so a large request can be
//!    confirmed first
//!     * Estimation is performed by ffprobe, which should be shipped alongside ffmpeg
//! 2. [`extract_frames`] writes the frames to a temporary directory beside the source video
//! 3. [`build_pdf`] places each frame on its own A4 landscape page and writes the PDF
//!
//! Extraction and PDF building block until done but have the ability to be stopped early when a
//! shared cancel flag is set. Progress reporting is supported via a callback, allowing the caller
//! to provide feedback to the user, such as a progress bar or spinner.
//!
//! The [`grab_frame`] helper extracts the single frame at a given timestamp, to assist with live
//! preview functionality for a GUI section.
//!
//! On Windows, ffmpeg and ffprobe are started without a console window when the calling process
//! has none.
//!
//! # Examples
//! ```no_run
//! use std::path::Path;
//!
//! use vid2pdf_core::{
//!     ExtractOptions, Extraction, build_pdf, estimate_request, extract_frames, output_path,
//!     resolve_ffmpeg,
//! };
//!
//! let source = Path::new("clip.mp4");
//! let ffmpeg = resolve_ffmpeg(None)?;
//! let opts = ExtractOptions::default();
//!
//! let size = estimate_request(&ffmpeg, source, &opts);
//! if size.needs_confirmation() {
//!     println!("This will extract {size}");
//! }
//!
//! if let Extraction::Complete(frames) = extract_frames(&ffmpeg, source, &opts, None, None)? {
//!     build_pdf(&frames, &output_path(source, None)?, None, None)?;
//!     frames.close()?;
//! }
//! # Ok::<(), vid2pdf_core::Error>(())
//! ```

mod cancel;
mod error;
mod ffmpeg;
mod pdf;
mod preview;
mod probe;
mod process;
mod size_check;
mod temp_dir;
mod timestamp;

pub use error::{Error, FfmpegOrigin, Result};
pub use ffmpeg::{ExtractOptions, Extraction, FrameFormat, Frames, extract_frames, resolve_ffmpeg};
pub use pdf::{Outcome, build_pdf, output_path};
pub use preview::grab_frame;
pub use probe::{VideoInfo, probe_video};
pub use size_check::{MAX_FRAMES, MAX_SPAN_SECONDS, RequestSize, estimate_request};
pub use timestamp::{format_duration, format_timestamp, parse_timestamp};

/// Library version declared in `Cargo.toml`.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod test_util;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
