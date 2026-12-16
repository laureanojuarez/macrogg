use crate::ui::icons::IconCache;
use crate::ui::theme::{
    accent_blue_btn, accent_blue_btn_hover, accent_cyan, accent_gold, accent_green, bg_bar,
    bg_card, bg_slot, bg_slot_hover, border_subtle, icon_box, pill_badge, small_button,
    text_muted, text_primary, text_secondary, tooltip_view,
};
use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, div, prelude::*, px, rgb, rgba};
use macrogg::application::state::{AppSettings, WorkerCommand};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::BuildRecommendation;
use tokio::sync::mpsc::UnboundedSender;

#[allow(clippy::too_many_arguments)]
pub fn render_hero_card(
    icons: &mut IconCache,
    rec: &BuildRecommendation,
    catalog: &GameCatalog,
    settings: &AppSettings,
    lcu_connected: bool,
    in_champ_select: bool,
    tx: &UnboundedSender<WorkerCommand>,
) -> Div {
    let champ_key = format!("champ_{}_{}", catalog.patch, rec.champion_key);
    let champ_path = icons.get_or_load(&champ_key, catalog.champion_icon_url(&rec.champion_key));

    let is_fav = settings
        .favorite_champions
        .iter()
        .any(|k| k.eq_ignore_ascii_case(&rec.champion_key));

    let fav_key = rec.champion_key.clone();
    let fav_tx = tx.clone();

    let ot_url = format!(
        "https://www.onetricks.gg/es/champions/builds/{}",
        rec.champion_key
    );

    let mut subtitle_row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(text_muted())
                .child(format!("{} · {}", rec.archetype_label, rec.source_label)),
        );

    if let Some(ref stats) = rec.meta_stats_label {
        subtitle_row = subtitle_row.child(pill_badge(
            stats.clone(),
            rgb(0x163826).into(),
            accent_green(),
        ));
    }

    let left_section = div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .flex_1()
        .min_w_0()
        .child(icon_box(
            SharedString::from(format!("hero-champ-{}", rec.champion_id)),
            champ_path,
            54.0,
            accent_gold(),
            rec.champion_name.clone(),
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(7.0))
                        .child(
                            div()
                                .text_size(px(21.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(text_primary())
                                .child(rec.champion_name.clone()),
                        )
                        .child(pill_badge(
                            rec.role.label(),
                            rgb(0x1a365c).into(),
                            accent_cyan(),
                        ))
                        .child(
                            small_button(
                                "hero-fav-btn",
                                if is_fav { "★ En tu pool" } else { "☆ Favorito" },
                            )
                            .text_color(if is_fav {
                                accent_gold()
                            } else {
                                text_secondary()
                            })
                            .tooltip(tooltip_view(
                                "Agrega o quita este campeón de tu Champion Pool",
                            ))
                            .on_click(move |_, _, _| {
                                let _ = fav_tx
                                    .send(WorkerCommand::ToggleFavoriteChampion(fav_key.clone()));
                            }),
                        )
                        .child(
                            small_button("hero-onetricks-btn", "OneTricks ↗")
                                .tooltip(tooltip_view("Abrir builds OTP en onetricks.gg"))
                                .on_click(move |_, _, cx| {
                                    cx.open_url(&ot_url);
                                }),
                        ),
                )
                .child(subtitle_row),
        );

    let actions_row = div()
        .flex()
        .flex_wrap()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .child(import_btn(
            "import-runes-btn",
            "Runas",
            lcu_connected,
            false,
            "Abrí League of Legends para importar",
            tx.clone(),
            WorkerCommand::ImportRunesNow,
        ))
        .child(import_btn(
            "import-build-btn",
            "Build",
            lcu_connected,
            false,
            "Abrí League of Legends para importar",
            tx.clone(),
            WorkerCommand::ImportBuildNow,
        ))
        .child(import_btn(
            "import-spells-btn",
            "Spells",
            lcu_connected && in_champ_select,
            false,
            "Disponible al estar en Champ Select",
            tx.clone(),
            WorkerCommand::ImportSpellsNow,
        ))
        .child(import_btn(
            "import-all-btn",
            "Importar Todo",
            lcu_connected,
            true,
            "Abrí League of Legends para importar",
            tx.clone(),
            WorkerCommand::ImportAllNow,
        ));

    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .w_full()
        .p(px(12.0))
        .bg(bg_card())
        .border_1()
        .border_color(border_subtle())
        .rounded(px(10.0))
        .gap(px(10.0))
        .child(left_section)
        .child(actions_row)
}

#[allow(clippy::too_many_arguments)]
fn import_btn(
    id: &'static str,
    label: &'static str,
    enabled: bool,
    primary: bool,
    disabled_tip: &'static str,
    tx: UnboundedSender<WorkerCommand>,
    cmd: WorkerCommand,
) -> impl IntoElement {
    let base = div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.0))
        .px(px(if primary { 14.0 } else { 10.0 }))
        .rounded(px(6.0))
        .border_1()
        .text_size(px(12.0))
        .font_weight(if primary {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .child(label);

    if !enabled {
        base.bg(bg_bar())
            .border_color(border_subtle())
            .text_color(rgba(0x8e9aae66))
            .tooltip(tooltip_view(disabled_tip))
    } else if primary {
        base.bg(accent_blue_btn())
            .hover(|s| s.bg(accent_blue_btn_hover()))
            .border_color(accent_cyan())
            .text_color(text_primary())
            .cursor_pointer()
            .on_click(move |_, _, _| {
                let _ = tx.send(cmd.clone());
            })
    } else {
        base.bg(bg_slot())
            .hover(|s| s.bg(bg_slot_hover()).border_color(accent_cyan()))
            .border_color(border_subtle())
            .text_color(text_secondary())
            .cursor_pointer()
            .on_click(move |_, _, _| {
                let _ = tx.send(cmd.clone());
            })
    }
}
