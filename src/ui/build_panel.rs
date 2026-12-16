use crate::ui::icons::IconCache;
use crate::ui::theme::{
    accent_cyan, accent_gold, border_subtle, card_frame, icon_box, text_muted, text_secondary,
};
use gpui::{AnyElement, Div, FontWeight, Hsla, ParentElement, SharedString, Styled, div, px, rgb};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::{BuildRecommendation, ItemEntry};

pub fn render_build_panel(
    icons: &mut IconCache,
    rec: &BuildRecommendation,
    catalog: &GameCatalog,
) -> Div {
    let mut body = div().flex().flex_col().w_full().gap(px(10.0));

    if !rec.core.is_empty() {
        let mut core_icons = div().flex().flex_wrap().items_center().gap(px(6.0));
        for (idx, item) in rec.core.iter().enumerate() {
            if idx > 0 {
                core_icons = core_icons.child(
                    div()
                        .text_size(px(16.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(text_muted())
                        .child("→"),
                );
            }
            core_icons = core_icons.child(render_item_tile(
                format!("core-item-{}-{}", idx, item.id),
                icons,
                item,
                catalog,
                42.0,
                accent_gold(),
            ));
        }

        let mut core_names = div().flex().flex_col().gap(px(2.0));
        for (idx, item) in rec.core.iter().enumerate() {
            let gold = catalog
                .item_gold(item.id)
                .map(|g| format!(" ({}g)", g))
                .unwrap_or_default();
            core_names = core_names.child(
                div()
                    .text_size(px(11.8))
                    .text_color(text_secondary())
                    .child(format!(
                        "{}. {}{}",
                        idx + 1,
                        catalog.item_name(item.id),
                        gold
                    )),
            );
        }

        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(accent_gold())
                        .child("Core Build (en orden)"),
                )
                .child(core_icons)
                .child(core_names),
        );
    }

    // Starters + Boots row
    if !rec.starters.is_empty() || !rec.boots.is_empty() {
        let mut sb_row = div().flex().flex_wrap().items_start().gap(px(16.0));

        if !rec.starters.is_empty() {
            let mut starter_icons = div().flex().items_center().gap(px(5.0));
            for (idx, item) in rec.starters.iter().enumerate() {
                starter_icons = starter_icons.child(render_item_tile(
                    format!("starter-item-{}-{}", idx, item.id),
                    icons,
                    item,
                    catalog,
                    34.0,
                    border_subtle(),
                ));
            }
            sb_row = sb_row.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(11.8))
                            .font_weight(FontWeight::BOLD)
                            .text_color(accent_cyan())
                            .child("Inicio"),
                    )
                    .child(starter_icons),
            );
        }

        if !rec.boots.is_empty() {
            let mut boot_icons = div().flex().items_center().gap(px(5.0));
            for (idx, item) in rec.boots.iter().enumerate() {
                boot_icons = boot_icons.child(render_item_tile(
                    format!("boot-item-{}-{}", idx, item.id),
                    icons,
                    item,
                    catalog,
                    34.0,
                    rgb(0x4882c6).into(),
                ));
            }
            sb_row = sb_row.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(11.8))
                            .font_weight(FontWeight::BOLD)
                            .text_color(accent_cyan())
                            .child("Botas"),
                    )
                    .child(boot_icons),
            );
        }

        body = body.child(sb_row);
    }

    // Situational items
    if !rec.situational.is_empty() {
        let mut sit_icons = div().flex().flex_wrap().items_center().gap(px(5.0));
        for (idx, item) in rec.situational.iter().enumerate() {
            sit_icons = sit_icons.child(render_item_tile(
                format!("sit-item-{}-{}", idx, item.id),
                icons,
                item,
                catalog,
                36.0,
                border_subtle(),
            ));
        }

        let names: Vec<String> = rec
            .situational
            .iter()
            .map(|i| catalog.item_name(i.id))
            .collect();

        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .text_size(px(11.8))
                        .font_weight(FontWeight::BOLD)
                        .text_color(text_muted())
                        .child("Situacional (pasá el mouse para detalles)"),
                )
                .child(sit_icons)
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(text_muted())
                        .child(names.join(" · ")),
                ),
        );
    }

    card_frame("BUILD RECOMENDADA", body)
}

fn render_item_tile(
    id: impl Into<SharedString>,
    icons: &mut IconCache,
    item: &ItemEntry,
    catalog: &GameCatalog,
    size_px: f32,
    border: Hsla,
) -> AnyElement {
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
    let path = icons.get_or_load(&key, catalog.item_icon_url(item.id));
    icon_box(id, path, size_px, border, tooltip)
}
