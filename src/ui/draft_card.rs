use crate::ui::icons::IconCache;
use crate::ui::theme::{
    accent_cyan, accent_gold, accent_green, bg_draft_card, border_subtle, icon_box, pill_badge,
    text_muted, text_primary,
};
use gpui::{AnyElement, Div, FontWeight, Hsla, ParentElement, SharedString, Styled, div, px, rgb};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::{BuildRecommendation, DraftAnalysisSummary};

#[allow(clippy::too_many_arguments)]
pub fn render_draft_card(
    icons: &mut IconCache,
    rec: &BuildRecommendation,
    draft: &DraftAnalysisSummary,
    catalog: &GameCatalog,
    ally_champs: &[i64],
    enemy_champs: &[i64],
) -> Div {
    let border_color: Hsla = if draft.draft_complete {
        rgb(0x41a56e).into()
    } else {
        rgb(0xcda041).into()
    };

    let mut badges_row = div().flex().flex_wrap().items_center().gap(px(6.0));
    if draft.draft_complete {
        badges_row = badges_row.child(pill_badge(
            format!(
                "✓ Draft {}/{} · Optimizado",
                draft.total_picks, draft.expected_picks
            ),
            rgb(0x163e2a).into(),
            accent_green(),
        ));
    } else {
        badges_row = badges_row.child(pill_badge(
            format!(
                "⏳ Esperando picks ({}/{})",
                draft.total_picks, draft.expected_picks
            ),
            rgb(0x423416).into(),
            accent_gold(),
        ));
    }

    if let Some(ref opp_name) = draft.lane_opponent_name {
        let style_str = draft.lane_matchup_style.as_deref().unwrap_or("Matchup");
        badges_row = badges_row.child(pill_badge(
            format!("VS {} · {}", opp_name, style_str),
            rgb(0x3e1c24).into(),
            rgb(0xff9b9b).into(),
        ));
    }

    let mut card = div()
        .flex()
        .flex_col()
        .w_full()
        .p(px(10.0))
        .bg(bg_draft_card())
        .border_1()
        .border_color(border_color)
        .rounded(px(8.0))
        .gap(px(6.0))
        .child(badges_row);

    if !ally_champs.is_empty() || !enemy_champs.is_empty() {
        let mut comp_row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(5.0))
            .child(
                div()
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(accent_cyan())
                    .child("Aliados:"),
            );

        if let Some(el) = render_mini_champ(
            "draft-self",
            icons,
            catalog,
            rec.champion_id,
            accent_cyan(),
        ) {
            comp_row = comp_row.child(el);
        }

        for (i, &aid) in ally_champs.iter().enumerate() {
            if let Some(el) = render_mini_champ(
                format!("draft-ally-{}-{}", i, aid),
                icons,
                catalog,
                aid,
                border_subtle(),
            ) {
                comp_row = comp_row.child(el);
            }
        }

        comp_row = comp_row.child(
            div()
                .mx(px(6.0))
                .text_size(px(11.5))
                .font_weight(FontWeight::BOLD)
                .text_color(accent_gold())
                .child("VS"),
        );

        for (i, &eid) in enemy_champs.iter().enumerate() {
            let bcol = if draft.lane_opponent_id == Some(eid) {
                rgb(0xf06969).into()
            } else {
                border_subtle()
            };
            if let Some(el) = render_mini_champ(
                format!("draft-enemy-{}-{}", i, eid),
                icons,
                catalog,
                eid,
                bcol,
            ) {
                comp_row = comp_row.child(el);
            }
        }

        card = card.child(comp_row);
    }

    let summary_text = if let Some(ref ally_sum) = draft.ally_summary {
        format!("{}   |   {}", ally_sum, draft.enemy_summary)
    } else {
        draft.enemy_summary.clone()
    };

    card = card.child(
        div()
            .text_size(px(11.5))
            .text_color(text_muted())
            .child(summary_text),
    );

    if !rec.adaptations.is_empty() {
        let mut notes = div().flex().flex_col().gap(px(2.0));
        for note in &rec.adaptations {
            notes = notes.child(
                div()
                    .text_size(px(12.0))
                    .text_color(text_primary())
                    .child(format!("• {}", note)),
            );
        }
        card = card.child(notes);
    }

    card
}

fn render_mini_champ(
    id: impl Into<SharedString>,
    icons: &mut IconCache,
    catalog: &GameCatalog,
    champ_id: i64,
    border: Hsla,
) -> Option<AnyElement> {
    let c = catalog.champion_by_id(champ_id)?;
    let key = format!("champ_{}_{}", catalog.patch, c.key_name);
    let path = icons.get_or_load(&key, catalog.champion_icon_url(&c.key_name));
    Some(icon_box(id, path, 24.0, border, c.name.clone()))
}
