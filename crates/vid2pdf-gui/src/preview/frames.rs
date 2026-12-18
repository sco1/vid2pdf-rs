use eframe::egui;
use vid2pdf_core::{format_timestamp, parse_timestamp};

/// Fraction of a frame by which a time may miss a frame's exact time and still count as that
/// frame's time, allowing for floating point error.
const FRAME_TOLERANCE: f64 = 1e-6;

/// Round `seconds` down to the millisecond, matching the time a Start or End field would hold.
///
/// Times at or past `duration` become exactly `duration`, so an End handle at the end of the video
/// matches a blank End field.
pub(super) fn snap(seconds: f64, duration: f64) -> f64 {
    if seconds >= duration {
        return duration;
    }
    parse_timestamp(&format_timestamp(seconds)).unwrap_or(0.0)
}

/// Time of the last frame, in seconds: one frame before the end, or the end if the rate is unknown.
///
/// Seeking to the end itself finds no frame.
pub(super) fn last_frame_time(duration: f64, fps: Option<f64>) -> f64 {
    let frame = fps.map_or(0.0, |fps| 1.0 / fps);
    (duration - frame).max(0.0)
}

/// Index of the first frame at or after `seconds`, as ffmpeg picks it when seeking there.
///
/// Assumes frames every `1 / fps` seconds from zero.
fn frame_index(seconds: f64, fps: f64) -> f64 {
    (seconds * fps - FRAME_TOLERANCE).ceil().max(0.0)
}

/// Move `seconds` by `frames` frames, returning the time of the frame landed on.
///
/// Steps are counted from the frame ffmpeg would seek to, so each step changes the frame shown or
/// extracted by exactly one. This holds even when `seconds` falls between frames, e.g. a typed
/// time, or a frame time rounded down to the millisecond. Negative `frames` step backwards,
/// stopping at zero.
pub(super) fn step_frames(seconds: f64, fps: f64, frames: i64) -> f64 {
    ((frame_index(seconds, fps) + frames as f64) / fps).max(0.0)
}

/// Return the time of the last frame extracted between `start` and `end`.
///
/// Extraction begins with the first frame at or after `start` and stops before the first frame at
/// or after `end`, so this is the frame just before that one. If no frame falls between them, the
/// time of the first extracted frame is returned instead.
pub(super) fn last_included_time(start: f64, end: f64, fps: f64) -> f64 {
    let first = frame_index(start, fps);
    let last = (frame_index(end, fps) - 1.0).max(first);
    last / fps
}

/// The largest size with the aspect ratio of `image` that fits within `area`.
pub(super) fn fit_size(image: egui::Vec2, area: egui::Vec2) -> egui::Vec2 {
    if image.x <= 0.0 || image.y <= 0.0 {
        return egui::Vec2::ZERO;
    }
    image * (area.x / image.x).min(area.y / image.y)
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
