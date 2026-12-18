use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use eframe::egui;
use vid2pdf_core::{
    ExtractOptions, FrameFormat, RequestSize, VideoInfo, output_path, parse_timestamp, probe_video,
};

use crate::{job::JobRequest, layout::centered_row, preview::Preview};

/// Video file extensions offered by the browse dialog.
const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "flv", "mpg", "mpeg", "ts", "3gp",
];

/// Minimum size of the Generate PDF button.
const GENERATE_BUTTON_SIZE: egui::Vec2 = egui::vec2(180.0, 36.0);

/// Width of the Start and End fields; ample for timestamps such as `1:23:45.678`.
const TIME_FIELD_WIDTH: f32 = 140.0;

/// Shown when a time is not in a supported form.
const TIME_FORMAT_ERROR: &str = "Use [HH:]MM:SS[.m] or decimal seconds";

/// Explains the accepted time forms.
const TIME_HELP: &str = "ffmpeg supports two types of syntax for expressing time duration:

* [HH:]MM:SS[.m...]
* S+[.m...]

For example, to specify 1 minute & 5.5 seconds, you can use 01:05.5 or 65.5";

/// The conversion request being edited: source video, time span and frame format.
#[derive(Default)]
pub struct ConversionForm {
    /// Chosen source video.
    source: Option<PathBuf>,
    /// Properties of `source`, if it could be probed.
    info: Option<VideoInfo>,
    /// Probe of `source` still running in the background, delivering its result here.
    probe: Option<Receiver<Option<VideoInfo>>>,
    /// Start time, as typed.
    start: String,
    /// End time, as typed.
    end: String,
    /// Format of the intermediate frames.
    format: FrameFormat,
    /// Preview of `source`, once probing has found its length.
    preview: Option<Preview>,
}

impl ConversionForm {
    /// Choose a source video, probing it in the background with the ffprobe beside `ffmpeg`.
    ///
    /// A probe still running for a previous video is abandoned; its result is never used.
    fn set_source(&mut self, source: PathBuf, ffmpeg: Option<&Path>, ctx: &egui::Context) {
        self.info = None;
        self.preview = None;
        self.probe = ffmpeg.map(|ffmpeg| start_probe(ffmpeg, &source, ctx));
        self.source = Some(source);
    }

    /// Probe the current source again, e.g. after ffmpeg's location changes.
    pub fn reprobe(&mut self, ffmpeg: Option<&Path>, ctx: &egui::Context) {
        if let Some(source) = self.source.take() {
            self.set_source(source, ffmpeg, ctx);
        }
    }

    /// Take the background probe's result, if it has finished.
    fn poll_probe(&mut self) {
        let Some(receiver) = &self.probe else {
            return;
        };
        match receiver.try_recv() {
            Ok(info) => {
                self.info = info;
                self.probe = None;
            }
            Err(TryRecvError::Empty) => {}
            // The probe thread panicked; treat the video as unprobed
            Err(TryRecvError::Disconnected) => self.probe = None,
        }
    }

    /// Extraction options for the current input; times are passed as typed, or `None` if blank.
    fn options(&self) -> ExtractOptions {
        ExtractOptions {
            start: non_blank(&self.start),
            end: non_blank(&self.end),
            format: self.format,
        }
    }

    /// A conversion request for the current input, or `None` if the input is incomplete or invalid.
    fn request(&self, ffmpeg: &Path) -> Option<JobRequest> {
        let source = self.source.as_ref()?;
        // The size, and so whether to confirm, is unknown until probing finishes
        if self.probe.is_some() || self.time_error().is_some() {
            return None;
        }
        let options = self.options();

        Some(JobRequest {
            ffmpeg: ffmpeg.to_path_buf(),
            source: source.clone(),
            out_file: output_path(source, None).ok()?,
            estimated_frames: RequestSize::new(&options, self.info).estimated_frames(),
            options,
        })
    }

    /// The size of the current request, as estimated from the probed video.
    pub fn request_size(&self) -> RequestSize {
        RequestSize::new(&self.options(), self.info)
    }

    /// The first problem with the requested times, if any.
    fn time_error(&self) -> Option<&'static str> {
        time_error(&self.start, &self.end)
    }

    /// Show the form; `ffmpeg` is the working ffmpeg, if one was found.
    ///
    /// Returns a request when Generate PDF is clicked.
    pub fn ui(&mut self, ui: &mut egui::Ui, ffmpeg: Option<&Path>) -> Option<JobRequest> {
        self.poll_probe();
        ui.heading("Source Video");
        self.source_section(ui, ffmpeg);
        ui.add_space(8.0);
        self.times_section(ui);
        ui.add_space(8.0);
        self.summary_section(ui);
        ui.add_space(8.0);

        centered_row(ui, "frame_type", |ui| {
            egui::ComboBox::from_label("Frame Type")
                .selected_text(format_name(self.format))
                .show_ui(ui, |ui| {
                    for format in [FrameFormat::Jpeg, FrameFormat::Png] {
                        ui.selectable_value(&mut self.format, format, format_name(format));
                    }
                })
                .response
                .on_hover_text("JPEG is smaller and faster; PNG is lossless");
        });
        ui.add_space(8.0);

        let request = ffmpeg.and_then(|ffmpeg| self.request(ffmpeg));
        let button = egui::Button::new(egui::RichText::new("Generate PDF").size(16.0))
            .min_size(GENERATE_BUTTON_SIZE);
        let clicked = ui
            .vertical_centered(|ui| ui.add_enabled(request.is_some(), button).clicked())
            .inner;
        request.filter(|_| clicked)
    }

    /// The drop zone: shows the chosen video, accepts a dropped file, or browses when clicked.
    fn source_section(&mut self, ui: &mut egui::Ui, ffmpeg: Option<&Path>) {
        // Files dropped while the form is disabled, e.g. during a conversion, are ignored
        let enabled = ui.is_enabled();
        let dropped = ui.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_path_buf()));
        if let Some(path) = dropped.filter(|_| enabled) {
            self.set_source(path, ffmpeg, ui.ctx());
        }
        let file_hovering = enabled && ui.input(|i| !i.raw.hovered_files.is_empty());

        let size = egui::vec2(ui.available_width(), 110.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

        let visuals = ui.visuals();
        let highlighted = file_hovering || response.hovered();
        let stroke = if highlighted {
            egui::Stroke::new(2.0, visuals.selection.stroke.color)
        } else {
            egui::Stroke::new(1.5, visuals.widgets.inactive.fg_stroke.color)
        };
        let painter = ui.painter();
        painter.rect_stroke(rect, 6.0, stroke, egui::StrokeKind::Inside);

        let text = match (&self.source, file_hovering) {
            (_, true) => "Drop to use this video".to_owned(),
            (Some(source), false) => source.display().to_string(),
            (None, false) => "Drop source video here, or click to browse".to_owned(),
        };
        let font = egui::FontId::proportional(14.0);
        let galley = painter.layout(text, font, visuals.text_color(), rect.width() - 24.0);
        let pos = rect.center() - galley.size() / 2.0;
        painter.galley(pos, galley, visuals.text_color());

        if response.clicked()
            && let Some(path) = pick_video(self.source.as_deref())
        {
            self.set_source(path, ffmpeg, ui.ctx());
        }
    }

    /// Show the preview of the source video, whose range slider sets the start and end times.
    ///
    /// The preview is created once probing has found the video's length, which the slider spans.
    /// Until then, a message says why there is no preview.
    ///
    /// Call after [`Self::ui`] on each redraw to pick up the probe result and any changes to the
    /// Start and End fields so the preview is always in sync with the form.
    pub fn preview_ui(&mut self, ui: &mut egui::Ui, ffmpeg: Option<&Path>) {
        ui.heading("Preview");

        if self.preview.is_none()
            && self.probe.is_none()
            && let (Some(ffmpeg), Some(source), Some(info)) = (ffmpeg, &self.source, self.info)
            && let Some(duration) = info.duration
        {
            let preview = Preview::new(ffmpeg.to_path_buf(), source.clone(), duration, info.fps);
            self.preview = Some(preview);
        }
        let Some(preview) = &mut self.preview else {
            let reason = match (&self.source, ffmpeg) {
                (None, _) => "Choose a source video to preview it here",
                (Some(_), None) => "Locate ffmpeg to preview the video",
                (Some(_), Some(_)) if self.probe.is_some() => "Reading video…",
                (Some(_), Some(_)) => "No preview: the video's length could not be read",
            };
            ui.centered_and_justified(|ui| ui.weak(reason));
            return;
        };

        preview.ui(ui, &mut self.start, &mut self.end);
    }

    /// Start and end fields, with a help tooltip and validation message.
    fn times_section(&mut self, ui: &mut egui::Ui) {
        // Labels on the first row, so the help marker sits level with the fields
        centered_row(ui, "times_row", |ui| {
            egui::Grid::new("times")
                .num_columns(3)
                .min_col_width(0.0)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    ui.label("Start");
                    ui.label("End");
                    ui.end_row();

                    time_field(ui, &mut self.start, "Start of video");
                    time_field(ui, &mut self.end, "End of video");
                    ui.label("?").on_hover_text(TIME_HELP);
                    ui.end_row();
                });
        });

        if let Some(error) = self.time_error() {
            ui.vertical_centered(|ui| ui.colored_label(ui.visuals().error_fg_color, error));
        }
    }

    /// The video's length, the size of the request, and where the PDF will be written.
    fn summary_section(&self, ui: &mut egui::Ui) {
        let Some(source) = &self.source else {
            return;
        };

        if self.probe.is_some() {
            centered_row(ui, "probing", |ui| {
                ui.spinner();
                ui.label("Reading video…");
            });
        }
        ui.vertical_centered(|ui| self.summary_lines(ui, source));
    }

    /// The summary's text lines, each centered.
    fn summary_lines(&self, ui: &mut egui::Ui, source: &Path) {
        if self.probe.is_none() {
            match self.info.and_then(|i| i.duration) {
                Some(seconds) => ui.label(format!("Length: {}", format_duration(seconds))),
                None => ui.label("Length: unknown (ffprobe unavailable or not a video)"),
            };
        }

        if self.probe.is_none() && self.time_error().is_none() {
            let size = self.request_size();
            let text = format!("Extracts {size}");
            if size.needs_confirmation() {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    format!("{text} (large request)"),
                );
            } else {
                ui.label(text);
            }
        }

        if let Ok(pdf) = output_path(source, None) {
            ui.label(format!("Writes {}", pdf.display()));
        }
    }
}

/// Probe `source` on a new thread, repainting `ctx` once the result is sent.
fn start_probe(ffmpeg: &Path, source: &Path, ctx: &egui::Context) -> Receiver<Option<VideoInfo>> {
    let (sender, receiver) = mpsc::channel();
    let (ffmpeg, source, ctx) = (ffmpeg.to_path_buf(), source.to_path_buf(), ctx.clone());
    thread::spawn(move || {
        // Sending fails only if a new probe has replaced this one, e.g. for another video; drop
        // the result in this case
        let _ = sender.send(probe_video(&ffmpeg, &source));
        ctx.request_repaint();
    });
    receiver
}

/// A time entry field, showing `hint` while it is blank.
fn time_field(ui: &mut egui::Ui, text: &mut String, hint: &str) {
    // Sized explicitly: a grid cell would otherwise cap the field at its column's previous width
    let size = egui::vec2(TIME_FIELD_WIDTH, ui.spacing().interact_size.y);
    ui.add_sized(size, egui::TextEdit::singleline(text).hint_text(hint));
}

/// The first problem with a pair of typed times, if any; blank times are valid.
fn time_error(start: &str, end: &str) -> Option<&'static str> {
    let parse = |text: &str| match non_blank(text) {
        None => Ok(None),
        Some(text) => parse_timestamp(&text).map(Some).ok_or(TIME_FORMAT_ERROR),
    };

    match (parse(start), parse(end)) {
        (Err(error), _) | (_, Err(error)) => Some(error),
        (Ok(Some(start)), Ok(Some(end))) if end <= start => Some("End must be after Start"),
        _ => None,
    }
}

/// `text` trimmed, or `None` if it is blank.
fn non_blank(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Display name of a frame format.
fn format_name(format: FrameFormat) -> &'static str {
    match format {
        FrameFormat::Jpeg => "JPEG",
        FrameFormat::Png => "PNG",
    }
}

/// Format seconds as `M:SS`, or `H:MM:SS` from one hour, rounding to the nearest second.
fn format_duration(seconds: f64) -> String {
    let total = seconds.round() as u64;
    let (hours, minutes, seconds) = (total / 3600, (total / 60) % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Ask the user for a source video, starting in the current video's folder if there is one.
fn pick_video(current: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new()
        .set_title("Choose source video")
        .add_filter("Video", VIDEO_EXTENSIONS)
        .add_filter("All files", &["*"]);
    if let Some(dir) = current.and_then(Path::parent) {
        dialog = dialog.set_directory(dir);
    }
    dialog.pick_file()
}

#[cfg(test)]
#[path = "form_tests.rs"]
mod tests;
