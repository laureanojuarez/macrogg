use crate::ui::icons::IconCache;
use crate::ui::theme::{
    card_frame, render_icon_box, ACCENT_CYAN, ACCENT_GOLD, BORDER_SUBTLE, TEXT_MUTED,
};
use eframe::egui::{self, Color32, RichText};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::{BuildRecommendation, ItemEntry};

pub fn render_build_panel(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    icons: &mut IconCache,
    rec: &BuildRecommendation,
    catalog: &GameCatalog,
) {
    card_frame(ui, "BUILD RECOMENDADA", |ui| {
        if !rec.core.is_empty() {
            ui.label(
                RichText::new("Core Build (en orden)")
                    .strong()
                    .size(12.0)
                    .color(ACCENT_GOLD),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (idx, item) in rec.core.iter().enumerate() {
                    if idx > 0 {
                        ui.label(RichText::new("→").strong().size(16.0).color(TEXT_MUTED));
                    }
                    render_item_tile(ui, ctx, icons, item, catalog, 42.0, ACCENT_GOLD);
                }
            });
            ui.add_space(3.0);
            for (idx, item) in rec.core.iter().enumerate() {
                let gold = catalog
                    .item_gold(item.id)
                    .map(|g| format!(" ({}g)", g))
                    .unwrap_or_default();
                ui.label(
                    RichText::new(format!("{}. {}{}", idx + 1, catalog.item_name(item.id), gold))
                        .size(11.8)
                        .color(Color32::from_rgb(218, 226, 238)),
                );
            }
            ui.add_space(10.0);
        }

        ui.horizontal_top(|ui| {
            if !rec.starters.is_empty() {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Inicio")
                            .strong()
                            .size(11.8)
                            .color(ACCENT_CYAN),
                    );
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        for item in &rec.starters {
                            render_item_tile(ui, ctx, icons, item, catalog, 34.0, BORDER_SUBTLE);
                        }
                    });
                });
            }

            if !rec.boots.is_empty() {
                ui.add_space(14.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Botas")
                            .strong()
                            .size(11.8)
                            .color(ACCENT_CYAN),
                    );
                    ui.add_space(3.0);
                    ui.horizontal(|ui| {
                        for item in &rec.boots {
                            render_item_tile(
                                ui,
                                ctx,
                                icons,
                                item,
                                catalog,
                                34.0,
                                Color32::from_rgb(72, 130, 198),
                            );
                        }
                    });
                });
            }
        });

        if !rec.situational.is_empty() {
            ui.add_space(10.0);
            ui.label(
                RichText::new("Situacional (pasá el mouse para detalles)")
                    .strong()
                    .size(11.8)
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for item in &rec.situational {
                    render_item_tile(ui, ctx, icons, item, catalog, 36.0, BORDER_SUBTLE);
                }
            });
            ui.add_space(4.0);
            let names: Vec<String> = rec
                .situational
                .iter()
                .map(|i| catalog.item_name(i.id))
                .collect();
            ui.label(RichText::new(names.join(" · ")).size(11.0).color(TEXT_MUTED));
        }
    });
}

fn render_item_tile(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    icons: &mut IconCache,
    item: &ItemEntry,
    catalog: &GameCatalog,
    size: f32,
    border: Color32,
) {
    let name = catalog.item_name(item.id);
    let gold = catalog
        .item_gold(item.id)
        .map(|g| format!(" · {}g", g))
        .unwrap_or_default();
    let qty = if item.count > 1 {
        format!(" x{}", item.count)
    } else {
        String::new()
    };
    let note = if !item.note.is_empty() && item.note != "Situacional" {
        format!("\n{}", item.note)
    } else {
        String::new()
    };
    let tooltip = format!("{}{}{}{}", name, qty, gold, note);

    let key = format!("item_{}_{}", catalog.patch, item.id);
    let tex = icons.get_or_load(ctx, &key, catalog.item_icon_url(item.id));
    render_icon_box(ui, tex, size, border, &tooltip);
}
