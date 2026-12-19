// Release builds have no console window on Windows; debug builds keep one for diagnostics
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

use crate::app::App;

mod app;
mod form;
mod job;
mod layout;
mod preview;
mod report;
mod settings;
mod task;
mod theme;

/// Name used for the window title and the settings folder.
const APP_NAME: &str = "vid2pdf";

fn main() -> eframe::Result {
    let icon =
        eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icon/app_icon_256.png"))
            .expect("bundled app icon is a valid PNG");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_app_id(APP_NAME)
            .with_icon(icon)
            .with_drag_and_drop(true)
            .with_inner_size([1200.0, 700.0])
            .with_min_inner_size([900.0, 520.0]),
        // Open at the default size each launch; only the app's own settings are saved
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(APP_NAME, options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod test_util;
