// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The button of an agent's default model and the list of its models it opens, each with what it costs
//! ([`Price`]): under the button on a wide window, from the bottom on a narrow one. egpui's own is not used: its list
//! cannot be given anew once it is made, as the working servers' lists come, nor can its search box be worded.

use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::model;
use gasho_gpui::state::{AgentDefaultField, CLAUDE, CatalogModel, agent_name};
use gpui::{
    Anchor, AnyElement, Context, Div, FontWeight, MouseButton, ScrollHandle, Window, anchored, deferred, div, point,
    prelude::*, px, transparent_black,
};

use super::super::{Page, Section, agent_models, default_catalog, default_model_name, offers_fable};
use super::prices::Price;
use crate::ui::anim::HoverColorsExt;
use crate::ui::dialogs::{MENU_PRIORITY, menu_step};
use crate::ui::icons::icon;
use crate::ui::scrollbar::ScrollbarsExt;
use crate::ui::session_tabs::mark_of;
use crate::ui::sheet::sheet;
use crate::ui::tab_stops::{BUTTON_KEYS, act, pressable};
use crate::ui::theme::{
    BACKGROUND, FOREGROUND, MUTED_FG, RADIUS_LG, RADIUS_XL, SURFACE, SURFACE_RAISED, TwShadow, TwText, border,
    border_hover, input_focus_border, selected_bg, selected_fg,
};
use crate::ui::touch::ScrollsDown as _;
use crate::ui::{Live, Root, Screen, enter, focus_ring, touch};

/// How wide the button is at most, and the list under it is.
const WIDTH: f32 = 360.;
/// How high the list is at most.
const HEIGHT: f32 = 400.;

/// The list while it is open.
pub(in crate::ui::settings) struct Picker {
    agent: &'static str,
    /// The model the keys and the pointer are on, by what is saved as it is picked: its place changes as the working
    /// servers' lists come.
    highlight: Option<String>,
    scroll: ScrollHandle,
}

/// A model an agent's default is picked from.
struct Offer {
    /// What is saved as it is picked.
    value: String,
    name: String,
    price: Option<Price>,
}

impl Offer {
    /// `runs_on`: the ID its maker's API knows it by.
    fn new(value: &str, name: &str, runs_on: &str) -> Self {
        Self {
            value: value.to_owned(),
            name: name.to_owned(),
            price: Price::of(runs_on),
        }
    }
}

/// The models an agent's default is picked from, in the order they are listed in.
pub(super) struct Offers {
    models: Vec<Offer>,
    /// How many of them come before 「その他のモデル」.
    top: usize,
}

impl Offers {
    /// Those the working servers list for `agent`: of Claude Code's as the session's list has them ([`model::arrange`]),
    /// or its aliases while no list was read.
    pub(super) fn of(agent: &str, live: &Live) -> Self {
        let machines = &live.machines.list;
        let all = |models: Vec<Offer>| Self {
            top: models.len(),
            models,
        };
        if agent != CLAUDE {
            let models = agent_models(machines, agent).into_iter();
            return all(models.map(|m| Offer::new(&m.id, &m.name, &m.id)).collect());
        }
        let Some(catalog) = default_catalog(machines) else {
            let fable = offers_fable(machines);
            let aliases = (model::MODELS.into_iter()).filter(|m| m.id != "default" && (m.id != "fable" || fable));
            return all(aliases.map(|m| Offer::new(m.id, &m.name(), m.id)).collect());
        };
        let offer = |m: &CatalogModel| {
            let name = Some(&m.display_name).filter(|name| !name.is_empty());
            Offer::new(
                &m.value,
                name.unwrap_or(&m.value),
                m.resolved_model.as_deref().unwrap_or(&m.value),
            )
        };
        let (top, more) = model::arrange(&catalog);
        let mut models: Vec<Offer> = (top.into_iter().filter(|m| m.value != "default")).map(offer).collect();
        let top = models.len();
        models.extend(more.into_iter().map(offer));
        Self { models, top }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.models.is_empty()
    }

    fn place(&self, value: Option<&str>) -> Option<usize> {
        self.models.iter().position(|m| Some(m.value.as_str()) == value)
    }

    pub(super) fn has(&self, value: &str) -> bool {
        self.place(Some(value)).is_some()
    }
}

/// The model saved as `agent`'s default: none where none was picked, nor where gasho-hub keeps 「既定」 as one that was.
pub(super) fn saved<'a>(agent: &str, live: &'a Live) -> Option<&'a str> {
    let server = live.machines.server.as_ref()?;
    match agent {
        CLAUDE => server.default_model.as_deref().filter(|id| *id != "default"),
        _ => server.agent_defaults.as_ref()?.get(agent)?.model.as_deref(),
    }
}

/// The name of the model `value` of `agent`, or `value` itself where no list has it.
fn name(agent: &str, value: &str, offers: &Offers, live: &Live) -> String {
    if agent == CLAUDE {
        return default_model_name(&live.machines.list, Some(value)).unwrap_or_else(|| value.to_owned());
    }
    offers
        .place(Some(value))
        .map_or_else(|| value.to_owned(), |at| offers.models[at].name.clone())
}

fn stop_of(agent: &str) -> String {
    format!("{agent}-model")
}

impl Root {
    fn open_model_picker(&mut self, agent: &'static str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if !self.settings_modal_open() {
            return;
        }
        let offers = Offers::of(agent, live);
        let at = offers.place(saved(agent, live)).unwrap_or(0);
        let highlight = offers.models.get(at).map(|m| m.value.clone());
        let scroll = ScrollHandle::new();
        scroll.scroll_to_item(at);
        self.update_settings(cx, |settings| {
            settings.picker = Some(Picker {
                agent,
                highlight,
                scroll,
            });
        });
    }

    /// Closes the list, the keys going back to its button: whether it was open.
    pub(super) fn close_model_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(picker) = self.update_settings(cx, |settings| settings.picker.take()) else {
            return false;
        };
        let button = self.settings_page(cx).stops.get(stop_of(picker.agent), cx);
        focus_ring::focus_by_last_input(&button, window, cx);
        true
    }

    fn light_model(&mut self, value: &str, cx: &mut Context<Self>) {
        let lit = |picker: &Picker| picker.highlight.as_deref() == Some(value);
        if self.settings_page(cx).picker.as_ref().is_none_or(lit) {
            return;
        }
        self.update_settings(cx, |settings| {
            if let Some(picker) = &mut settings.picker {
                picker.highlight = Some(value.to_owned());
            }
        });
    }

    /// Saves the model `value` of the list open as its agent's default, unless it is; the list closes. One the working
    /// servers no longer list is not picked, and the list stays.
    fn pick_model(&mut self, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(agent) = self.settings_page(cx).picker.as_ref().map(|picker| picker.agent) else {
            return;
        };
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if !Offers::of(agent, live).has(value) {
            return;
        }
        let is_saved = saved(agent, live) == Some(value);
        self.close_model_picker(window, cx);
        if is_saved {
            return;
        }
        if agent == CLAUDE {
            self.set_default(Section::Model, Some(value), cx);
        } else {
            self.set_agent_default(agent, AgentDefaultField::Model, Some(value), cx);
        }
    }

    /// The keys of the list open: ↑ ↓ Home End move what is lit, and Enter and Space pick it. Whether one is, which takes
    /// `key`.
    pub(in crate::ui) fn model_picker_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let picker = self.settings_page(cx).picker.as_ref();
        let Some((agent, lit)) = picker.map(|picker| (picker.agent, picker.highlight.clone())) else {
            return false;
        };
        if matches!(key, "enter" | "space") {
            if let Some(lit) = lit {
                self.pick_model(&lit, window, cx);
            }
            return true;
        }
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let offers = Offers::of(agent, live);
        let usable = vec![true; offers.models.len()];
        if let Some(to) = menu_step(&usable, offers.place(lit.as_deref()), key) {
            self.update_settings(cx, |settings| {
                if let Some(picker) = &mut settings.picker {
                    picker.highlight = Some(offers.models[to].value.clone());
                    picker.scroll.scroll_to_item(to);
                }
            });
        }
        true
    }
}

/// The button that says `agent`'s default model, 「モデルを選ぶ」 while none is, and opens the list of `offers`. Its list
/// is in it while it is open.
pub(super) fn button(agent: &'static str, offers: &Offers, pending: bool, page: &Page, cx: &Context<Root>) -> Div {
    let current = saved(agent, page.live);
    let label = current.map_or_else(
        || i18n::text("settings-defaults-pick-model").into(),
        |value| name(agent, value, offers, page.live),
    );
    let open = page.settings.picker.as_ref().filter(|picker| picker.agent == agent);
    let stop = page.settings.stops.stop_in(stop_of(agent), &page.settings.scroll, cx);
    let selector = format!("{agent}-model:{label}");
    let enabled = !offers.is_empty();
    let face = div()
        .id(stop_of(agent))
        .debug_selector(move || stop_of(agent))
        .h_9()
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(if open.is_some() {
            input_focus_border(border_hover())
        } else {
            border()
        })
        .bg(BACKGROUND())
        .text_color(if current.is_some() { FOREGROUND() } else { MUTED_FG() })
        .when_else(enabled, |b| b.cursor_pointer(), |b| b.opacity(0.6))
        .hover_now(|b| {
            if enabled && open.is_none() {
                b.border_color(border_hover())
            } else {
                b
            }
        })
        .children(mark_of(agent, 16.).map(|mark| mark.when(current.is_none(), |mark| mark.opacity(0.4))))
        .child(
            div()
                .debug_selector(move || selector.clone())
                .flex_1()
                .min_w_0()
                .truncate()
                .child(label),
        )
        .child(icon("chevron-down", 16., MUTED_FG()));
    // Open, its list has the keys, and a press on it closes the list as one anywhere does.
    let act =
        (enabled && !pending && open.is_none()).then(|| act(cx, move |this, _, cx| this.open_model_picker(agent, cx)));
    div()
        .relative()
        .w_full()
        .max_w(px(WIDTH))
        .flex()
        .flex_col()
        .child(pressable(stop.drawn(face), &stop.focus, BUTTON_KEYS, act))
        .children(open.map(|picker| {
            let rows = rows(offers, current, picker, page.narrow, cx);
            if page.narrow {
                from_the_bottom(agent, rows, cx)
            } else {
                under_the_button(rows, cx)
            }
        }))
}

fn under_the_button(rows: AnyElement, cx: &Context<Root>) -> AnyElement {
    let list = div()
        .id("model-list")
        .occlude()
        .flex()
        .flex_col()
        // The face draws the border: this keeps its place.
        .border_1()
        .border_color(transparent_black())
        // It closes alone: what is pressed takes nothing.
        .on_mouse_down_out(cx.listener(|this, _, window, cx| {
            this.close_model_picker(window, cx);
            cx.stop_propagation();
        }))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(rows);
    let face = div()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .shadow(TwShadow::Xl.layers());
    div()
        .absolute()
        .top_full()
        .left_0()
        .child(
            deferred(
                anchored()
                    .anchor(Anchor::TopLeft)
                    .offset(point(px(0.), px(4.)))
                    .snap_to_window_with_margin(px(8.))
                    .child(enter::panel(
                        "model-list-enter",
                        div().w(px(WIDTH)).flex().flex_col(),
                        face,
                        list,
                    )),
            )
            .with_priority(MENU_PRIORITY),
        )
        .into_any_element()
}

fn from_the_bottom(agent: &'static str, rows: AnyElement, cx: &Context<Root>) -> AnyElement {
    let title = i18n::text_with("settings-defaults-models", [("agent", agent_name(agent).into())]);
    sheet(
        "model-list",
        div()
            .flex()
            .flex_col()
            .pb_2()
            .child(div().px_4().py_2().font_weight(FontWeight::MEDIUM).child(title))
            .child(rows),
        MENU_PRIORITY,
        Rc::new(act(cx, |this, window, cx| {
            this.close_model_picker(window, cx);
        })),
    )
}

/// The models of `offers`, a row each: the agent's mark, the name, what it costs where that is known, and a check on the
/// `current` one.
fn rows(offers: &Offers, current: Option<&str>, picker: &Picker, narrow: bool, cx: &Context<Root>) -> AnyElement {
    let agent = picker.agent;
    let current = offers.place(current);
    let rows: Vec<Div> = (offers.models.iter().enumerate())
        .map(|(i, model)| {
            let selector = format!("{agent}-model-option-{}", model.value);
            let (lit, picked) = (model.value.clone(), model.value.clone());
            let price = model.price.map(|price| {
                let words = price.words();
                let selector = format!("{agent}-model-price-{}", model.value);
                let said = format!("{selector}:{words}");
                div()
                    .debug_selector(move || selector.clone())
                    .flex_none()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(div().debug_selector(move || said.clone()).child(words))
            });
            let row = div()
                // By the model, not its place: a press let go once the list came anew is not a click on another.
                .id(format!("model-{}", model.value))
                .debug_selector(move || selector.clone())
                .h(px(if narrow { 44. } else { 36. }))
                .flex()
                .items_center()
                .gap_2()
                .px(px(10.))
                .rounded(px(RADIUS_LG))
                .cursor_pointer()
                .when(picker.highlight.as_ref() == Some(&model.value), |b| {
                    b.bg(selected_bg(SURFACE_RAISED()))
                        .text_color(selected_fg(FOREGROUND()))
                })
                .on_mouse_move(cx.listener(move |this, _, _, cx| this.light_model(&lit, cx)))
                .on_click(cx.listener(move |this, _, window, cx| this.pick_model(&picked, window, cx)))
                .children(mark_of(agent, 16.))
                .child(div().flex_1().min_w_0().truncate().child(model.name.clone()))
                .children(price)
                .child(
                    div()
                        .flex_none()
                        .size_4()
                        .when(current == Some(i), |b| b.child(icon("check", 16., FOREGROUND()))),
                );
            // The title is in the first of them: a row is its place in what scrolls.
            let more = i > 0 && i == offers.top;
            div()
                .flex_none()
                .flex()
                .flex_col()
                .when(more, |b| {
                    b.child(
                        div()
                            .px(px(10.))
                            .pt_2()
                            .pb_1()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text("settings-more-models")),
                    )
                })
                .child(row)
        })
        .collect();
    focus_ring::watch_pointer(div())
        .id("model-rows")
        .debug_selector(move || format!("{agent}-model-list"))
        .max_h(touch::at_most(HEIGHT, 120.))
        .scroll_down()
        .track_scroll(&picker.scroll)
        .p(px(6.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .text_color(FOREGROUND())
        .tw_text_sm()
        .children(rows)
        .scrollbars()
        .handle(&picker.scroll)
        .into_any_element()
}
