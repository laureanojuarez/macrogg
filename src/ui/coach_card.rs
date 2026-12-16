use crate::ui::icons::IconCache;
use crate::ui::theme::{
    accent_cyan, accent_gold, accent_green, bg_card, bg_slot, border_subtle, icon_box, pill_badge,
    small_button, text_muted, text_primary, text_secondary, toggle_chip, tooltip_view,
};
use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, div, prelude::*, px, rgb};
use macrogg::application::state::{AppSettings, WorkerCommand};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::DraftCoachReport;
use tokio::sync::mpsc::UnboundedSender;

pub fn render_draft_coach_card(
    icons: &mut IconCache,
    coach: &DraftCoachReport,
    catalog: &GameCatalog,
    settings: &AppSettings,
    tx: &UnboundedSender<WorkerCommand>,
) -> Div {
    let fav_count = settings.favorite_champions.len();
    let pool_enabled = fav_count > 0;

    let mut header_left = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(12.0))
                .font_weight(FontWeight::BOLD)
                .text_color(accent_gold())
                .child(format!(
                    "COACH DE DRAFT · MEJORES PICKS PARA {}",
                    coach.role.label().to_uppercase()
                )),
        );

    if let Some(ref opp) = coach.lane_opponent_name {
        header_left = header_left.child(pill_badge(
            format!("Counter vs {}", opp),
            rgb(0x401c24).into(),
            rgb(0xff9b9b).into(),
        ));
    }

    let pool_toggle = {
        let mut next = settings.clone();
        next.only_favorite_pool = !next.only_favorite_pool;
        let tx = tx.clone();
        let chip = toggle_chip(
            "coach-only-pool-btn",
            format!("★ Solo mi pool ({})", fav_count),
            settings.only_favorite_pool,
            pool_enabled,
        );
        if pool_enabled {
            chip.on_click(move |_, _, _| {
                let _ = tx.send(WorkerCommand::UpdateSettings(next.clone()));
            })
        } else {
            chip.tooltip(tooltip_view(
                "Marcá campeones con ☆ para armar tu Champion Pool",
            ))
        }
    };

    let mut card = div()
        .flex()
        .flex_col()
        .w_full()
        .p(px(12.0))
        .bg(bg_card())
        .border_1()
        .border_color(accent_gold())
        .rounded(px(10.0))
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(header_left)
                .child(pool_toggle),
        );

    for (idx, pick) in coach.picks.iter().enumerate() {
        let key = format!("champ_{}_{}", catalog.patch, pick.champion_key);
        let icon_path = icons.get_or_load(&key, catalog.champion_icon_url(&pick.champion_key));

        let icon_border = if pick.tier == "S+" {
            accent_gold()
        } else if pick.is_direct_counter {
            accent_green()
        } else {
            border_subtle()
        };

        let row_border = if pick.is_direct_counter {
            rgb(0x509169).into()
        } else {
            border_subtle()
        };

        let (t_bg, t_fg) = match pick.tier {
            "S+" => (rgb(0x483814).into(), accent_gold()),
            "S" => (rgb(0x163e2a).into(), accent_green()),
            _ => (rgb(0x18304e).into(), accent_cyan()),
        };

        let mut title_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .child(
                div()
                    .text_size(px(13.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(text_primary())
                    .child(format!("#{}. {}", idx + 1, pick.champion_name)),
            )
            .child(pill_badge(
                format!("{} · {}", pick.tier, pick.score),
                t_bg,
                t_fg,
            ));

        if pick.is_direct_counter {
            title_row = title_row.child(pill_badge(
                "COUNTER",
                rgb(0x18422e).into(),
                accent_green(),
            ));
        }

        if let Some(wr) = pick.meta_winrate {
            title_row = title_row.child(
                div()
                    .text_size(px(11.0))
                    .text_color(text_muted())
                    .child(format!("{:.1}% WR", wr)),
            );
        }

        let champ_id = pick.champion_id;
        let coach_role = coach.role;
        let view_tx = tx.clone();

        let fav_key = pick.champion_key.clone();
        let fav_tx = tx.clone();
        let star = if pick.in_user_pool { "★" } else { "☆" };

        let pick_row = div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .px(px(9.0))
            .py(px(7.0))
            .bg(bg_slot())
            .border_1()
            .border_color(row_border)
            .rounded(px(7.0))
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .flex_1()
                    .min_w_0()
                    .child(icon_box(
                        SharedString::from(format!("coach-icon-{}-{}", idx, pick.champion_id)),
                        icon_path,
                        34.0,
                        icon_border,
                        pick.champion_name.clone(),
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .flex_1()
                            .min_w_0()
                            .child(title_row)
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(text_secondary())
                                    .child(pick.reasons.join("  ·  ")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        small_button(SharedString::from(format!("coach-fav-{}", idx)), star)
                            .text_color(if pick.in_user_pool {
                                accent_gold()
                            } else {
                                text_muted()
                            })
                            .tooltip(tooltip_view("Agregar/quitar de tu Champion Pool"))
                            .on_click(move |_, _, _| {
                                let _ = fav_tx
                                    .send(WorkerCommand::ToggleFavoriteChampion(fav_key.clone()));
                            }),
                    )
                    .child(
                        small_button(SharedString::from(format!("coach-view-{}", idx)), "Ver build")
                            .on_click(move |_, _, _| {
                                let _ = view_tx.send(WorkerCommand::SelectManualChampion {
                                    champ_id,
                                    role: coach_role,
                                });
                            }),
                    ),
            );

        card = card.child(pick_row);
    }

    card
}
