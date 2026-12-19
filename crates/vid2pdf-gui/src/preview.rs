mod frames;
mod grab;
mod selection;

use std::path::PathBuf;

use eframe::egui;

use self::{
    frames::{fit_size, last_frame_time, last_included_time, snap, step_frames},
    grab::{FrameRequest, Grab},
    selection::{Handle, Selection},
};
use crate::{layout::centered_row, report::ErrorReport};

/// Smallest height of the area the preview frame is shown in.
const MIN_IMAGE_AREA_HEIGHT: f32 = 120.0;

/// Rows shown below the preview frame: its status, the slider, and the buttons.
const ROWS_BELOW_FRAME: f32 = 3.0;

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
    /// Why the latest grab failed.
    error: Option<ErrorReport>,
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
        let Some(result) = grab.poll() else {
            return;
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

        let (ffmpeg, source) = (self.ffmpeg.clone(), self.source.clone());
        self.running = Some(Grab::start(ctx, ffmpeg, source, wanted));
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
            if let Some(error) = &self.error {
                let label = ui.colored_label(ui.visuals().error_fg_color, &error.message);
                if let Some(details) = &error.details {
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
