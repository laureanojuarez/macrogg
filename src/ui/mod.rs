mod build_panel;
mod coach_card;
mod controls;
mod draft_card;
mod hero_card;
pub mod icons;
mod runes_panel;
mod theme;
mod top_bar;

use gpui::{
    AsyncApp, Context, Div, FocusHandle, FontWeight, IntoElement, KeyDownEvent, ParentElement,
    Render, Styled, WeakEntity, Window, div, prelude::*, px,
};
use icons::IconCache;
use macrogg::application::state::{AppState, WorkerCommand};
use macrogg::domain::engine::RecommendationEngine;
use macrogg::domain::models::{Role, SummonerProfile};
use std::sync::{Arc, RwLock};
use theme::{accent_green, bg_deep, text_muted, text_secondary};
use tokio::runtime::Handle;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

pub struct MacroGgView {
    pub(super) state: Arc<RwLock<AppState>>,
    pub(super) tx: UnboundedSender<WorkerCommand>,
    pub(super) icons: IconCache,
    pub(super) search_focus: FocusHandle,
    pub(super) search_query: String,
    pub(super) selected_role: Role,
    pub(super) always_on_top: bool,
    pub(super) show_logs: bool,
    pub(super) show_simulator: bool,
}

impl MacroGgView {
    pub fn new(
        state: Arc<RwLock<AppState>>,
        tx: UnboundedSender<WorkerCommand>,
        rt: Handle,
        wake_tx: UnboundedSender<()>,
        mut wake_rx: UnboundedReceiver<()>,
        cx: &mut Context<Self>,
    ) -> Self {
        let search_focus = cx.focus_handle();

        cx.spawn(async move |this: WeakEntity<MacroGgView>, cx: &mut AsyncApp| {
            while wake_rx.recv().await.is_some() {
                while wake_rx.try_recv().is_ok() {}
                let res = this.update(cx, |view, cx| {
                    view.icons.drain_ready();
                    cx.notify();
                });
                if res.is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            state,
            tx,
            icons: IconCache::new(rt, wake_tx),
            search_focus,
            search_query: String::new(),
            selected_role: Role::Mid,
            always_on_top: false,
            show_logs: false,
            show_simulator: false,
        }
    }

    fn handle_search_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.search_focus.is_focused(window) {
            return;
        }

        let ks = &event.keystroke;
        let is_shortcut = ks.modifiers.control || ks.modifiers.platform;

        if is_shortcut && ks.key.eq_ignore_ascii_case("v") {
            if let Some(item) = cx.read_from_clipboard() {
                if let Some(text) = item.text() {
                    let clean: String = text
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(32)
                        .collect();
                    self.search_query.push_str(&clean);
                    cx.notify();
                }
            }
            return;
        }

        if is_shortcut && ks.key.eq_ignore_ascii_case("a") {
            return;
        }

        match ks.key.as_str() {
            "backspace" => {
                if self.search_query.pop().is_some() {
                    cx.notify();
                }
            }
            "escape" => {
                if !self.search_query.is_empty() {
                    self.search_query.clear();
                    cx.notify();
                }
            }
            "enter" => {
                let query = self.search_query.trim().to_ascii_lowercase();
                if !query.is_empty() {
                    let picked = {
                        let guard = self.state.read().unwrap();
                        guard
                            .catalog
                            .champions_sorted
                            .iter()
                            .find(|c| {
                                c.name.to_ascii_lowercase().contains(&query)
                                    || c.key_name.to_ascii_lowercase().contains(&query)
                            })
                            .map(|c| (c.id, RecommendationEngine::infer_default_role(c)))
                    };
                    if let Some((champ_id, role)) = picked {
                        self.selected_role = role;
                        self.search_query.clear();
                        let _ = self
                            .tx
                            .send(WorkerCommand::SelectManualChampion { champ_id, role });
                        cx.notify();
                    }
                }
            }
            _ => {
                if !is_shortcut && !ks.modifiers.alt {
                    if let Some(ref ch) = ks.key_char {
                        if !ch.chars().all(|c| c.is_control()) && self.search_query.len() < 32 {
                            self.search_query.push_str(ch);
                            cx.notify();
                        }
                    }
                }
            }
        }
    }
}

impl Render for MacroGgView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.icons.drain_ready();

        let (
            lcu_connected,
            summoner,
            gameflow_phase,
            in_champ_select,
            catalog,
            catalog_status,
            settings,
            ally_champs,
            enemy_champs,
            recommendation,
            draft_coach,
            status_line,
            status_is_error,
            logs,
        ) = {
            let guard = self.state.read().unwrap();
            (
                guard.lcu_connected,
                guard.summoner.clone(),
                guard.gameflow_phase.clone(),
                guard.in_champ_select,
                guard.catalog.clone(),
                guard.catalog_status.clone(),
                guard.settings.clone(),
                guard.ally_champs.clone(),
                guard.enemy_champs.clone(),
                guard.recommendation.clone(),
                guard.draft_coach.clone(),
                guard.status_line.clone(),
                guard.status_is_error,
                guard.logs.clone(),
            )
        };

        if let Some(ref rec) = recommendation {
            if in_champ_select {
                self.selected_role = rec.role;
            }
        } else if let Some(ref coach) = draft_coach {
            if in_champ_select {
                self.selected_role = coach.role;
            }
        }

        let top = top_bar::render_top_bar(
            lcu_connected,
            summoner.as_ref(),
            &gameflow_phase,
            in_champ_select,
            &catalog_status,
            self.always_on_top,
            cx,
        );

        let bottom = top_bar::render_bottom_bar(
            &status_line,
            status_is_error,
            &logs,
            self.show_logs,
            cx,
        );

        let settings_bar = controls::render_settings_bar(&settings, &self.tx, cx);
        let search_bar = controls::render_search_and_simulator(
            &catalog,
            &self.search_query,
            &self.search_focus,
            self.selected_role,
            self.show_simulator,
            &self.tx,
            window,
            cx,
        );

        let body_content: Div = if draft_coach.is_some() || recommendation.is_some() {
            let mut scroll_inner = div()
                .flex()
                .flex_col()
                .w_full()
                .gap(px(10.0))
                .pb(px(12.0));

            if let Some(ref coach) = draft_coach {
                if !coach.picks.is_empty() {
                    scroll_inner = scroll_inner.child(coach_card::render_draft_coach_card(
                        &mut self.icons,
                        coach,
                        &catalog,
                        &settings,
                        &self.tx,
                    ));
                }
            }

            if let Some(ref rec) = recommendation {
                scroll_inner = scroll_inner.child(hero_card::render_hero_card(
                    &mut self.icons,
                    rec,
                    &catalog,
                    &settings,
                    lcu_connected,
                    in_champ_select,
                    &self.tx,
                ));

                if let Some(ref draft) = rec.draft_summary {
                    scroll_inner = scroll_inner.child(draft_card::render_draft_card(
                        &mut self.icons,
                        rec,
                        draft,
                        &catalog,
                        &ally_champs,
                        &enemy_champs,
                    ));
                }

                let build_col = build_panel::render_build_panel(&mut self.icons, rec, &catalog);
                let runes_col = runes_panel::render_runes_panel(
                    &mut self.icons,
                    rec,
                    &catalog,
                    settings.flash_key,
                );

                scroll_inner = scroll_inner.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_start()
                        .w_full()
                        .gap(px(10.0))
                        .child(div().flex_1().min_w_0().child(build_col))
                        .child(div().flex_1().min_w_0().child(runes_col)),
                );
            }

            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(
                    div()
                        .id("main-scroll-area")
                        .size_full()
                        .overflow_y_scroll()
                        .child(scroll_inner),
                )
        } else {
            render_empty_welcome(summoner.as_ref())
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(bg_deep())
            .text_color(text_secondary())
            .track_focus(&self.search_focus)
            .on_key_down(cx.listener(Self::handle_search_key_down))
            .child(top)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .p(px(14.0))
                    .gap(px(10.0))
                    .child(settings_bar)
                    .child(search_bar)
                    .child(body_content),
            )
            .child(bottom)
    }
}

fn render_empty_welcome(summoner: Option<&SummonerProfile>) -> Div {
    let mut box_col = div()
        .flex()
        .flex_col()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .px(px(24.0));

    if let Some(sum) = summoner {
        box_col = box_col.child(
            div()
                .text_size(px(17.0))
                .font_weight(FontWeight::BOLD)
                .text_color(accent_green())
                .child(format!(
                    "Conectado como {} (Nv. {})",
                    sum.formatted_name(),
                    sum.summoner_level
                )),
        );
    }

    box_col
        .child(
            div()
                .text_size(px(15.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_secondary())
                .child("Entrá a Champ Select o buscá un campeón arriba"),
        )
        .child(
            div()
                .max_w(px(460.0))
                .text_center()
                .text_size(px(12.5))
                .text_color(text_muted())
                .child(
                    "Cuando elijas campeón en LoL, Macro.gg detecta el pick, adapta la build a los enemigos e importa runas, hechizos e item set al instante.",
                ),
        )
}
