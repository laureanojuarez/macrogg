use crate::ui::MacroGgView;
use crate::ui::theme::{
    accent_cyan, accent_gold, bg_card, bg_input, bg_slot, bg_slot_hover, border_subtle,
    small_button, text_muted, text_primary, text_secondary, toggle_chip, tooltip_view,
};
use gpui::{
    Context, Div, FocusHandle, FontWeight, ParentElement, SharedString, Styled, Window, div,
    prelude::*, px, rgb,
};
use macrogg::application::state::{AppSettings, WorkerCommand};
use macrogg::domain::catalog::GameCatalog;
use macrogg::domain::engine::RecommendationEngine;
use macrogg::domain::models::{FlashKey, Role};
use tokio::sync::mpsc::UnboundedSender;

pub fn render_settings_bar(
    settings: &AppSettings,
    tx: &UnboundedSender<WorkerCommand>,
    cx: &mut Context<MacroGgView>,
) -> Div {
    let mut row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .flex_1();

    // Auto Runas
    {
        let mut next = settings.clone();
        next.auto_import_runes = !next.auto_import_runes;
        let tx = tx.clone();
        row = row.child(
            toggle_chip("opt-auto-runes", "Auto Runas", settings.auto_import_runes, true)
                .on_click(move |_, _, _| {
                    let _ = tx.send(WorkerCommand::UpdateSettings(next.clone()));
                }),
        );
    }

    // Auto Build
    {
        let mut next = settings.clone();
        next.auto_import_build = !next.auto_import_build;
        let tx = tx.clone();
        row = row.child(
            toggle_chip("opt-auto-build", "Auto Build", settings.auto_import_build, true)
                .on_click(move |_, _, _| {
                    let _ = tx.send(WorkerCommand::UpdateSettings(next.clone()));
                }),
        );
    }

    // Auto Spells
    {
        let mut next = settings.clone();
        next.auto_import_spells = !next.auto_import_spells;
        let tx = tx.clone();
        row = row.child(
            toggle_chip("opt-auto-spells", "Auto Spells", settings.auto_import_spells, true)
                .on_click(move |_, _, _| {
                    let _ = tx.send(WorkerCommand::UpdateSettings(next.clone()));
                }),
        );
    }

    // Esperar 10 picks
    {
        let mut next = settings.clone();
        next.wait_for_full_draft = !next.wait_for_full_draft;
        let tx = tx.clone();
        row = row.child(
            toggle_chip(
                "opt-wait-10",
                "Esperar 10 picks",
                settings.wait_for_full_draft,
                true,
            )
            .tooltip(tooltip_view(
                "Estilo iTero: espera a que ambos equipos elijan los 10 campeones para optimizar e importar runas, build y spells según el matchup completo",
            ))
            .on_click(move |_, _, _| {
                let _ = tx.send(WorkerCommand::UpdateSettings(next.clone()));
            }),
        );
    }

    if !settings.wait_for_full_draft {
        let mut next = settings.clone();
        next.import_on_hover = !next.import_on_hover;
        let tx = tx.clone();
        row = row.child(
            toggle_chip(
                "opt-on-hover",
                "Al preseleccionar",
                settings.import_on_hover,
                true,
            )
            .tooltip(tooltip_view(
                "Si está desactivado, importa recién cuando fijás el campeón",
            ))
            .on_click(move |_, _, _| {
                let _ = tx.send(WorkerCommand::UpdateSettings(next.clone()));
            }),
        );
    }

    // Separator + Flash D / F
    row = row
        .child(div().w(px(1.0)).h(px(16.0)).mx(px(2.0)).bg(border_subtle()))
        .child(
            div()
                .text_size(px(11.5))
                .text_color(text_muted())
                .child("Flash:"),
        );

    for (key, label) in [(FlashKey::D, "D"), (FlashKey::F, "F")] {
        let active = settings.flash_key == key;
        let mut next = settings.clone();
        next.flash_key = key;
        let tx = tx.clone();
        let btn = div()
            .id(SharedString::from(format!("flash-key-{}", label)))
            .flex_none()
            .px(px(8.0))
            .py(px(3.0))
            .rounded(px(5.0))
            .border_1()
            .cursor_pointer()
            .text_size(px(11.5))
            .font_weight(FontWeight::BOLD)
            .bg(if active { rgb(0x1b375c).into() } else { bg_slot() })
            .border_color(if active { accent_cyan() } else { border_subtle() })
            .text_color(if active { text_primary() } else { text_muted() })
            .hover(|s| s.bg(bg_slot_hover()))
            .child(label)
            .on_click(move |_, _, _| {
                let _ = tx.send(WorkerCommand::UpdateSettings(next.clone()));
            });
        row = row.child(btn);
    }

    let reload_tx = tx.clone();
    let _ = cx;

    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .w_full()
        .px(px(12.0))
        .py(px(8.0))
        .bg(bg_card())
        .border_1()
        .border_color(border_subtle())
        .rounded(px(8.0))
        .gap(px(8.0))
        .child(row)
        .child(
            small_button("reload-builds-btn", "Recargar builds")
                .tooltip(tooltip_view("Recarga overrides desde data/builds.json"))
                .on_click(move |_, _, _| {
                    let _ = reload_tx.send(WorkerCommand::ReloadExternalBuilds);
                }),
        )
}

#[allow(clippy::too_many_arguments)]
pub fn render_search_and_simulator(
    catalog: &GameCatalog,
    search_query: &str,
    search_focus: &FocusHandle,
    selected_role: Role,
    show_simulator: bool,
    tx: &UnboundedSender<WorkerCommand>,
    window: &Window,
    cx: &mut Context<MacroGgView>,
) -> Div {
    let is_focused = search_focus.is_focused(window);

    let mut search_box = div()
        .id("champion-search-box")
        .flex()
        .items_center()
        .justify_between()
        .w(px(210.0))
        .h(px(28.0))
        .px(px(9.0))
        .bg(bg_input())
        .border_1()
        .border_color(if is_focused {
            accent_gold()
        } else {
            border_subtle()
        })
        .rounded(px(6.0))
        .cursor_text()
        .on_click(cx.listener(|this, _, window, cx| {
            window.focus(&this.search_focus, cx);
            cx.notify();
        }));

    let query_display = if search_query.is_empty() {
        div()
            .flex()
            .items_center()
            .text_size(px(12.0))
            .text_color(text_muted())
            .child(if is_focused {
                "| Ej: Briar, Zed, Darius..."
            } else {
                "Ej: Briar, Zed, Darius..."
            })
    } else {
        div()
            .flex()
            .items_center()
            .text_size(px(12.5))
            .text_color(text_primary())
            .child(if is_focused {
                format!("{}|", search_query)
            } else {
                search_query.to_string()
            })
    };

    search_box = search_box.child(query_display);

    if !search_query.is_empty() {
        search_box = search_box.child(
            div()
                .id("clear-search-btn")
                .px(px(4.0))
                .text_size(px(12.0))
                .text_color(text_muted())
                .hover(|s| s.text_color(text_primary()))
                .cursor_pointer()
                .child("×")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.search_query.clear();
                    cx.notify();
                })),
        );
    }

    // Role pills
    let mut role_pills = div().flex().items_center().gap(px(4.0));
    for role in Role::ALL {
        let active = selected_role == role;
        let tx = tx.clone();
        role_pills = role_pills.child(
            div()
                .id(SharedString::from(format!("role-pill-{:?}", role)))
                .flex_none()
                .px(px(8.0))
                .py(px(4.0))
                .rounded(px(6.0))
                .border_1()
                .cursor_pointer()
                .text_size(px(11.5))
                .font_weight(if active {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .bg(if active { rgb(0x1b375c).into() } else { bg_slot() })
                .border_color(if active { accent_cyan() } else { border_subtle() })
                .text_color(if active { text_primary() } else { text_muted() })
                .hover(|s| s.bg(bg_slot_hover()).text_color(text_primary()))
                .child(role.label())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected_role = role;
                    let _ = tx.send(WorkerCommand::SetRole(role));
                    cx.notify();
                })),
        );
    }

    let top_row = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(text_muted())
                .child("Buscar:"),
        )
        .child(search_box)
        .child(role_pills)
        .child(
            small_button(
                "toggle-sim-btn",
                if show_simulator {
                    "Ocultar 5v5"
                } else {
                    "Simular 5v5"
                },
            )
            .tooltip(tooltip_view(
                "Probar el analizador de draft 10 campeones fuera de partida",
            ))
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_simulator = !this.show_simulator;
                cx.notify();
            })),
        );

    let mut container = div().flex().flex_col().flex_none().w_full().gap(px(6.0)).child(top_row);

    // Search match chips
    if !search_query.trim().is_empty() && !catalog.champions_sorted.is_empty() {
        let q = search_query.trim().to_ascii_lowercase();
        let matches: Vec<_> = catalog
            .champions_sorted
            .iter()
            .filter(|c| {
                c.name.to_ascii_lowercase().contains(&q)
                    || c.key_name.to_ascii_lowercase().contains(&q)
            })
            .take(6)
            .collect();

        if !matches.is_empty() {
            let mut chips = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .px(px(2.0));

            for champ in matches {
                let champ_id = champ.id;
                let champ_name = champ.name.clone();
                let inferred_role = RecommendationEngine::infer_default_role(champ);
                let tx = tx.clone();

                chips = chips.child(
                    div()
                        .id(SharedString::from(format!("search-match-{}", champ_id)))
                        .px(px(10.0))
                        .py(px(4.0))
                        .bg(rgb(0x1b2b42))
                        .hover(|s| s.bg(rgb(0x274268)).border_color(accent_gold()))
                        .border_1()
                        .border_color(accent_cyan())
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(text_primary())
                        .child(champ_name)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected_role = inferred_role;
                            this.search_query.clear();
                            let _ = tx.send(WorkerCommand::SelectManualChampion {
                                champ_id,
                                role: inferred_role,
                            });
                            cx.notify();
                        })),
                );
            }
            container = container.child(chips);
        }
    }

    // 5v5 Simulator bar
    if show_simulator {
        let sim_bar = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .w_full()
            .px(px(10.0))
            .py(px(7.0))
            .bg(bg_card())
            .border_1()
            .border_color(border_subtle())
            .rounded(px(7.0))
            .child(
                div()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(accent_gold())
                    .child("Escenario 5v5:"),
            )
            .child(sim_scenario_btn(
                "sim-poke",
                "vs Poke + CC",
                tx,
                &["Garen", "LeeSin", "Jinx", "Thresh"],
                &["Teemo", "Amumu", "Lux", "Caitlyn", "Morgana"],
                "vs Poke + CC (Teemo/Amumu/Lux/Caitlyn/Morgana)",
            ))
            .child(sim_scenario_btn(
                "sim-tanks",
                "vs 3 Tanques + Curación",
                tx,
                &["Ornn", "Ahri", "Jinx", "Nautilus"],
                &["Aatrox", "Zac", "Sylas", "Samira", "Soraka"],
                "vs Tanques + Curación (Aatrox/Zac/Sylas/Samira/Soraka)",
            ))
            .child(sim_scenario_btn(
                "sim-ad",
                "vs Full AD + Asesino",
                tx,
                &["Ornn", "Viego", "Jinx", "Lulu"],
                &["Darius", "LeeSin", "Zed", "Caitlyn", "Pyke"],
                "vs Full AD + Asesino (Darius/LeeSin/Zed/Caitlyn/Pyke)",
            ))
            .child(sim_scenario_btn(
                "sim-shields",
                "Aliados Full AD + Escudos",
                tx,
                &["Yasuo", "LeeSin", "Jinx", "Pyke"],
                &["Shen", "Ivern", "Orianna", "Jinx", "Lulu"],
                "Aliados Full AD vs Comp de Escudos (Shen/Ivern/Orianna/Lulu)",
            ))
            .child({
                let clear_tx = tx.clone();
                small_button("sim-clear", "Limpiar")
                    .text_color(text_secondary())
                    .on_click(move |_, _, _| {
                        let _ = clear_tx.send(WorkerCommand::ClearSimulatedDraft);
                    })
            });

        container = container.child(sim_bar);
    }

    container
}

fn sim_scenario_btn(
    id: &'static str,
    title: &'static str,
    tx: &UnboundedSender<WorkerCommand>,
    allies: &[&str],
    enemies: &[&str],
    label: &'static str,
) -> impl IntoElement {
    let tx = tx.clone();
    let ally_keys: Vec<String> = allies.iter().map(|s| s.to_string()).collect();
    let enemy_keys: Vec<String> = enemies.iter().map(|s| s.to_string()).collect();
    let label_str = label.to_string();

    small_button(id, title).on_click(move |_, _, _| {
        let _ = tx.send(WorkerCommand::SimulateDraft {
            ally_keys: ally_keys.clone(),
            enemy_keys: enemy_keys.clone(),
            label: label_str.clone(),
        });
    })
}
