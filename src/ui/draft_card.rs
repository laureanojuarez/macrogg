use crate::ui::icons::IconCache;
use crate::ui::theme::{
    pill_badge, render_icon_box, ACCENT_CYAN, ACCENT_GOLD, ACCENT_GREEN, BORDER_SUBTLE, TEXT_MUTED,
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::{BuildRecommendation, DraftAnalysisSummary};

pub fn render_draft_card(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    icons: &mut IconCache,
    rec: &BuildRecommendation,
    draft: &DraftAnalysisSummary,
    catalog: &GameCatalog,
    ally_champs: &[i64],
    enemy_champs: &[i64],
) {
    let border_color = if draft.draft_complete {
        Color32::from_rgb(65, 165, 110)
    } else {
        Color32::from_rgb(205, 160, 65)
    };

    egui::Frame::NONE
        .fill(Color32::from_rgb(21, 30, 46))
        .stroke(Stroke::new(1.0_f32, border_color))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if draft.draft_complete {
                    pill_badge(
                        ui,
                        &format!(
                            "✓ Draft {}/{} · Optimizado",
                            draft.total_picks, draft.expected_picks
                        ),
                        Color32::from_rgb(22, 62, 42),
                        ACCENT_GREEN,
                    );
                } else {
                    pill_badge(
                        ui,
                        &format!(
                            "⏳ Esperando picks ({}/{})",
                            draft.total_picks, draft.expected_picks
                        ),
                        Color32::from_rgb(66, 52, 22),
                        ACCENT_GOLD,
                    );
                }

                if let Some(ref opp_name) = draft.lane_opponent_name {
                    let style_str = draft.lane_matchup_style.as_deref().unwrap_or("Matchup");
                    pill_badge(
                        ui,
                        &format!("VS {} · {}", opp_name, style_str),
                        Color32::from_rgb(62, 28, 36),
                        Color32::from_rgb(255, 155, 155),
                    );
                }
            });

            if !ally_champs.is_empty() || !enemy_champs.is_empty() {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Aliados:").size(11.0).color(ACCENT_CYAN));
                    render_mini_champ(ui, ctx, icons, catalog, rec.champion_id, ACCENT_CYAN);
                    for &aid in ally_champs {
                        render_mini_champ(ui, ctx, icons, catalog, aid, BORDER_SUBTLE);
                    }

                    ui.add_space(8.0);
                    ui.label(RichText::new("VS").strong().size(11.5).color(ACCENT_GOLD));
                    ui.add_space(4.0);

                    for &eid in enemy_champs {
                        let bcol = if draft.lane_opponent_id == Some(eid) {
                            Color32::from_rgb(240, 105, 105)
                        } else {
                            BORDER_SUBTLE
                        };
                        render_mini_champ(ui, ctx, icons, catalog, eid, bcol);
                    }
                });
            }

            ui.add_space(5.0);
            if let Some(ref ally_sum) = draft.ally_summary {
                ui.label(
                    RichText::new(format!("{}   |   {}", ally_sum, draft.enemy_summary))
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
            } else {
                ui.label(
                    RichText::new(&draft.enemy_summary)
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
            }

            if !rec.adaptations.is_empty() {
                ui.add_space(4.0);
                for note in &rec.adaptations {
                    ui.label(
                        RichText::new(format!("• {}", note))
                            .size(12.0)
                            .color(Color32::from_rgb(232, 238, 248)),
                    );
                }
            }
        });
}

fn render_mini_champ(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    icons: &mut IconCache,
    catalog: &GameCatalog,
    champ_id: i64,
    border: Color32,
) {
    if let Some(c) = catalog.champion_by_id(champ_id) {
        let key = format!("champ_{}_{}", catalog.patch, c.key_name);
        let tex = icons.get_or_load(ctx, &key, catalog.champion_icon_url(&c.key_name));
        render_icon_box(ui, tex, 24.0, border, &c.name);
    }
}
