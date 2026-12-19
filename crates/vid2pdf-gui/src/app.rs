use std::path::{Path, PathBuf};

use eframe::egui;
use vid2pdf_core::resolve_ffmpeg;

use crate::{
    form::ConversionForm,
    job::{Job, JobRequest, JobResult, Progress},
    layout::centered_row,
    settings::Settings,
    theme,
};

/// Vertical space between cards in the conversion panel, in points.
const CARD_GAP: f32 = 8.0;

/// Starting width of the panel holding the conversion form; the preview takes the rest.
const CONVERSION_PANEL_WIDTH: f32 = 560.0;

/// Widths the conversion panel can be resized to.
const CONVERSION_PANEL_WIDTH_RANGE: std::ops::RangeInclusive<f32> = 460.0..=760.0;

/// Height of the status area when the form leaves no room for more, e.g. in a short window.
const MIN_STATUS_HEIGHT: f32 = 80.0;

/// A progress bar for `job`, with a button to cancel it.
fn job_progress(ui: &mut egui::Ui, job: &Job) {
    let bar = match job.progress() {
        Progress::Starting => egui::ProgressBar::new(0.0)
            .text("Starting ffmpeg…")
            .animate(true),
        Progress::Extracting { frames } => match job.estimated_frames().filter(|&t| t > 0) {
            Some(total) => egui::ProgressBar::new((frames as f32 / total as f32).min(1.0))
                .text(format!("Extracting frames: {frames} of {total}")),
            None => egui::ProgressBar::new(0.0)
                .text(format!("Extracting frames: {frames}"))
                .animate(true),
        },
        Progress::Building { done, total } if done < total => {
            egui::ProgressBar::new(done as f32 / total as f32)
                .text(format!("Building PDF: page {done} of {total}"))
        }
        Progress::Building { .. } => egui::ProgressBar::new(1.0)
            .text("Writing PDF…")
            .animate(true),
    };

    ui.add(bar);
    centered_row(ui, "job_controls", |ui| {
        if job.is_cancelling() {
            ui.spinner();
            ui.label("Cancelling…");
        } else if ui.button("Cancel").clicked() {
            job.cancel();
        }
    });
}

/// Prompt the user for the ffmpeg executable location.
fn pick_ffmpeg() -> Option<PathBuf> {
    let dialog = rfd::FileDialog::new().set_title("Locate ffmpeg");
    #[cfg(windows)]
    let dialog = dialog.add_filter("ffmpeg", &["exe"]);
    dialog.pick_file()
}

/// Outcome of the latest attempt to locate ffmpeg.
enum FfmpegStatus {
    /// A working ffmpeg at this path.
    Found(PathBuf),
    /// No working ffmpeg, with the reason.
    Missing(String),
}

impl FfmpegStatus {
    /// Locate ffmpeg from the configured location, or automatically if there is none.
    fn resolve(settings: &Settings) -> Self {
        match resolve_ffmpeg(settings.ffmpeg_location.as_deref()) {
            Ok(path) => Self::Found(path),
            Err(err) => Self::Missing(err.to_string()),
        }
    }

    /// The working ffmpeg, if one was found.
    fn path(&self) -> Option<&Path> {
        match self {
            Self::Found(path) => Some(path),
            Self::Missing(_) => None,
        }
    }
}

/// A request waiting for the user to confirm it.
struct PendingRequest {
    request: JobRequest,
    /// Why user confirmation is needed.
    reasons: Vec<String>,
}

/// The application window's state.
pub struct App {
    settings: Settings,
    ffmpeg: FfmpegStatus,
    form: ConversionForm,
    /// Request shown in the confirmation dialog, if any.
    pending: Option<PendingRequest>,
    /// Conversion in progress, if any.
    job: Option<Job>,
    /// How the most recent conversion ended.
    last_result: Option<JobResult>,
}

impl App {
    /// Apply the theme, restore saved settings and locate ffmpeg.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let settings = Settings::load(cc.storage);
        let ffmpeg = FfmpegStatus::resolve(&settings);
        Self {
            settings,
            ffmpeg,
            form: ConversionForm::default(),
            pending: None,
            job: None,
            last_result: None,
        }
    }

    /// Start `request`, first asking for confirmation if it is large or would replace a file.
    fn request_conversion(&mut self, request: JobRequest, ctx: &egui::Context) {
        let mut reasons = Vec::new();
        let size = request.size;
        if size.needs_confirmation() {
            reasons.push(format!("This will extract {size}."));
        }
        if request.out_file.exists() {
            reasons.push(format!(
                "'{}' already exists and will be replaced.",
                request.out_file.display()
            ));
        }

        if reasons.is_empty() {
            self.start(request, ctx);
        } else {
            self.pending = Some(PendingRequest { request, reasons });
        }
    }

    /// Start a conversion on a worker thread.
    fn start(&mut self, request: JobRequest, ctx: &egui::Context) {
        self.last_result = None;
        self.job = Some(Job::start(request, ctx.clone()));
    }

    /// Collect the running conversion's updates, keeping its result once it finishes.
    fn poll_job(&mut self) {
        if let Some(result) = self.job.as_mut().and_then(Job::poll) {
            self.job = None;
            self.last_result = Some(result);
        }
    }

    /// The confirmation dialog for a pending request.
    fn confirmation_dialog(&mut self, ctx: &egui::Context) {
        let Some(pending) = &self.pending else {
            return;
        };

        let mut choice = None;
        let modal = egui::Modal::new(egui::Id::unique("confirm_conversion")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.heading("Generate PDF?");
            for reason in &pending.reasons {
                ui.label(reason);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Continue").clicked() {
                    choice = Some(true);
                }
                if ui.button("Cancel").clicked() {
                    choice = Some(false);
                }
            });
        });
        if modal.should_close() {
            choice.get_or_insert(false);
        }

        match choice {
            Some(true) => {
                if let Some(pending) = self.pending.take() {
                    self.start(pending.request, ctx);
                }
            }
            Some(false) => self.pending = None,
            None => {}
        }
    }

    /// Progress of the running conversion, or how the last one ended.
    fn status_section(&mut self, ui: &mut egui::Ui) {
        if let Some(job) = &self.job {
            job_progress(ui, job);
            return;
        }

        match &self.last_result {
            None => {
                ui.vertical_centered(|ui| ui.weak("Conversion progress and results"));
            }
            Some(JobResult::Written {
                out_file,
                cleanup_error,
            }) => {
                ui.vertical_centered(|ui| {
                    ui.label(format!("Wrote {}", out_file.display()));
                    if let Some(error) = cleanup_error {
                        ui.colored_label(
                            ui.visuals().warn_fg_color,
                            format!("Temporary frames could not be removed: {error}"),
                        );
                    }
                });
            }
            Some(JobResult::Cancelled) => {
                ui.vertical_centered(|ui| ui.label("Cancelled; no PDF was written."));
            }
            Some(JobResult::Failed(error)) => {
                ui.vertical_centered(|ui| {
                    ui.colored_label(ui.visuals().error_fg_color, &error.message)
                });
                if let Some(details) = &error.details {
                    egui::CollapsingHeader::new("Details").show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(120.0)
                            .show(ui, |ui| {
                                ui.add(egui::Label::new(egui::RichText::new(details).monospace()));
                            });
                    });
                }
            }
        }
    }

    /// Change the configured ffmpeg location and locate ffmpeg again.
    fn set_ffmpeg_location(&mut self, location: Option<PathBuf>, ctx: &egui::Context) {
        self.settings.ffmpeg_location = location;
        self.ffmpeg = FfmpegStatus::resolve(&self.settings);
        self.form.reprobe(self.ffmpeg.path(), ctx);
    }

    /// Show where ffmpeg was found, with controls to choose or reset its location.
    fn ffmpeg_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("ffmpeg");

        ui.vertical_centered(|ui| match &self.ffmpeg {
            FfmpegStatus::Found(path) => {
                ui.label(format!("Using: {}", path.display()));
            }
            FfmpegStatus::Missing(reason) => {
                ui.colored_label(ui.visuals().error_fg_color, reason);
            }
        });

        centered_row(ui, "ffmpeg_buttons", |ui| {
            if ui.button("Locate ffmpeg").clicked()
                && let Some(path) = pick_ffmpeg()
            {
                self.set_ffmpeg_location(Some(path), ui.ctx());
            }

            if self.settings.ffmpeg_location.is_some()
                && ui
                    .button("Detect From System")
                    .on_hover_text("Forget the chosen location and search FFMPEG_PATH and PATH")
                    .clicked()
            {
                self.set_ffmpeg_location(None, ui.ctx());
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_job();
        let ctx = ui.ctx().clone();

        // Toggle between light/dark mode for debug builds
        #[cfg(debug_assertions)]
        theme::toggle_on_shortcut(&ctx);

        let idle = self.job.is_none();
        // Build the conversion panel first so the preview panel reflects the current form state
        egui::Panel::left("conversion")
            .resizable(true)
            .default_size(CONVERSION_PANEL_WIDTH)
            .size_range(CONVERSION_PANEL_WIDTH_RANGE)
            .frame(theme::side_panel_frame(ui.style()))
            .show(ui, |ui| {
                // Scroll when the window is too short for the form
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        theme::card(ui, |ui| {
                            ui.add_enabled_ui(idle, |ui| self.ffmpeg_section(ui));
                        });
                        ui.add_space(CARD_GAP);

                        let requested = theme::card(ui, |ui| {
                            ui.add_enabled_ui(idle, |ui| self.form.ui(ui, self.ffmpeg.path()))
                                .inner
                        })
                        .inner;
                        if let Some(request) = requested {
                            self.request_conversion(request, &ctx);
                        }
                        ui.add_space(CARD_GAP);

                        // The status card fills the remaining height, so the space at the bottom
                        // has meaning even if there's no output yet
                        theme::filling_card(ui, MIN_STATUS_HEIGHT, |ui| self.status_section(ui));
                    });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            theme::filling_card(ui, 0.0, |ui| {
                ui.add_enabled_ui(idle, |ui| self.form.preview_ui(ui, self.ffmpeg.path()));
            });
        });

        self.confirmation_dialog(&ctx);
    }

    /// Start each launch with the default size & position
    fn persist_egui_memory(&self) -> bool {
        false
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.settings.save(storage);
    }

    /// Stop a running conversion so ffmpeg is not left running and temporary frames are removed.
    fn on_exit(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel_and_wait();
        }
    }
}
