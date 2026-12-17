mod error;
mod ffmpeg;
mod pdf;
mod probe;
mod process;
mod size_check;
mod temp_dir;
mod timestamp;

pub use error::{Error, FfmpegOrigin, Result};
pub use ffmpeg::{ExtractOptions, Extraction, FrameFormat, Frames, extract_frames, resolve_ffmpeg};
pub use pdf::{Outcome, build_pdf, output_path};
pub use size_check::{MAX_FRAMES, MAX_SPAN_SECONDS, RequestSize, estimate_request};

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
