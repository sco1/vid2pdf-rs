use std::{fmt, path::Path};

use crate::{
    ffmpeg::ExtractOptions,
    probe::{VideoInfo, probe_video},
    timestamp::parse_timestamp,
};

/// Estimated frame count above which a request needs confirmation.
pub const MAX_FRAMES: u64 = 3600;

/// Requested span, in seconds, above which a request needs confirmation when the frame rate is
/// unknown.
///
/// Equivalent to [`MAX_FRAMES`] at 30 frames per second.
pub const MAX_SPAN_SECONDS: f64 = 120.0;

/// Estimated size of an extraction request.
///
/// Its [`Display`](fmt::Display) output describes the request for use in a confirmation prompt,
/// e.g. `~5400 frames (3:00 at 30 fps)`, `a 3:00 span` when the frame rate is unknown, or `an
/// unknown number of frames` when the span is unknown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RequestSize {
    /// Length of the requested span in seconds, if it could be determined.
    pub span_seconds: Option<f64>,
    /// Average frame rate of the source video, if known.
    pub fps: Option<f64>,
}

impl RequestSize {
    /// Size a request from video properties that have already been probed.
    ///
    /// The requested span runs from the start time (default `0`) to the end time, or to the
    /// video's duration if no end time is given; an end time past the duration is capped to it.
    /// The span is unknown if a time cannot be parsed by [`parse_timestamp`], or if there is no end
    /// time and the duration is unknown.
    ///
    /// Unlike [`estimate_request`], this does not run ffprobe, so it suits recomputing the size as
    /// the requested times change, from a [`VideoInfo`] probed once with [`probe_video`].
    ///
    /// [`probe_video`]: crate::probe_video
    ///
    /// # Examples
    /// ```no_run
    /// use std::path::Path;
    ///
    /// use vid2pdf_core::{ExtractOptions, RequestSize, probe_video, resolve_ffmpeg};
    ///
    /// let ffmpeg = resolve_ffmpeg(None)?;
    /// let info = probe_video(&ffmpeg, Path::new("clip.mp4"));
    ///
    /// for end in ["0:30", "5:00"] {
    ///     let opts = ExtractOptions { end: Some(end.into()), ..Default::default() };
    ///     println!("Up to {end}: {}", RequestSize::new(&opts, info));
    /// }
    /// # Ok::<(), vid2pdf_core::Error>(())
    /// ```
    pub fn new(opts: &ExtractOptions, info: Option<VideoInfo>) -> Self {
        let duration = info.and_then(|i| i.duration);
        Self {
            span_seconds: requested_span(opts.start.as_deref(), opts.end.as_deref(), duration),
            fps: info.and_then(|i| i.fps),
        }
    }

    /// Estimated number of frames the request will extract, if the span and frame rate are known.
    pub fn estimated_frames(&self) -> Option<u64> {
        Some((self.span_seconds? * self.fps?).round() as u64)
    }

    /// Whether the request is large enough that it should be confirmed before extracting.
    ///
    /// * If the frame rate is known, when the estimated frame count exceeds [`MAX_FRAMES`].
    /// * Otherwise, when the span exceeds [`MAX_SPAN_SECONDS`].
    /// * If the span is unknown, never.
    pub fn needs_confirmation(&self) -> bool {
        match (self.span_seconds, self.fps) {
            (Some(span), Some(fps)) => span * fps > MAX_FRAMES as f64,
            (Some(span), None) => span > MAX_SPAN_SECONDS,
            (None, _) => false,
        }
    }
}

impl fmt::Display for RequestSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.span_seconds, self.fps) {
            (Some(span), Some(fps)) => write!(
                f,
                "~{} frames ({} at {} fps)",
                (span * fps).round() as u64,
                format_clock(span),
                format_fps(fps)
            ),
            (Some(span), None) => write!(f, "a {} span", format_clock(span)),
            (None, _) => write!(f, "an unknown number of frames"),
        }
    }
}

/// Estimate the size of extracting `source` with `opts`.
///
/// The source is probed with ffprobe, which should be located alongside `ffmpeg_exe`, for its
/// duration and frame rate, and sized as described for [`RequestSize::new`]. Without ffprobe, the
/// frame rate is unknown, as is the span if there is no end time.
///
/// To size several requests for the same video, probe it once with
/// [`probe_video`](crate::probe_video) and use [`RequestSize::new`] instead.
///
/// # Examples
/// ```no_run
/// use std::path::Path;
///
/// use vid2pdf_core::{ExtractOptions, FrameFormat, estimate_request, resolve_ffmpeg};
///
/// let ffmpeg = resolve_ffmpeg(None)?;
/// let opts = ExtractOptions { start: None, end: Some("2:30".into()), format: FrameFormat::Jpeg };
///
/// let size = estimate_request(&ffmpeg, Path::new("clip.mp4"), &opts);
/// if size.needs_confirmation() {
///     println!("This will extract {size}");
/// }
/// # Ok::<(), vid2pdf_core::Error>(())
/// ```
pub fn estimate_request(ffmpeg_exe: &Path, source: &Path, opts: &ExtractOptions) -> RequestSize {
    RequestSize::new(opts, probe_video(ffmpeg_exe, source))
}

/// Length of the requested span in seconds, or `None` if it cannot be determined.
fn requested_span(start: Option<&str>, end: Option<&str>, duration: Option<f64>) -> Option<f64> {
    let start = match start {
        Some(text) => parse_timestamp(text)?,
        None => 0.0,
    };
    let end = match end {
        Some(text) => parse_timestamp(text)?,
        None => duration?,
    };
    let end = duration.map_or(end, |d| end.min(d));

    Some((end - start).max(0.0))
}

/// Format seconds as `M:SS`, or `H:MM:SS` from one hour, rounding to the nearest second.
fn format_clock(seconds: f64) -> String {
    let total = seconds.round() as u64;
    let (hours, minutes, seconds) = (total / 3600, (total / 60) % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Format a frame rate without decimals when it is whole, e.g. `30`, otherwise as `29.97`.
fn format_fps(fps: f64) -> String {
    if (fps - fps.round()).abs() < 0.005 {
        format!("{fps:.0}")
    } else {
        format!("{fps:.2}")
    }
}

#[cfg(test)]
#[path = "size_check_tests.rs"]
mod tests;
