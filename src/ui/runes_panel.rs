use crate::ui::icons::IconCache;
use crate::ui::theme::{
    card_frame, pill_badge, render_icon_box, ACCENT_CYAN, ACCENT_GOLD, BG_SLOT, BORDER_SUBTLE,
    TEXT_MUTED,
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::{
    order_spells_for_flash_key, summoner_spell_name, BuildRecommendation, FlashKey,
};

pub fn render_runes_panel(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    icons: &mut IconCache,
    rec: &BuildRecommendation,
    catalog: &GameCatalog,
    flash_key: FlashKey,
) {
    card_frame(ui, "RUNAS Y HECHIZOS", |ui| {
        let (d_spell, f_spell) = order_spells_for_flash_key(rec.summoner_spells, flash_key);
        ui.horizontal(|ui| {
            render_spell_badge(ui, ctx, icons, catalog, "D", d_spell);
            ui.add_space(10.0);
            render_spell_badge(ui, ctx, icons, catalog, "F", f_spell);
        });

        ui.add_space(10.0);

        // Primary Tree
        let p_style_id = rec.runes.primary_style_id;
        let p_style_name = GameCatalog::style_name(p_style_id);
        ui.horizontal(|ui| {
            let skey = format!("style_{}", p_style_id);
            let stex = icons.get_or_load(ctx, &skey, catalog.style_icon_url(p_style_id));
            if let Some(tid) = stex {
                ui.image(egui::load::SizedTexture::new(tid, Vec2::splat(18.0)));
            }
            ui.label(
                RichText::new(format!("Primaria · {}", p_style_name))
                    .strong()
                    .size(12.5)
                    .color(ACCENT_GOLD),
            );
        });
        ui.add_space(3.0);

        for (idx, &perk_id) in rec.runes.primary_perks.iter().enumerate() {
            let name = catalog.rune_name(perk_id);
            let rkey = format!("rune_{}", perk_id);
            let rtex = icons.get_or_load(ctx, &rkey, catalog.rune_icon_url(perk_id));
            let is_keystone = idx == 0;
            let size = if is_keystone { 32.0 } else { 22.0 };

            ui.horizontal(|ui| {
                render_icon_box(
                    ui,
                    rtex,
                    size,
                    if is_keystone { ACCENT_GOLD } else { BORDER_SUBTLE },
                    &name,
                );
                if is_keystone {
                    ui.label(
                        RichText::new(name)
                            .strong()
                            .size(13.5)
                            .color(Color32::WHITE),
                    );
                } else {
                    ui.label(
                        RichText::new(name)
                            .size(12.0)
                            .color(Color32::from_rgb(212, 220, 232)),
                    );
                }
            });
        }

        ui.add_space(8.0);

        // Secondary Tree
        let s_style_id = rec.runes.sub_style_id;
        let s_style_name = GameCatalog::style_name(s_style_id);
        ui.horizontal(|ui| {
            let skey = format!("style_{}", s_style_id);
            let stex = icons.get_or_load(ctx, &skey, catalog.style_icon_url(s_style_id));
            if let Some(tid) = stex {
                ui.image(egui::load::SizedTexture::new(tid, Vec2::splat(16.0)));
            }
            ui.label(
                RichText::new(format!("Secundaria · {}", s_style_name))
                    .strong()
                    .size(12.2)
                    .color(ACCENT_CYAN),
            );
        });
        ui.add_space(2.0);

        for &perk_id in &rec.runes.secondary_perks {
            let name = catalog.rune_name(perk_id);
            let rkey = format!("rune_{}", perk_id);
            let rtex = icons.get_or_load(ctx, &rkey, catalog.rune_icon_url(perk_id));
            ui.horizontal(|ui| {
                render_icon_box(ui, rtex, 22.0, BORDER_SUBTLE, &name);
                ui.label(
                    RichText::new(name)
                        .size(12.0)
                        .color(Color32::from_rgb(212, 220, 232)),
                );
            });
        }

        ui.add_space(8.0);

        ui.label(
            RichText::new("Fragmentos")
                .strong()
                .size(11.5)
                .color(TEXT_MUTED),
        );
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            for &shard_id in &rec.runes.stat_shards {
                pill_badge(
                    ui,
                    &catalog.rune_name(shard_id),
                    BG_SLOT,
                    Color32::from_rgb(205, 214, 228),
                );
            }
        });
    });
}

fn render_spell_badge(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    icons: &mut IconCache,
    catalog: &GameCatalog,
    key_label: &str,
    spell_id: u32,
) {
    let name = summoner_spell_name(spell_id);
    let ikey = format!("spell_{}_{}", catalog.patch, spell_id);
    let tex = icons.get_or_load(ctx, &ikey, catalog.spell_icon_url(spell_id));

    egui::Frame::NONE
        .fill(BG_SLOT)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(7, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                render_icon_box(ui, tex, 28.0, ACCENT_GOLD, name);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!("Tecla {}", key_label))
                            .size(10.0)
                            .color(TEXT_MUTED),
                    );
                    ui.label(
                        RichText::new(name)
                            .strong()
                            .size(12.0)
                            .color(Color32::WHITE),
                    );
                });
            });
        });
}
