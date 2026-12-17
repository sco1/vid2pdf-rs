use std::path::{Path, PathBuf};

use eframe::egui;
use vid2pdf_core::resolve_ffmpeg;

use crate::{form::ConversionForm, settings::Settings};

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

/// The application window's state.
pub struct App {
    settings: Settings,
    ffmpeg: FfmpegStatus,
    form: ConversionForm,
}

impl App {
    /// Restore saved settings and locate ffmpeg.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = Settings::load(cc.storage);
        let ffmpeg = FfmpegStatus::resolve(&settings);
        Self {
            settings,
            ffmpeg,
            form: ConversionForm::default(),
        }
    }

    /// Change the configured ffmpeg location and locate ffmpeg again.
    fn set_ffmpeg_location(&mut self, location: Option<PathBuf>) {
        self.settings.ffmpeg_location = location;
        self.ffmpeg = FfmpegStatus::resolve(&self.settings);
        self.form.reprobe(self.ffmpeg.path());
    }

    /// Show where ffmpeg was found, with controls to choose or reset its location.
    fn ffmpeg_section(&mut self, ui: &mut egui::Ui) {
        ui.heading("ffmpeg");

        match &self.ffmpeg {
            FfmpegStatus::Found(path) => {
                ui.label(format!("Using {}", path.display()));
            }
            FfmpegStatus::Missing(reason) => {
                ui.colored_label(ui.visuals().error_fg_color, reason);
            }
        }

        ui.horizontal(|ui| {
            if ui.button("Locate…").clicked()
                && let Some(path) = pick_ffmpeg()
            {
                self.set_ffmpeg_location(Some(path));
            }

            if self.settings.ffmpeg_location.is_some()
                && ui
                    .button("Detect automatically")
                    .on_hover_text("Forget the chosen location and search FFMPEG_PATH and PATH")
                    .clicked()
            {
                self.set_ffmpeg_location(None);
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.ffmpeg_section(ui);
            ui.separator();
            self.form.ui(ui, self.ffmpeg.path());
        });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.settings.save(storage);
    }
}

/// Ask the user for the ffmpeg executable.
fn pick_ffmpeg() -> Option<PathBuf> {
    let dialog = rfd::FileDialog::new().set_title("Locate ffmpeg");
    #[cfg(windows)]
    let dialog = dialog.add_filter("ffmpeg", &["exe"]);
    dialog.pick_file()
}
