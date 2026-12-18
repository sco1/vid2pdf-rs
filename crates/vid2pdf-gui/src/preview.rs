use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use eframe::egui;
use vid2pdf_core::{Error, format_timestamp, grab_frame, parse_timestamp};

use crate::layout::centered_row;

/// Longest side of a preview frame, in pixels; enough for a sharp image on high-DPI displays.
const FRAME_MAX_EDGE: u32 = 960;

/// Smallest height of the area the preview frame is shown in.
const MIN_IMAGE_AREA_HEIGHT: f32 = 120.0;

/// Rows shown below the preview frame: its status, the slider, and the buttons.
const ROWS_BELOW_FRAME: f32 = 3.0;

/// Closest the start and end may come when the frame rate is unknown, in seconds.
const MIN_SEPARATION_UNKNOWN_RATE: f64 = 0.001;

/// Fraction of a frame by which a time may miss a frame's exact time and still count as that
/// frame's time, allowing for floating point error.
const FRAME_TOLERANCE: f64 = 1e-6;

/// One end of the extraction span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Handle {
    Start,
    End,
}

impl Handle {
    /// Display name, as used for the Start and End fields.
    fn name(self) -> &'static str {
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
struct Selection {
    /// Length of the video, in seconds; the end of the slider.
    duration: f64,
    /// Closest the start and end may come, in seconds.
    separation: f64,
    start: f64,
    end: f64,
}

impl Selection {
    /// The whole of a video `duration` seconds long, with `fps` setting the closest the ends may
    /// come: one frame, if the rate is known.
    fn new(duration: f64, fps: Option<f64>) -> Self {
        let separation = fps.map_or(MIN_SEPARATION_UNKNOWN_RATE, |fps| 1.0 / fps);
        Self {
            duration,
            separation: separation.min(duration),
            start: 0.0,
            end: duration,
        }
    }

    /// The time of `handle`, in seconds.
    fn get(&self, handle: Handle) -> f64 {
        match handle {
            Handle::Start => self.start,
            Handle::End => self.end,
        }
    }

    /// Move `handle` to `seconds`, kept within the video and on its side of the other handle.
    fn set(&mut self, handle: Handle, seconds: f64) {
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
    fn field_text(&self, handle: Handle) -> String {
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
    fn follow_fields(&mut self, start_text: &str, end_text: &str) -> Option<Handle> {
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

/// Result of grabbing a frame: the decoded image, or a short message and longer details.
type GrabResult = Result<egui::ColorImage, (String, String)>;

/// A frame to show: where to seek, and what to say about it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FrameRequest {
    /// Time of the frame, as passed to ffmpeg.
    time: String,
    /// Shown below the frame, e.g. `Start frame at 0:01.033`.
    caption: String,
}

impl FrameRequest {
    /// The frame at `seconds`, captioned `what` and its time.
    fn at(what: &str, seconds: f64) -> Self {
        let time = format_timestamp(seconds);
        let caption = format!("{what} {time}");
        Self { time, caption }
    }
}

/// A frame grab running on a worker thread.
struct Grab {
    request: FrameRequest,
    receiver: Receiver<GrabResult>,
}

/// A frame shown in the preview.
struct Shown {
    request: FrameRequest,
    texture: egui::TextureHandle,
}

/// A preview of the source video, with a range slider that sets the start and end times.
///
/// The frame shown is for whichever end was moved or selected last: the frame at the start time,
/// or the last frame before the end time, as extraction includes the start frame but stops before
/// the end. Frames are grabbed with ffmpeg one at a time; while a grab runs, only the latest frame
/// asked for is remembered, and it is grabbed once the running grab finishes.
pub struct Preview {
    ffmpeg: PathBuf,
    source: PathBuf,
    /// Time of the last frame, in seconds; the end of the video itself has no frame to show.
    last_time: f64,
    /// Frame rate, if known, for stepping one frame at a time.
    fps: Option<f64>,
    selection: Selection,
    /// The end whose frame is shown, and which the frame buttons move.
    active: Handle,
    /// The frame last grabbed, whether or not it succeeded.
    grabbed: Option<FrameRequest>,
    /// Grab in progress, if any.
    running: Option<Grab>,
    /// The latest frame grabbed successfully.
    shown: Option<Shown>,
    /// Why the latest grab failed, as a short message and longer details.
    error: Option<(String, String)>,
}

impl Preview {
    /// A preview of `source`, which is `duration` seconds long, spanning the whole video.
    pub fn new(ffmpeg: PathBuf, source: PathBuf, duration: f64, fps: Option<f64>) -> Self {
        Self {
            ffmpeg,
            source,
            last_time: last_frame_time(duration, fps),
            fps,
            selection: Selection::new(duration, fps),
            active: Handle::Start,
            grabbed: None,
            running: None,
            shown: None,
            error: None,
        }
    }

    /// Show the preview frame, filling the available space above its controls.
    ///
    /// The slider follows the Start and End fields, and moving it rewrites them.
    pub fn ui(&mut self, ui: &mut egui::Ui, start: &mut String, end: &mut String) {
        self.poll_grab(ui.ctx());
        if let Some(moved) = self.selection.follow_fields(start, end) {
            self.active = moved;
        }

        self.frame_area(ui);
        let mut moved = self.slider(ui);
        moved = self.controls(ui).or(moved);

        if let Some(handle) = moved {
            let field = match handle {
                Handle::Start => start,
                Handle::End => end,
            };
            *field = self.selection.field_text(handle);
        }
        self.grab_if_idle(ui.ctx());
    }

    /// The frame to show for the active end.
    ///
    /// For the end, this is the last frame extracted, which needs the frame rate unless the span
    /// runs to the end of the video.
    fn wanted(&self) -> FrameRequest {
        let Selection {
            start,
            end,
            duration,
            ..
        } = self.selection;

        match (self.active, self.fps) {
            (Handle::Start, _) => FrameRequest::at("Start frame at", start.min(self.last_time)),
            (Handle::End, _) if end >= duration => {
                FrameRequest::at("Last frame at", self.last_time)
            }
            (Handle::End, Some(fps)) => {
                let last = last_included_time(start, end, fps).min(self.last_time);
                FrameRequest::at("Last frame at", last)
            }
            (Handle::End, None) => {
                let request = FrameRequest::at("End frame at", end);
                let caption = format!("{} (not included)", request.caption);
                FrameRequest { caption, ..request }
            }
        }
    }

    /// Take the running grab's result, if it has finished.
    fn poll_grab(&mut self, ctx: &egui::Context) {
        let Some(grab) = &self.running else {
            return;
        };
        let result = match grab.receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            // The grab thread panicked
            Err(TryRecvError::Disconnected) => Err((
                "The preview frame could not be read".to_owned(),
                String::new(),
            )),
        };

        let request = grab.request.clone();
        self.running = None;
        self.grabbed = Some(request.clone());
        match result {
            Ok(image) => {
                self.error = None;
                match &mut self.shown {
                    Some(shown) => {
                        shown.texture.set(image, egui::TextureOptions::LINEAR);
                        shown.request = request;
                    }
                    None => {
                        let texture =
                            ctx.load_texture("preview_frame", image, egui::TextureOptions::LINEAR);
                        self.shown = Some(Shown { request, texture });
                    }
                }
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Start grabbing the wanted frame, unless it was the last one grabbed or a grab is running.
    fn grab_if_idle(&mut self, ctx: &egui::Context) {
        let wanted = self.wanted();
        if self.running.is_some() || self.grabbed.as_ref() == Some(&wanted) {
            return;
        }

        let (sender, receiver) = mpsc::channel();
        let (ffmpeg, source) = (self.ffmpeg.clone(), self.source.clone());
        let time = wanted.time.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let result = grab_frame(&ffmpeg, &source, &time, FRAME_MAX_EDGE)
                .map_err(describe_error)
                .and_then(|png| decode_png(&png));

            // Sending fails only if the preview was replaced during the grab; drop the frame then
            let _ = sender.send(result);
            ctx.request_repaint();
        });
        self.running = Some(Grab {
            request: wanted,
            receiver,
        });
    }

    /// The latest frame, fitted to the space left above the controls.
    ///
    /// The area keeps its size while a frame loads, so the layout does not jump.
    fn frame_area(&self, ui: &mut egui::Ui) {
        let spacing = ui.spacing();
        let below = ROWS_BELOW_FRAME * (spacing.interact_size.y + spacing.item_spacing.y);
        let height = (ui.available_height() - below).max(MIN_IMAGE_AREA_HEIGHT);
        let size = egui::vec2(ui.available_width(), height);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter()
            .rect_filled(rect, 4.0, ui.visuals().extreme_bg_color);

        match &self.shown {
            Some(shown) => {
                let fitted = fit_size(shown.texture.resolution_vec2(), rect.size());
                let image_rect = egui::Rect::from_center_size(rect.center(), fitted);
                egui::Image::new(&shown.texture).paint_at(ui, image_rect);
            }
            None if self.error.is_none() => {
                let spinner = egui::Rect::from_center_size(rect.center(), egui::vec2(24.0, 24.0));
                ui.put(spinner, egui::Spinner::new());
            }
            None => {}
        }

        centered_row(ui, "preview_status", |ui| {
            if let Some((message, details)) = &self.error {
                let label = ui.colored_label(ui.visuals().error_fg_color, message);
                if !details.is_empty() {
                    label.on_hover_text(details);
                }
            } else if let Some(shown) = &self.shown {
                ui.label(&shown.request.caption);
            }
            if self.running.is_some() {
                ui.spinner();
            }
        });
    }

    /// The range slider spanning the whole video; returns the handle the user moved, if any.
    ///
    /// The times are shown in the Start and End fields, so the slider shows no numbers of its own.
    fn slider(&mut self, ui: &mut egui::Ui) -> Option<Handle> {
        let before = (self.selection.start, self.selection.end);
        let duration = self.selection.duration;
        let separation = self.selection.separation;
        let (start, end) = (&mut self.selection.start, &mut self.selection.end);

        ui.spacing_mut().slider_width = ui.available_width();
        let slider = egui::RangeSlider::from_get_set(
            0.0..=duration,
            |seconds| {
                if let Some(seconds) = seconds {
                    *start = snap(seconds, duration);
                }
                *start
            },
            |seconds| {
                if let Some(seconds) = seconds {
                    *end = snap(seconds, duration);
                }
                *end
            },
        )
        .min_separation(separation)
        .smart_aim(false)
        .show_value(false);

        if !ui.add(slider).changed() {
            return None;
        }
        let moved = if self.selection.end != before.1 {
            Handle::End
        } else {
            Handle::Start
        };
        self.active = moved;
        Some(moved)
    }

    /// Show the Start and End toggles and, if the frame rate is known, the frame step buttons.
    ///
    /// Returns the handle moved by a step button, if one was clicked.
    fn controls(&mut self, ui: &mut egui::Ui) -> Option<Handle> {
        centered_row(ui, "preview_controls", |ui| {
            for handle in [Handle::Start, Handle::End] {
                ui.selectable_value(&mut self.active, handle, handle.name())
                    .on_hover_text(match handle {
                        Handle::Start => "Show the first frame extracted",
                        Handle::End => "Show the last frame extracted",
                    });
            }

            let fps = self.fps?;
            ui.separator();
            let mut stepped = None;
            for (label, frames) in [("-1 frame", -1), ("+1 frame", 1)] {
                if ui.button(label).clicked() {
                    let handle = self.active;
                    let from = self.selection.get(handle);
                    self.selection.set(handle, step_frames(from, fps, frames));
                    stepped = Some(handle);
                }
            }
            stepped
        })
    }
}

/// Round `seconds` down to the millisecond, matching the time a Start or End field would hold.
///
/// Times at or past `duration` become exactly `duration`, so an End handle at the end of the video
/// matches a blank End field.
fn snap(seconds: f64, duration: f64) -> f64 {
    if seconds >= duration {
        return duration;
    }
    parse_timestamp(&format_timestamp(seconds)).unwrap_or(0.0)
}

/// Time of the last frame, in seconds: one frame before the end, or the end if the rate is unknown.
///
/// Seeking to the end itself finds no frame.
fn last_frame_time(duration: f64, fps: Option<f64>) -> f64 {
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
fn step_frames(seconds: f64, fps: f64, frames: i64) -> f64 {
    ((frame_index(seconds, fps) + frames as f64) / fps).max(0.0)
}

/// Return the time of the last frame extracted between `start` and `end`.
///
/// Extraction begins with the first frame at or after `start` and stops before the first frame at
/// or after `end`, so this is the frame just before that one. If no frame falls between them, the
/// time of the first extracted frame is returned instead.
fn last_included_time(start: f64, end: f64, fps: f64) -> f64 {
    let first = frame_index(start, fps);
    let last = (frame_index(end, fps) - 1.0).max(first);
    last / fps
}

/// The largest size with the aspect ratio of `image` that fits within `area`.
fn fit_size(image: egui::Vec2, area: egui::Vec2) -> egui::Vec2 {
    if image.x <= 0.0 || image.y <= 0.0 {
        return egui::Vec2::ZERO;
    }
    image * (area.x / image.x).min(area.y / image.y)
}

/// A short message for a failed grab, and longer details such as ffmpeg's errors.
fn describe_error(err: Error) -> (String, String) {
    match err {
        Error::NoFramesExtracted { stderr } => ("No frame at this time".to_owned(), stderr),
        Error::FfmpegFailed { status, stderr } => (format!("ffmpeg exited with {status}"), stderr),
        err => (err.to_string(), String::new()),
    }
}

/// Decode a PNG frame into an image egui can show.
fn decode_png(png: &[u8]) -> GrabResult {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .map_err(|err| {
            (
                "The preview frame could not be decoded".to_owned(),
                err.to_string(),
            )
        })?
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Ok(egui::ColorImage::from_rgba_unmultiplied(
        size,
        image.as_raw(),
    ))
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
