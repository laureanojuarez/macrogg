use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};

// Hextech-inspired dark palette (high contrast, minimal visual noise)
pub const BG_DEEP: Color32 = Color32::from_rgb(11, 14, 20);
pub const BG_BAR: Color32 = Color32::from_rgb(16, 20, 29);
pub const BG_CARD: Color32 = Color32::from_rgb(20, 25, 36);
pub const BG_SLOT: Color32 = Color32::from_rgb(28, 34, 48);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(38, 47, 64);
pub const ACCENT_GOLD: Color32 = Color32::from_rgb(212, 175, 95);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(88, 178, 255);
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(76, 217, 118);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(142, 154, 174);

pub fn configure_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_DEEP;
    visuals.panel_fill = BG_DEEP;
    visuals.faint_bg_color = BG_CARD;
    visuals.extreme_bg_color = Color32::from_rgb(8, 10, 15);
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.bg_fill = BG_SLOT;
    visuals.widgets.inactive.weak_bg_fill = BG_SLOT;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 52, 72);
    visuals.widgets.active.bg_fill = Color32::from_rgb(52, 68, 96);
    visuals.selection.bg_fill = Color32::from_rgb(38, 104, 192);
    ctx.set_visuals(visuals);
}

pub fn render_icon_box(
    ui: &mut egui::Ui,
    tex: Option<egui::TextureId>,
    size: f32,
    border: Color32,
    tooltip: &str,
) {
    let resp = egui::Frame::NONE
        .fill(BG_SLOT)
        .stroke(Stroke::new(1.2_f32, border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(1))
        .show(ui, |ui| {
            if let Some(tid) = tex {
                ui.add(
                    egui::Image::from_texture(egui::load::SizedTexture::new(
                        tid,
                        Vec2::splat(size),
                    ))
                    .corner_radius(CornerRadius::same(5)),
                )
            } else {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(5), BG_SLOT);
                resp
            }
        });
    resp.inner.on_hover_text(tooltip);
}

pub fn pill_badge(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::NONE
        .fill(bg)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).strong().size(11.0).color(fg));
        });
}

pub fn card_frame(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .strong()
                    .size(11.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(6.0);
            body(ui);
        });
}
