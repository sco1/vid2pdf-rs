mod ffmpeg;
mod pdf;
mod temp_dir;

pub use ffmpeg::{ExtractOptions, FrameFormat, Frames, extract_frames, resolve_ffmpeg};
pub use pdf::{Outcome, build_pdf, output_path};

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
