use crate::ui::icons::IconCache;
use crate::ui::theme::{
    accent_cyan, accent_gold, bg_slot, border_subtle, card_frame, icon_box, pill_badge,
    text_muted, text_primary, text_secondary,
};
use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, div, img, px};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::models::{
    BuildRecommendation, FlashKey, order_spells_for_flash_key, summoner_spell_name,
};

pub fn render_runes_panel(
    icons: &mut IconCache,
    rec: &BuildRecommendation,
    catalog: &GameCatalog,
    flash_key: FlashKey,
) -> Div {
    let (d_spell, f_spell) = order_spells_for_flash_key(rec.summoner_spells, flash_key);

    let spells_row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(render_spell_badge(icons, catalog, "D", d_spell))
        .child(render_spell_badge(icons, catalog, "F", f_spell));

    // Primary Tree
    let p_style_id = rec.runes.primary_style_id;
    let p_style_name = GameCatalog::style_name(p_style_id);
    let p_skey = format!("style_{}", p_style_id);
    let p_spath = icons.get_or_load(&p_skey, catalog.style_icon_url(p_style_id));

    let mut primary_header = div().flex().items_center().gap(px(6.0));
    if let Some(p) = p_spath {
        primary_header = primary_header.child(img(p).size(px(18.0)));
    }
    primary_header = primary_header.child(
        div()
            .text_size(px(12.5))
            .font_weight(FontWeight::BOLD)
            .text_color(accent_gold())
            .child(format!("Primaria · {}", p_style_name)),
    );

    let mut primary_list = div().flex().flex_col().gap(px(5.0)).child(primary_header);
    for (idx, &perk_id) in rec.runes.primary_perks.iter().enumerate() {
        let name = catalog.rune_name(perk_id);
        let rkey = format!("rune_{}", perk_id);
        let rpath = icons.get_or_load(&rkey, catalog.rune_icon_url(perk_id));
        let is_keystone = idx == 0;
        let size_px = if is_keystone { 32.0 } else { 22.0 };
        let border = if is_keystone {
            accent_gold()
        } else {
            border_subtle()
        };

        primary_list = primary_list.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icon_box(
                    SharedString::from(format!("rune-p-{}-{}", idx, perk_id)),
                    rpath,
                    size_px,
                    border,
                    name.clone(),
                ))
                .child(
                    div()
                        .text_size(px(if is_keystone { 13.5 } else { 12.0 }))
                        .font_weight(if is_keystone {
                            FontWeight::BOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_keystone {
                            text_primary()
                        } else {
                            text_secondary()
                        })
                        .child(name),
                ),
        );
    }

    // Secondary Tree
    let s_style_id = rec.runes.sub_style_id;
    let s_style_name = GameCatalog::style_name(s_style_id);
    let s_skey = format!("style_{}", s_style_id);
    let s_spath = icons.get_or_load(&s_skey, catalog.style_icon_url(s_style_id));

    let mut secondary_header = div().flex().items_center().gap(px(6.0));
    if let Some(p) = s_spath {
        secondary_header = secondary_header.child(img(p).size(px(16.0)));
    }
    secondary_header = secondary_header.child(
        div()
            .text_size(px(12.2))
            .font_weight(FontWeight::BOLD)
            .text_color(accent_cyan())
            .child(format!("Secundaria · {}", s_style_name)),
    );

    let mut secondary_list = div().flex().flex_col().gap(px(4.0)).child(secondary_header);
    for (idx, &perk_id) in rec.runes.secondary_perks.iter().enumerate() {
        let name = catalog.rune_name(perk_id);
        let rkey = format!("rune_{}", perk_id);
        let rpath = icons.get_or_load(&rkey, catalog.rune_icon_url(perk_id));

        secondary_list = secondary_list.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icon_box(
                    SharedString::from(format!("rune-s-{}-{}", idx, perk_id)),
                    rpath,
                    22.0,
                    border_subtle(),
                    name.clone(),
                ))
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(text_secondary())
                        .child(name),
                ),
        );
    }

    // Stat Shards
    let mut shards_row = div().flex().flex_wrap().items_center().gap(px(5.0));
    for &shard_id in &rec.runes.stat_shards {
        shards_row = shards_row.child(pill_badge(
            catalog.rune_name(shard_id),
            bg_slot(),
            text_secondary(),
        ));
    }

    let shards_section = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(FontWeight::BOLD)
                .text_color(text_muted())
                .child("Fragmentos"),
        )
        .child(shards_row);

    let body = div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(10.0))
        .child(spells_row)
        .child(primary_list)
        .child(secondary_list)
        .child(shards_section);

    card_frame("RUNAS Y HECHIZOS", body)
}

fn render_spell_badge(
    icons: &mut IconCache,
    catalog: &GameCatalog,
    key_label: &str,
    spell_id: u32,
) -> Div {
    let name = summoner_spell_name(spell_id);
    let ikey = format!("spell_{}_{}", catalog.patch, spell_id);
    let path = icons.get_or_load(&ikey, catalog.spell_icon_url(spell_id));

    div()
        .flex()
        .items_center()
        .gap(px(7.0))
        .px(px(8.0))
        .py(px(5.0))
        .bg(bg_slot())
        .border_1()
        .border_color(border_subtle())
        .rounded(px(6.0))
        .child(icon_box(
            SharedString::from(format!("spell-{}-{}", key_label, spell_id)),
            path,
            28.0,
            accent_gold(),
            name,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(text_muted())
                        .child(format!("Tecla {}", key_label)),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(text_primary())
                        .child(name),
                ),
        )
}
