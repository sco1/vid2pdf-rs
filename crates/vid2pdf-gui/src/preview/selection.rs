use vid2pdf_core::{format_timestamp, parse_timestamp};

use super::frames::snap;

/// Closest the start and end may come when the frame rate is unknown, in seconds.
const MIN_SEPARATION_UNKNOWN_RATE: f64 = 0.001;

/// One end of the extraction span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Handle {
    Start,
    End,
}

impl Handle {
    /// Display name, as used for the Start and End fields.
    pub(super) fn name(self) -> &'static str {
        match self {
            Handle::Start => "Start",
            Handle::End => "End",
        }
    }
}

/// The extraction span shown on the range slider, kept in step with the Start and End fields.
///
/// Times are stored as their fields write them, rounded down to the millisecond, so a time read
/// back from its field compares equal to the stored one. A blank field is the start or end of the
/// video.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Selection {
    /// Length of the video, in seconds; the end of the slider.
    pub(super) duration: f64,
    /// Closest the start and end may come, in seconds.
    pub(super) separation: f64,
    pub(super) start: f64,
    pub(super) end: f64,
}

impl Selection {
    /// The whole of a video `duration` seconds long, with `fps` setting the closest the ends may
    /// come: one frame, if the rate is known.
    pub(super) fn new(duration: f64, fps: Option<f64>) -> Self {
        let separation = fps.map_or(MIN_SEPARATION_UNKNOWN_RATE, |fps| 1.0 / fps);
        Self {
            duration,
            separation: separation.min(duration),
            start: 0.0,
            end: duration,
        }
    }

    /// The time of `handle`, in seconds.
    pub(super) fn get(&self, handle: Handle) -> f64 {
        match handle {
            Handle::Start => self.start,
            Handle::End => self.end,
        }
    }

    /// Move `handle` to `seconds`, kept within the video and on its side of the other handle.
    pub(super) fn set(&mut self, handle: Handle, seconds: f64) {
        match handle {
            Handle::Start => {
                let latest = (self.end - self.separation).max(0.0);
                self.start = snap(seconds.clamp(0.0, latest), self.duration);
            }
            Handle::End => {
                let earliest = (self.start + self.separation).min(self.duration);
                self.end = snap(seconds.clamp(earliest, self.duration), self.duration);
            }
        }
    }

    /// The text for `handle`'s field: blank at the start or end of the video.
    pub(super) fn field_text(&self, handle: Handle) -> String {
        match handle {
            Handle::Start if self.start <= 0.0 => String::new(),
            Handle::End if self.end >= self.duration => String::new(),
            handle => format_timestamp(self.get(handle)),
        }
    }

    /// Follow times typed in the Start and End fields, returning the handle that moved last.
    ///
    /// A field that is not a valid time leaves its handle where it is. If the typed times are out
    /// of order, or closer than the separation allows, neither handle moves; the form reports
    /// the problem.
    pub(super) fn follow_fields(&mut self, start_text: &str, end_text: &str) -> Option<Handle> {
        let start = self.field_time(start_text, 0.0).unwrap_or(self.start);
        let end = self.field_time(end_text, self.duration).unwrap_or(self.end);
        // Allows for times rounded down to the millisecond after being set a separation apart
        if end - start < self.separation - 0.001 - 1e-9 {
            return None;
        }

        let mut moved = None;
        if start != self.start {
            self.start = start;
            moved = Some(Handle::Start);
        }
        if end != self.end {
            self.end = end;
            moved = Some(Handle::End);
        }
        moved
    }

    /// The time typed in a field, snapped and kept within the video; `blank` if the field is
    /// blank, or `None` if it is not a valid time.
    fn field_time(&self, text: &str, blank: f64) -> Option<f64> {
        if text.trim().is_empty() {
            return Some(blank);
        }
        let seconds = parse_timestamp(text)?;
        Some(snap(seconds.min(self.duration), self.duration))
    }
}

#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;
