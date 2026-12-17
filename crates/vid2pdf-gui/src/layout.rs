use eframe::egui;

/// Lay out widgets left to right, centered horizontally in the available width.
///
/// The row is positioned using its width from the previous frame, stored under `id_salt`. When the
/// width changes, the frame is discarded and laid out again, so the row never appears off-center.
pub fn centered_row<R>(
    ui: &mut egui::Ui,
    id_salt: &str,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let id = ui.make_persistent_id(id_salt);
    let last_width: Option<f32> = ui.data(|data| data.get_temp(id));
    let indent = last_width.map_or(0.0, |width| centering_indent(ui.available_width(), width));

    let (inner, width) = ui
        .horizontal(|ui| {
            ui.add_space(indent);
            let left = ui.cursor().left();
            let inner = add_contents(ui);
            (inner, ui.min_rect().right() - left)
        })
        .inner;

    if last_width.is_none_or(|last| (last - width).abs() > 0.5) {
        ui.data_mut(|data| data.insert_temp(id, width));
        ui.ctx().request_discard("centered row resized");
    }
    inner
}

/// Space to leave before content `width` wide so it is centered in `available`.
fn centering_indent(available: f32, width: f32) -> f32 {
    ((available - width) / 2.0).max(0.0)
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
