mod ffmpeg;
mod pdf;
mod probe;
mod size_check;
mod temp_dir;
mod timestamp;

pub use ffmpeg::{ExtractOptions, FrameFormat, Frames, extract_frames, resolve_ffmpeg};
pub use pdf::{Outcome, build_pdf, output_path};
pub use size_check::{LargeRequest, SizeCheck, check_request};

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
