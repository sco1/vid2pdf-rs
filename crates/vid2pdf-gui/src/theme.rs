//! Visual styling applied on top of egui's default light and dark themes.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, Rect, Stroke, Theme, Visuals, emath::GuiRounding, pos2, vec2,
};

/// Corner rounding for widgets and framed groups, in points.
const CORNER_RADIUS: u8 = 6;

/// Line width of the info icon's circle and "i", in points; rounded to whole pixels when drawn.
const INFO_ICON_STROKE: f32 = 2.0;

/// Accent fill and the text/outline colour drawn on top of it, per theme.
const LIGHT_ACCENT: (Color32, Color32) = (
    Color32::from_rgb(255, 180, 110),
    Color32::from_rgb(110, 45, 0),
);
const DARK_ACCENT: (Color32, Color32) = (
    Color32::from_rgb(170, 80, 10),
    Color32::from_rgb(255, 225, 195),
);

/// Window background of the light theme, a step darker than egui's so cards stand out from it.
const LIGHT_PANEL: Color32 = Color32::from_gray(236);

/// Card fill and outline, per theme; the dark card sits a step above egui's dark background.
const LIGHT_CARD: (Color32, Color32) = (Color32::from_gray(250), Color32::from_gray(215));
const DARK_CARD: (Color32, Color32) = (Color32::from_gray(34), Color32::from_gray(52));

/// Outline of buttons and other interactive widgets when idle, per theme; egui's own outlines show
/// on hover and press.
const LIGHT_WIDGET_OUTLINE: Color32 = Color32::from_gray(185);
const DARK_WIDGET_OUTLINE: Color32 = Color32::from_gray(80);

/// Padding between a panel's edges and its cards, in points; matches egui's central panel.
const PANEL_MARGIN: i8 = 8;

/// Padding between a card's outline and its contents, in points.
const CARD_MARGIN: i8 = 12;

/// Font family name for the medium weight, used by headings.
const MEDIUM: &str = "medium";

/// Apply the app's fonts, spacing, rounding and accent colours to both themes.
pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.all_styles_mut(|style| {
        if let Some(heading) = style.text_styles.get_mut(&egui::TextStyle::Heading) {
            heading.family = egui::FontFamily::Name(MEDIUM.into());
        }
        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(10.0, 4.0);

        let w = &mut style.visuals.widgets;
        for v in [
            &mut w.noninteractive,
            &mut w.inactive,
            &mut w.hovered,
            &mut w.active,
            &mut w.open,
        ] {
            v.corner_radius = CornerRadius::same(CORNER_RADIUS);
        }
    });
    ctx.style_mut_of(Theme::Light, |style| {
        style.visuals.panel_fill = LIGHT_PANEL;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LIGHT_WIDGET_OUTLINE);
        set_accent(&mut style.visuals, LIGHT_ACCENT);
    });
    ctx.style_mut_of(Theme::Dark, |style| {
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, DARK_WIDGET_OUTLINE);
        set_accent(&mut style.visuals, DARK_ACCENT);
    });
}

/// Monaspace Neon for all text, ahead of egui's own fonts for any glyphs it lacks.
fn fonts() -> egui::FontDefinitions {
    use egui::{FontData, FontFamily};

    const REGULAR: &str = "MonaspaceNeon-Regular";
    const MEDIUM_FACE: &str = "MonaspaceNeon-Medium";

    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        REGULAR.into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../../assets/fonts/MonaspaceNeon-Regular.otf"
        ))),
    );
    fonts.font_data.insert(
        MEDIUM_FACE.into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../../assets/fonts/MonaspaceNeon-Medium.otf"
        ))),
    );

    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let with_fallback = |face: &str| {
        std::iter::once(face.to_owned())
            .chain(fallback.iter().cloned())
            .collect::<Vec<_>>()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, with_fallback(REGULAR));
    fonts
        .families
        .insert(FontFamily::Monospace, with_fallback(REGULAR));
    fonts
        .families
        .insert(FontFamily::Name(MEDIUM.into()), with_fallback(MEDIUM_FACE));
    fonts
}

/// Frame for a side panel, padded on all sides like the central panel.
///
/// egui pads side panels only 2 points at the top and bottom, which leaves their cards out of
/// line with those of the central panel.
pub fn side_panel_frame(style: &egui::Style) -> egui::Frame {
    egui::Frame::side_top_panel(style).inner_margin(PANEL_MARGIN)
}

/// Show `add_contents` in a card: a filled, outlined frame spanning the available width.
pub fn card<R>(
    ui: &mut egui::Ui,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    card_frame(ui.visuals()).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        add_contents(ui)
    })
}

/// Show `add_contents` in a card that also fills the remaining height.
///
/// The contents get at least `min_height`, scrolling the surrounding area if there is less room.
pub fn filling_card<R>(
    ui: &mut egui::Ui,
    min_height: f32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let frame = card_frame(ui.visuals());
    // Leave room for the card's own padding and outline below its contents
    let height = (ui.available_height() - frame.total_margin().sum().y).max(min_height);
    frame.show(ui, |ui| {
        ui.set_min_size(vec2(ui.available_width(), height));
        add_contents(ui)
    })
}

/// The filled, outlined frame of a card in the current theme.
fn card_frame(visuals: &Visuals) -> egui::Frame {
    let (fill, outline) = if visuals.dark_mode {
        DARK_CARD
    } else {
        LIGHT_CARD
    };
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, outline))
        .corner_radius(CORNER_RADIUS)
        .inner_margin(CARD_MARGIN)
}

/// Fill for the primary action button in the current theme.
pub fn primary_fill(visuals: &Visuals) -> Color32 {
    visuals.selection.bg_fill
}

/// Text colour for content drawn on [`primary_fill`].
pub fn primary_text(visuals: &Visuals) -> Color32 {
    visuals.selection.stroke.color
}

/// Show an outlined "i in a circle" help marker, sized to body text.
///
/// The marker is dimmed until hovered; attach the help with
/// [`Response::on_hover_text`](egui::Response::on_hover_text).
pub fn info_icon(ui: &mut egui::Ui) -> egui::Response {
    let diameter = ui.text_style_height(&egui::TextStyle::Body);
    let size = vec2(diameter, ui.spacing().interact_size.y);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let visuals = ui.visuals();
        let color = if response.hovered() {
            visuals.text_color()
        } else {
            visuals.weak_text_color()
        };

        // Whole-pixel line width, centred so that its edges fall on pixel boundaries
        let ppp = ui.pixels_per_point();
        let width_px = (INFO_ICON_STROKE * ppp).round().max(1.0);
        let width = width_px / ppp;
        let center = if width_px % 2.0 == 1.0 {
            rect.center().round_to_pixel_center(ppp)
        } else {
            rect.center().round_to_pixels(ppp)
        };
        let radius = (diameter - width) / 2.0;

        // Proportions follow the Material "info" glyph: dot, one-line-width gap, stem
        let left = center.x - width / 2.0;
        let dot_top = (center.y - 0.44 * radius - width / 2.0).round_to_pixels(ppp);
        let stem_top = dot_top + 2.0 * width;
        let stem_bottom = (center.y + 0.56 * radius).round_to_pixels(ppp);
        let dot = Rect::from_min_size(pos2(left, dot_top), vec2(width, width));
        let stem = Rect::from_x_y_ranges(left..=left + width, stem_top..=stem_bottom);

        let painter = ui.painter();
        painter.circle_stroke(center, radius, Stroke::new(width, color));
        painter.rect_filled(dot, CornerRadius::ZERO, color);
        painter.rect_filled(stem, CornerRadius::ZERO, color);
    }
    response
}

/// Use `(fill, on_fill)` for selections, slider fill and focus outlines.
fn set_accent(visuals: &mut Visuals, (fill, on_fill): (Color32, Color32)) {
    visuals.selection.bg_fill = fill;
    visuals.selection.stroke = Stroke::new(1.0, on_fill);
}

/// Switch between the light and dark themes when Ctrl+T (Cmd+T on macOS) is pressed.
///
/// Debug builds only, for checking the theme in both modes. Once used, the app no longer follows
/// the system theme until it is restarted.
#[cfg(debug_assertions)]
pub fn toggle_on_shortcut(ctx: &egui::Context) {
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::T)) {
        let other = match ctx.theme() {
            Theme::Dark => Theme::Light,
            Theme::Light => Theme::Dark,
        };
        ctx.set_theme(other);
    }
}
