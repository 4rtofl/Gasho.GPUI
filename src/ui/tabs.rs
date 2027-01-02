// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's tabs (`AnimatedTabs`, `components/ui/animated-tabs.tsx`): egpui's, a bar of tabs that picks one, with a
//! pill under the one picked that slides to the next one picked.
//!
//! Its pill look as tabs that switch a panel (`AnimatedTabList`, `components/ui/animated-tab-list.tsx`) is
//! [`animated_tab_list`]: round tabs with a count beside their names, which ← → Home End move between.

use crate::ui::theme::{HIGHLIGHT, rgb, selected_bg, selected_fg};
use egpui::{AnimatedTabs, AnimatedTabsVariant, TabItem};
use gpui::{ElementId, FocusHandle, SharedString, div, prelude::*, px, transparent_black};

use super::gauge::Pick;
use super::theme::{
    EMERALD_400, FOREGROUND, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_XL, RING, SURFACE, TwText, alpha, border,
};

/// A bar of `tabs` over the whole width (gasho-web's are in a block, where the bar's `self-start` does nothing), `at`
/// the one picked (none of them where none is), `pick` picking another (none while it cannot be changed). With `focus`,
/// the tab picked takes it (gasho-web's radios, `tabIndex` 0 on the one picked), and ← → Home End pick another, which
/// takes it then; without, its tabs take no focus.
pub(super) fn animated_tabs(
    id: &'static str,
    tabs: Vec<SharedString>,
    at: Option<usize>,
    pick: Option<Pick>,
    focus: Option<&FocusHandle>,
) -> AnimatedTabs {
    let items = (tabs.into_iter().enumerate()).map(|(i, label)| TabItem::new(i.to_string(), label));
    tab_bar(id, items.collect(), at, pick, focus)
}

/// [`animated_tabs`] of `items`, whose ids are their places among them.
pub(super) fn tab_bar(
    id: impl Into<ElementId>,
    items: Vec<TabItem>,
    at: Option<usize>,
    pick: Option<Pick>,
    focus: Option<&FocusHandle>,
) -> AnimatedTabs {
    let bar = AnimatedTabs::new(id)
        .tabs(items)
        // An id no tab has, where none is picked.
        .active_tab(at.map_or_else(|| "none".to_owned(), |at| at.to_string()))
        .on_change(move |tab, window, cx| {
            if let (Some(pick), Ok(i)) = (&pick, tab.parse::<usize>())
                && at != Some(i)
            {
                pick(&i, window, cx);
            }
        })
        .render_content(false)
        .wrap(true)
        .bar_style(|bar| bar.self_stretch())
        .metrics(|m| {
            m.bar_radius = px(RADIUS_XL);
            m.bar_padding = 4.;
            m.bar_gap = 4.;
            m.tab_radius = px(RADIUS_LG);
            m.tab_height = Some(32.);
            m.tab_padding_x = 14.;
            m.text_size = Some(14.);
            m.line_height = Some(20.);
            // gasho-web's `focus-visible:ring-2 ring-ring/50`.
            m.focus_ring_width = 2.;
            m.focus_ring_offset = 0.;
        })
        .colors(|c| {
            c.bar_background = SURFACE().into();
            c.bar_border = border().into();
            c.indicator = PRIMARY().into();
            c.indicator_border = transparent_black();
            c.indicator_shadow = Vec::new();
            c.text = MUTED_FG().into();
            c.text_hover = FOREGROUND().into();
            c.text_active = PRIMARY_FG().into();
            c.focus_ring = alpha(RING(), 0x80).into();
        });
    match focus {
        Some(focus) => bar.focus_handle(focus),
        None => bar.focusable(false),
    }
}

/// A tab of [`animated_tab_list`]: its name, and a count beside it, in the accent while it is not 0 where `accent`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ListTab {
    pub(super) label: SharedString,
    pub(super) count: Option<usize>,
    pub(super) accent: bool,
}

/// A bar of round `tabs` that switch a panel, `at` the one picked, `pick` picking another. With `focus`, the tab picked
/// takes it (`tabIndex={on ? 0 : -1}`), and ← → Home End pick the next, the last, the first and the last of them, which
/// takes it then.
pub(super) fn animated_tab_list(
    id: &'static str,
    tabs: Vec<ListTab>,
    at: usize,
    pick: Pick,
    focus: Option<&FocusHandle>,
) -> AnimatedTabs {
    let items = (tabs.into_iter().enumerate()).map(|(i, tab)| {
        let item = TabItem::new(i.to_string(), tab.label);
        match tab.count {
            Some(count) => item.trailing(
                div()
                    .tw_text_xs()
                    .tabular_nums()
                    .text_color(rgb(count_color(count, tab.accent)))
                    .child(count.to_string()),
            ),
            None => item,
        }
    });
    // `relative flex h-[30px] items-center rounded-full px-3.5 text-[13px]` tabs in a `gap-0.5 rounded-full p-[3px]` bar.
    let bar = AnimatedTabs::new(id)
        .variant(AnimatedTabsVariant::Pill)
        .tabs(items)
        .active_tab(at.to_string())
        .on_change(move |tab, window, cx| {
            if let Ok(i) = tab.parse::<usize>() {
                pick(&i, window, cx);
            }
        })
        .render_content(false)
        .metrics(|m| {
            m.bar_radius = px(9999.);
            m.bar_padding = 3.;
            m.bar_gap = 2.;
            m.tab_radius = px(9999.);
            m.tab_height = Some(30.);
            m.tab_padding_x = 14.;
            m.text_size = Some(13.);
            // gasho-web's `focus-visible:ring-2 ring-ring/50`.
            m.focus_ring_width = 2.;
            m.focus_ring_offset = 0.;
        })
        .colors(|c| {
            c.bar_background = SURFACE().into();
            c.bar_border = border().into();
            c.indicator = selected_bg(HIGHLIGHT()).into();
            c.indicator_border = transparent_black();
            c.indicator_shadow = Vec::new();
            c.text = MUTED_FG().into();
            c.text_hover = FOREGROUND().into();
            c.text_active = selected_fg(FOREGROUND()).into();
            c.focus_ring = alpha(RING(), 0x80).into();
        });
    match focus {
        Some(focus) => bar.focus_handle(focus),
        None => bar.focusable(false),
    }
}

/// A tab's count's color: the accent while it is not 0 where `accent`, muted otherwise.
fn count_color(count: usize, accent: bool) -> gpui::Rgba {
    if accent && count > 0 {
        rgb(EMERALD_400)
    } else {
        MUTED_FG()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gasho_gpui::i18n::{ARABIC, use_language_on_this_thread};
    use gpui::{Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext, Window, point};

    use super::*;
    use crate::ui::reading;

    /// Three tabs, the second picked, and what was picked of them; with `focus`, the round tabs that switch a panel.
    struct Bar {
        at: usize,
        picked: Rc<RefCell<Vec<usize>>>,
        focus: Option<FocusHandle>,
    }

    impl Render for Bar {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let picked = self.picked.clone();
            let me = cx.weak_entity();
            let pick: Pick = Rc::new(move |&i, _, cx| {
                picked.borrow_mut().push(i);
                me.update(cx, |bar, cx| {
                    bar.at = i;
                    cx.notify();
                })
                .ok();
            });
            let tabs = ["標準", "低い", "高い"];
            let bar = match &self.focus {
                Some(focus) => {
                    let tabs = tabs.map(|label| ListTab {
                        label: label.into(),
                        count: Some(1),
                        accent: false,
                    });
                    animated_tab_list("tabs", tabs.to_vec(), self.at, pick, Some(focus))
                }
                None => animated_tabs("tabs", tabs.map(Into::into).to_vec(), Some(self.at), Some(pick), None),
            };
            div()
                .p_10()
                .w(px(400.))
                .child(div().debug_selector(|| "bar".into()).child(reading::keys_along(bar)))
        }
    }

    fn bar(focused: bool, app: &mut TestAppContext) -> (Entity<Bar>, &mut VisualTestContext) {
        let (bar, cx) = app.add_window_view(|_, cx| Bar {
            at: 1,
            picked: Rc::default(),
            focus: focused.then(|| cx.focus_handle().tab_stop(true)),
        });
        cx.run_until_parked();
        (bar, cx)
    }

    fn picked(bar: &Entity<Bar>, cx: &mut VisualTestContext) -> Vec<usize> {
        bar.read_with(cx, |bar, _| bar.picked.borrow().clone())
    }

    #[gpui::test]
    fn a_click_picks_a_tab_by_its_place_and_not_the_one_picked_already(app: &mut TestAppContext) {
        let (bar, cx) = bar(false, app);
        // Inside the bar's border and padding.
        let bounds = cx.debug_bounds("bar").expect("the bar");
        let first = point(bounds.left() + px(1. + 4. + 10.), bounds.center().y);
        cx.simulate_click(first, Modifiers::none());
        cx.run_until_parked();
        cx.simulate_click(first, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(picked(&bar, cx), [0]);
    }

    #[gpui::test]
    fn the_keys_pick_the_next_tab_round_the_ends_and_the_focus_goes_with_it(app: &mut TestAppContext) {
        let (bar, cx) = bar(true, app);
        let focus = bar.read_with(cx, |bar, _| bar.focus.clone().expect("given"));
        cx.update(|window, cx| window.focus(&focus, cx));
        cx.run_until_parked();
        for keys in ["right", "right", "left", "home", "end"] {
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            assert!(cx.update(|window, _| focus.is_focused(window)), "{keys}");
        }
        assert_eq!(picked(&bar, cx), [2, 0, 2, 0, 2]);
    }

    // 4rtofl/Gasho.Epic#1310: the first tab is on the right there.
    #[gpui::test]
    fn the_keys_go_as_the_tabs_lie_on_screens_read_from_right_to_left(app: &mut TestAppContext) {
        use_language_on_this_thread(&ARABIC);
        reading::read_from_right(true);
        let (bar, cx) = bar(true, app);
        let focus = bar.read_with(cx, |bar, _| bar.focus.clone().expect("given"));
        cx.update(|window, cx| window.focus(&focus, cx));
        cx.run_until_parked();
        for keys in ["left", "left", "right", "home", "end"] {
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
        }
        assert_eq!(picked(&bar, cx), [2, 0, 2, 0, 2]);
    }

    #[test]
    fn a_count_is_in_the_accent_only_where_it_is_not_0_and_the_tab_asks_for_it() {
        assert_eq!(count_color(2, true), rgb(EMERALD_400));
        assert_eq!(count_color(0, true), MUTED_FG());
        assert_eq!(count_color(2, false), MUTED_FG());
    }
}
