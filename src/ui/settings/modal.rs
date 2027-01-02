// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The settings in a dialog over the screen they are opened from (the trial feature settings-modal,
//! 4rtofl/Gasho.Epic#1143, Gasho Canary's alone): that screen stays the one shown ([`Live::route`]), so that closing
//! them shows it as it was. On a wide window the categories are beside what the one picked holds; on a narrow one, and
//! on a device used by touch, the two take turns in the whole window. What they hold is drawn by [`super`], without its
//! cards ([`trial::SETTINGS_MODAL`]).
//!
//! [`trial::SETTINGS_MODAL`]: super::super::trial::SETTINGS_MODAL

use gasho_gpui::i18n;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, Focusable, FontWeight, MouseButton, MouseMoveEvent,
    MouseUpEvent, Point, Window, canvas, deferred, div, prelude::*, px, rgba, transparent_black,
};

pub(super) use self::model_picker::Picker;
use super::nav::{self, Row};
use super::{Category, PRIORITY, Page, SettingsField, language, logs, machines, scrolled_page, sections};
use crate::ui::anim::HoverColorsExt;
use crate::ui::dialogs::BACKDROP;
use crate::ui::icons::icon;
use crate::ui::input::TextInput;
use crate::ui::scrollbar::ScrollbarsExt;
use crate::ui::sidebar::devices_badge;
use crate::ui::tab_stops::{BUTTON_KEYS, act, pressable, reveal, round_until};
use crate::ui::theme::{
    AMBER_200, AMBER_400, FOREGROUND, MUTED_FG, RADIUS_2XL, RADIUS_LG, SURFACE, SURFACE_HOVER, SURFACE_RAISED,
    TwShadow, TwText, alpha, border, rgb, row_hover_bg, selected_bg, selected_fg,
};
use crate::ui::touch::ScrollsDown as _;
use crate::ui::trial::open_setup_over;
use crate::ui::{Root, Route, Screen, enter, focus_ring, info_tip, touch, window_controls};

pub(in crate::ui) mod defaults;
mod model_picker;
mod prices;
#[cfg(all(test, target_os = "linux"))]
mod tests;

/// 60rem and 46rem, or as large as the window leaves.
const WIDTH: f32 = 960.;
const HEIGHT: f32 = 736.;
/// How wide the categories are beside what they hold.
const CATEGORIES: f32 = 232.;
/// How high the title and the close button are, which do not scroll: as the top bar of a narrow window.
const BAR: f32 = crate::ui::sidebar::TOP_BAR;
/// The stop of the close button.
const CLOSE: &str = "settings-modal-close";

/// The dialog the settings are in, which [`Root`] keeps as it does the others.
#[derive(Default)]
pub(in crate::ui) struct Modal {
    open: bool,
    /// The category drawn last while they are open, which the scroll is of.
    drawn: Option<Category>,
    /// What had the focus as they opened, from the first time they are drawn until they are closed and it has the focus
    /// again.
    opener: Option<FocusHandle>,
}

impl Root {
    pub(in crate::ui) fn settings_modal_open(&self) -> bool {
        self.settings_modal.open && matches!(self.screen, Screen::Connected(_))
    }

    /// Before the screen `route` is gone to: the settings open over the one shown, which stays (true), and give way to
    /// any other.
    pub(in crate::ui) fn go_over(&mut self, route: &Route, cx: &mut Context<Self>) -> bool {
        if *route != Route::Settings {
            // One that takes the place of a screen gone, as a session removed, changes only what is behind them.
            if !self.replace_moves {
                self.close_settings(cx);
            }
            return false;
        }
        let update = matches!(&self.screen, Screen::Connected(live) if devices_badge(live).is_some());
        self.change_settings(cx, |settings| settings.nav.open(None));
        let opens = !self.settings_modal_open();
        if opens {
            self.settings_modal.open = true;
            self.settings_modal.drawn = None;
            self.top_of_settings(cx);
            self.set_settings_field(SettingsField::Query, "", cx);
            self.popover = None;
            self.sidebar_view.as_mut(cx).close_menus();
            info_tip::close(cx);
        }
        open_setup_over(self, cx);
        // What there is to do first, where there is an update: the list of the machines, else the first category.
        if update {
            self.show_machines(cx);
        } else {
            self.open_machine(None, cx);
        }
        self.sync_logs(cx);
        self.plugin_fields(cx);
        cx.notify();
        true
    }

    pub(in crate::ui) fn close_settings(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.settings_modal.open) {
            self.change_settings(cx, |settings| settings.picker = None);
            self.open_machine(None, cx);
            self.sync_logs(cx);
            cx.notify();
        }
    }

    /// What a category holds back at its top, and the keyboard of a device used by touch away until a field is touched,
    /// as [`Root::top_of_page`] does for the screens.
    fn top_of_settings(&self, cx: &mut Context<Self>) {
        self.settings_page(cx).scroll.set_offset(Point::default());
        if touch::on() {
            let message = self.message_box(cx);
            for input in self.inputs.iter().chain([&message]) {
                input.update(cx, |input, _| input.set_touched(false));
            }
            self.overlay.update(cx, |overlay, cx| overlay.untouched(cx));
            self.launch.untouched(cx);
            self.settings_untouched(cx);
        }
    }

    fn settings_inputs<'a>(&'a self, cx: &'a App) -> impl Iterator<Item = &'a Entity<TextInput>> + use<'a> {
        let settings = self.settings.read(cx);
        SettingsField::ALL
            .into_iter()
            .map(|field| &settings.fields[field])
            .chain(self.plugins_page(cx).setting_inputs(&settings.page))
            .chain(settings.page.orchestration.fields())
            .chain(language::field(self, cx))
            .chain(logs::field(self, cx))
    }

    /// Whether a control or a field of the settings has the focus.
    fn settings_focused(&self, window: &Window, cx: &App) -> bool {
        self.settings_page(cx).focused(window)
            || (self.settings_inputs(cx)).any(|input| input.read(cx).focus_handle(cx).is_focused(window))
    }

    /// Before each drawing: the window's own keys are theirs as they open, and what had the focus has it again once
    /// they closed, but where what they closed for took it.
    pub(in crate::ui) fn sync_settings_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_monitor(cx);
        self.sync_logs(cx);
        let category = self.settings_page(cx).category();
        let left = self.focus.is_focused(window) || self.settings_focused(window, cx);
        let covered = self.dialog_open(cx) || self.palette_open(cx);
        let modal = &mut self.settings_modal;
        if !modal.open {
            if let Some(opener) = modal.opener.take().filter(|_| left) {
                // Where the opener is gone too, the screen finds its own field from here.
                window.focus(&self.focus, cx);
                if self.detail_ref().is_some_and(|detail| detail.viewing()) {
                    // An image or a file open over the window is not drawn while they are open: its controls are there
                    // again once the frame being drawn is.
                    let root = cx.weak_entity();
                    window.defer(cx, move |window, cx| {
                        root.update(cx, |root, cx| root.focus_back(&opener, window, cx)).ok();
                    });
                } else {
                    self.focus_back(&opener, window, cx);
                }
            }
            return;
        }
        let another = std::mem::replace(&mut modal.drawn, category) != category;
        if modal.opener.is_none() {
            modal.opener = Some(window.focused(cx).unwrap_or_else(|| self.focus.clone()));
            window.focus(&self.focus, cx);
        }
        if another || covered {
            self.change_settings(cx, |settings| settings.picker = None);
        }
        if another {
            self.top_of_settings(cx);
        }
    }

    /// Esc, once no dialog is open over the settings: whether they took it.
    pub(in crate::ui) fn escape_settings_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.settings_modal_open() {
            return false;
        }
        if self.close_model_picker(window, cx) {
            return true;
        }
        // The IME's own, if it did not take it.
        if self.settings_inputs(cx).any(|input| input.read(cx).is_composing()) {
            return true;
        }
        let renaming = self.settings_page(cx).renaming.is_some();
        if self.escape_settings_field(window, cx) {
            if renaming {
                // The heading has its name back: the next Esc closes them.
                self.cancel_heading_rename(cx);
            }
        } else if !language::leave_field(self, window, cx)
            && !logs::leave_field(self, window, cx)
            && !self.escape_orchestration(window, cx)
        {
            self.close_settings(cx);
        }
        true
    }

    /// Takes Tab (Shift+Tab `back`) round the controls and the fields of the settings alone, as the dialogs do: whether
    /// they did.
    pub(in crate::ui) fn tab_settings_modal(
        &mut self,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.settings_modal_open() || self.dialog_open(cx) || self.palette_open(cx) || self.menu.is_some() {
            return false;
        }
        self.close_model_picker(window, cx);
        round_until(back, window, cx, |window, cx| {
            self.settings_focused(window, cx) || super::super::trial::plugin_notice_focused(self, window, cx)
        });
        let stops = &self.settings_page(cx).stops;
        let field = || stops.holding(&window.focused(cx)?, window);
        if let Some(stop) = stops.focused_stop(window).or_else(field) {
            reveal(stop.bounds(), &stop.within);
        }
        focus_ring::moved_by_key(window, cx);
        self.write_heading_tabbed(window, cx);
        true
    }
}

/// The settings over the window, while they are open.
pub(in crate::ui) fn render(root: &Root, page: &Page, cx: &Context<Root>) -> Option<AnyElement> {
    if !root.settings_modal_open() {
        return None;
    }
    let rows = nav::categories(
        page.live,
        page.size,
        page.notify,
        page.ctrl_enter_send,
        Some(language::summary(page.language)),
    );
    let shown = page.settings.nav.shown(&rows, page.narrow);
    let column = || div().flex().flex_col().min_h_0();
    let held = if page.narrow {
        let (front, held) = match shown {
            Some(row) => {
                let list = act(cx, |this, _, cx| this.settings_list(cx));
                let focus = page.settings.stops.get("settings-to-list", cx);
                let back = machine_back(page, row.id, cx).unwrap_or_else(|| {
                    nav::back("settings-to-list", i18n::text("settings-title").into(), &focus, list).into_any_element()
                });
                (back, holds(page, row.id, cx))
            }
            None => (
                title().into_any_element(),
                categories(page, &rows, None, cx).into_any_element(),
            ),
        };
        column().flex_1().child(bar(Some(front), page, cx)).child(held)
    } else {
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(
                column()
                    .flex_none()
                    .w(px(CATEGORIES))
                    .border_r_1()
                    .border_color(border())
                    .child(div().flex_none().h(px(BAR)).flex().items_center().px_4().child(title()))
                    .child(categories(page, &rows, shown.map(|row| row.id), cx)),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(bar(shown.and_then(|row| machine_back(page, row.id, cx)), page, cx))
                    .children(shown.map(|row| holds(page, row.id, cx))),
            )
    };
    Some(over(held, page.narrow, cx))
}

/// The panel that holds `held`, over the window dimmed: a press there closes them. It fills the window where it is
/// `full`.
fn over(held: Div, full: bool, cx: &Context<Root>) -> AnyElement {
    let (frame, face) = if full {
        (div().size_full(), div().bg(SURFACE()))
    } else {
        (
            div().w(px(WIDTH)).h(px(HEIGHT)).max_w_full().max_h_full(),
            div()
                .rounded(px(RADIUS_2XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE())
                .shadow(TwShadow::Xl2.layers()),
        )
    };
    let panel = focus_ring::watch_pointer(held)
        .id("settings-modal")
        .debug_selector(|| "settings-modal".into())
        .occlude()
        .overflow_hidden()
        .when(!full, |b| {
            // The face draws the border: this keeps its place.
            b.rounded(px(RADIUS_2XL)).border_1().border_color(transparent_black())
        })
        .text_color(FOREGROUND())
        .tw_text_sm()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                // Pressed on none of its controls, the one that had the keys gives them up, as on a screen.
                if !window.default_prevented() {
                    window.focus(&this.focus, cx);
                }
            }),
        );
    let overlay = div()
        .id("settings-modal-overlay")
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .when(!full, |b| b.p_4())
        // Clear of the window's buttons, which are drawn over all the rest.
        .when(!full && window_controls::shown(), |b| {
            b.py(px(window_controls::HEIGHT + 8.))
        })
        // …and of the three buttons of macOS, at the window's top left.
        .when(!full && crate::ui::traffic_lights::over_window(), |b| {
            b.py(px(crate::ui::traffic_lights::ROW + 8.))
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                // As beside a dialog, the bubble of an 「i」 closes first, alone.
                if !info_tip::pressed_away(cx) {
                    this.close_settings(cx);
                }
            }),
        )
        .child(follow_item(cx))
        .child(enter::panel(
            "settings-modal-enter",
            frame.flex().flex_col(),
            face,
            panel,
        ));
    let ground = if full { SURFACE() } else { rgba(BACKDROP) };
    deferred(enter::backdrop(
        "settings-modal-backdrop",
        touch::to_edges(overlay, px(0.)),
        ground,
    ))
    .with_priority(PRIORITY)
    .into_any_element()
}

/// Follows the item of the sidebar, or the candidate of a role, dragged in its order wherever the mouse goes: the
/// settings keep the mouse from the window under them, which follows it otherwise.
fn follow_item(cx: &Context<Root>) -> impl IntoElement + use<> {
    let (moved, released) = (cx.entity(), cx.entity());
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase.bubble() {
                    moved.update(cx, |this, cx| {
                        this.drag_sidebar_item(event.position, cx);
                        this.drag_candidate(event.position, cx);
                    });
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase.bubble() && event.button == MouseButton::Left {
                    released.update(cx, |this, cx| {
                        this.release_sidebar_item(cx);
                        this.release_candidate(cx);
                    });
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// 「‹ 端末」, over the page of a machine.
fn machine_back(page: &Page, at: Category, cx: &Context<Root>) -> Option<AnyElement> {
    (at == Category::Devices).then(|| machines::back(page, cx)).flatten()
}

fn title() -> Div {
    div()
        .tw_text_lg()
        .font_weight(FontWeight::SEMIBOLD)
        .child(i18n::text("settings-title"))
}

/// The top of what stays as the rest scrolls: `front`, and the button that closes them at its right end.
fn bar(front: Option<AnyElement>, page: &Page, cx: &Context<Root>) -> Div {
    let close = pressable(
        div()
            .id(CLOSE)
            .debug_selector(|| CLOSE.into())
            .size_8()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_LG))
            .cursor_pointer()
            .hover_now(|b| b.bg(SURFACE_HOVER()))
            .child(icon("x", 16., MUTED_FG())),
        &page.settings.stops.get(CLOSE, cx),
        BUTTON_KEYS,
        Some(act(cx, |this, _, cx| this.close_settings(cx))),
    );
    div()
        .flex_none()
        .h(px(BAR))
        .flex()
        .items_center()
        .px_4()
        .children(front)
        .child(div().ml_auto().child(close))
        // Left of the window's buttons, which are drawn over all the rest.
        .when(page.narrow && window_controls::shown(), |b| {
            b.pr(px(window_controls::WIDTH))
        })
        // Right of the three buttons of macOS.
        .when(page.narrow && crate::ui::traffic_lights::over_window(), |b| {
            b.pl(px(crate::ui::traffic_lights::ROOM))
        })
}

/// 「設定を探す」 and the categories it finds, `at` the one shown beside them: an icon and a name each.
fn categories(page: &Page, rows: &[Row], at: Option<Category>, cx: &Context<Root>) -> Div {
    let query = nav::query(page.fields, cx);
    let found = nav::search(rows, &query);
    div()
        .debug_selector(|| "settings-modal-categories".into())
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().flex_none().px_3().child(nav::search_field(page.fields, cx)))
        .child(
            div()
                .id("settings-modal-list")
                .flex_1()
                .min_h_0()
                .scroll_down()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .px_3()
                        .pb_3()
                        .children(
                            nav::groups(&found, !query.trim().is_empty())
                                .into_iter()
                                .map(|(title, rows)| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.))
                                        .children(title.map(|title| {
                                            div()
                                                .px(px(10.))
                                                .pb_1()
                                                .tw_text_xs()
                                                .text_color(MUTED_FG())
                                                .child(i18n::text(title))
                                        }))
                                        .children(
                                            rows.into_iter().map(|row| category(row, at == Some(row.id), page, cx)),
                                        )
                                }),
                        )
                        .when(found.is_empty(), |b| b.child(nav::none_found().px(px(10.)))),
                )
                .scrollbars(),
        )
}

/// 「更新」, that some are out.
fn update_badge(text: String) -> Div {
    div()
        .debug_selector(|| "settings-update-badge".into())
        .flex_none()
        .px(px(7.))
        .rounded_full()
        .bg(alpha(rgb(AMBER_400), 0x29))
        .text_color(rgb(AMBER_200))
        .text_size(px(11.))
        .line_height(px(18.))
        .child(text)
}

fn category(row: &Row, on: bool, page: &Page, cx: &Context<Root>) -> AnyElement {
    let (id, name, selector) = (row.id, row.name.clone(), row.name.clone());
    let color = if on { selected_fg(FOREGROUND()) } else { MUTED_FG() };
    let two_lines = id == Category::Language && !row.value.is_empty();
    let label = if two_lines {
        let value_selector = row.value.clone();
        div().flex_1().min_w_0().child(div().truncate().child(name)).child(
            div()
                .debug_selector(move || format!("settings-category-value:{value_selector}"))
                .truncate()
                .text_size(px(11.))
                .line_height(px(16.))
                .font_weight(FontWeight::NORMAL)
                .text_color(MUTED_FG())
                .child(row.value.clone()),
        )
    } else {
        div().flex_1().min_w_0().truncate().child(name)
    };
    pressable(
        div()
            .id(("settings-category", id as usize))
            .debug_selector(move || format!("settings-category:{selector}"))
            .when_else(
                two_lines,
                |b| {
                    if page.narrow {
                        b.min_h(px(52.)).py(px(6.))
                    } else {
                        b.min_h(px(44.)).py_1()
                    }
                },
                |b| b.h(px(if page.narrow { 44. } else { 36. })),
            )
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(10.))
            .rounded(px(RADIUS_LG))
            .cursor_pointer()
            .when(on, |b| {
                b.bg(selected_bg(SURFACE_RAISED())).font_weight(FontWeight::MEDIUM)
            })
            .hover_now(|b| if on { b } else { b.bg(row_hover_bg(SURFACE_HOVER())) })
            .child(icon(row.icon, 16., color))
            .child(label.when(on, |b| b.text_color(color)))
            .children(
                (id == Category::Devices)
                    .then(|| devices_badge(page.live))
                    .flatten()
                    .map(update_badge),
            )
            .when(page.narrow, |b| b.child(icon("chevron-right", 16., MUTED_FG()))),
        &page.settings.stops.get(nav::category_stop(id), cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.pick_settings_category(id, cx))),
    )
}

/// How wide the rows of a section are on `page`: the panel, less its border, the categories beside them, and the
/// paddings of the page and of the section.
pub(super) fn section_width(page: &Page) -> f32 {
    let window = page.sidebar.window_width;
    if page.narrow {
        window.min(768.) - 32.
    } else {
        WIDTH.min(window - 32.) - 2. - CATEGORIES - 16. - 32.
    }
}

/// What the category `id` holds, a line between its sections.
fn holds(page: &Page, id: Category, cx: &Context<Root>) -> AnyElement {
    match id {
        Category::Monitor => return page.root.monitor.read(cx).place(),
        Category::Logs => return page.root.logs.read(cx).place(),
        _ => {}
    }
    let items = sections(page, id, cx)
        .into_iter()
        .enumerate()
        .map(|(i, item)| item.when(i > 0, |b| b.border_t_1().border_color(border())))
        .collect();
    // Where the dialog fills the window it has no round corners.
    let (pad, radius) = if page.narrow {
        ((0., 0.), 0.)
    } else {
        ((8., 0.), RADIUS_2XL)
    };
    let held = scrolled_page(("settings-modal-page", id as usize), page, pad, 0., items, 0);
    div()
        .debug_selector(|| "settings-modal-page".into())
        .flex_1()
        .min_h_0()
        .flex()
        .child(held.inside_corners(0., radius, 1.))
        .into_any_element()
}
