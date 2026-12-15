// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's combobox (`ComboboxList`, `components/ui/combobox-list.tsx`, after EasyUI's Combobox): a search box over
//! a list of options, whose one highlight glides to the option ↑/↓ or the pointer moves to, with what was typed
//! underlined where an option's name holds it. Picking an option runs an action, which one option at a time may be busy
//! with; while it is, none can be picked. Where the OS asks for less motion, the highlight goes at once.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use std::time::Instant;

use gasho_gpui::motion::{Spring, Tween};
use gpui::{
    AnyElement, App, Bounds, Div, ElementId, Entity, FontWeight, GlobalElementId, HighlightStyle, InspectorElementId,
    KeyDownEvent, LayoutId, Pixels, Position, ScrollHandle, SharedString, Stateful, Style, StyledText, UnderlineStyle,
    Window, div, fill, prelude::*, px,
};

use super::anim::{Course, Timing, motion_reduced};
use super::fonts::mono_text;
use super::icons::icon;
use super::input::TextInput;
use super::scrollbar::ScrollbarsExt;
use super::theme::{BACKGROUND, FOREGROUND, MONO, MUTED_FG, RADIUS_LG, RADIUS_XL, SURFACE_RAISED, TwText, border};

/// One option of a combobox: what picking it gives, its name, a line under it, and a word on its right.
pub(super) struct ComboOption {
    pub(super) value: SharedString,
    pub(super) label: SharedString,
    pub(super) description: Option<SharedString>,
    pub(super) aside: Option<SharedString>,
}

/// Where in `text` `query` (lowercased) first is, case ignored (gasho-web's `Highlight`).
fn matched(text: &str, query: &str) -> Option<Range<usize>> {
    if query.is_empty() {
        return None;
    }
    text.char_indices().find_map(|(start, _)| {
        let mut rest = text[start..]
            .char_indices()
            .flat_map(|(at, c)| c.to_lowercase().map(move |lower| (at + c.len_utf8(), lower)));
        let mut end = start;
        for wanted in query.chars() {
            let (after, lower) = rest.next()?;
            if lower != wanted {
                return None;
            }
            end = start + after;
        }
        Some(start..end)
    })
}

/// How the match is underlined (`underline decoration-muted-foreground`): gpui puts the line where the font has it, as
/// `underline-offset-[3px]` cannot be had.
fn underline() -> HighlightStyle {
    HighlightStyle {
        underline: Some(UnderlineStyle {
            thickness: px(1.),
            color: Some(MUTED_FG().into()),
            wavy: false,
        }),
        ..HighlightStyle::default()
    }
}

/// What picking an option does, given its value.
type Pick = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
/// What moving the highlight to the option at an index does.
type Move = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A combobox over `options`, its search box `search` (made with [`TextInput::search`]), saying `empty` when none
/// matches, its list scrolled by `scroll`. The owner keeps which option is active, as `on_move` tells it.
#[derive(IntoElement)]
pub(super) struct ComboboxList {
    id: ElementId,
    search: Entity<TextInput>,
    options: Vec<ComboOption>,
    active: usize,
    blocked: bool,
    busy: Option<(SharedString, AnyElement)>,
    empty: SharedString,
    scroll: ScrollHandle,
    on_move: Move,
    on_pick: Pick,
}

pub(super) fn combobox_list(
    id: impl Into<ElementId>,
    search: &Entity<TextInput>,
    options: Vec<ComboOption>,
    empty: impl Into<SharedString>,
    scroll: &ScrollHandle,
    on_move: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_pick: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
) -> ComboboxList {
    ComboboxList {
        id: id.into(),
        search: search.clone(),
        options,
        active: 0,
        blocked: false,
        busy: None,
        empty: empty.into(),
        scroll: scroll.clone(),
        on_move: Rc::new(on_move),
        on_pick: Rc::new(on_pick),
    }
}

impl ComboboxList {
    /// The option at `active` among those that match is highlighted (the last one, past the end).
    pub(super) fn active(mut self, active: usize) -> Self {
        self.active = active;
        self
    }

    /// Something is under way: none can be picked, and the option whose value is `row`'s, if any, shows `row`'s
    /// spinner in place of its word on the right.
    pub(super) fn busy(mut self, row: Option<(SharedString, AnyElement)>) -> Self {
        self.blocked = true;
        self.busy = row;
        self
    }
}

impl RenderOnce for ComboboxList {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = self.search.read(cx).text().trim().to_lowercase();
        let items: Vec<ComboOption> = self
            .options
            .into_iter()
            .filter(|o| {
                query.is_empty()
                    || [Some(&o.label), o.description.as_ref()]
                        .into_iter()
                        .flatten()
                        .any(|s| s.to_lowercase().contains(&query))
            })
            .collect();
        let n = items.len();
        let active = self.active.min(n.saturating_sub(1));
        let blocked = self.blocked;
        let (busy_value, mut spinner) = self.busy.unzip();
        let values: Rc<[SharedString]> = items.iter().map(|o| o.value.clone()).collect();
        let spot = Spot::default();
        // The rows as drawn last, for ↑/↓ to scroll the one they go to into view.
        let drawn: Rc<RefCell<Vec<Bounds<Pixels>>>> = Rc::default();
        let keys = {
            let (search, values, drawn, scroll) =
                (self.search.clone(), values.clone(), drawn.clone(), self.scroll.clone());
            let (on_move, on_pick) = (self.on_move.clone(), self.on_pick.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if n == 0 || search.read(cx).is_composing() {
                    return;
                }
                let to = match event.keystroke.key.as_str() {
                    "down" => (active + 1) % n,
                    "up" => (active + n - 1) % n,
                    "home" => 0,
                    "end" => n - 1,
                    "enter" => {
                        cx.stop_propagation();
                        if !blocked {
                            on_pick(&values[active], window, cx);
                        }
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                // The highlight is the list's first child.
                if let Some(row) = drawn.borrow().get(to + 1) {
                    scroll_into_view(&scroll, *row);
                }
                on_move(to, window, cx);
            }
        };
        let rows = items.into_iter().enumerate().map(|(i, o)| {
            let (on_move, on_pick, value) = (self.on_move.clone(), self.on_pick.clone(), o.value.clone());
            let busy_here = busy_value.as_ref() == Some(&o.value);
            let label = match matched(&o.label, &query) {
                Some(range) => StyledText::new(o.label.clone())
                    .with_highlights([(range, underline())])
                    .into_any_element(),
                None => o.label.clone().into_any_element(),
            };
            let opacity = if blocked && !busy_here { 0.5 } else { 1. };
            let row = div()
                .id(i)
                .debug_selector(move || format!("combobox-row-{i}"))
                .relative()
                .flex()
                .items_center()
                .gap(px(10.))
                .rounded(px(RADIUS_LG))
                .px(px(10.))
                .py_2()
                .when(!blocked, |b| b.cursor_pointer())
                .map(|row| faded(row, opacity))
                .on_mouse_move(move |_, window, cx| {
                    if i != active {
                        on_move(i, window, cx);
                    }
                })
                .on_click(move |_, window, cx| {
                    if !blocked {
                        on_pick(&value, window, cx);
                    }
                })
                .child(
                    div()
                        .debug_selector(move || format!("combobox-row-{i}-text"))
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .truncate()
                                .tw_text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(FOREGROUND())
                                .child(label),
                        )
                        .when_some(o.description, |b, description| {
                            b.child(
                                div()
                                    .truncate()
                                    .font_family(MONO)
                                    .tw_text_xs()
                                    .text_color(MUTED_FG())
                                    .child(mono_text(description)),
                            )
                        }),
                )
                .map(|row| match busy_here.then(|| spinner.take()).flatten() {
                    Some(spinner) => row.child(spinner),
                    None => row.when_some(o.aside, |b, aside| {
                        b.child(
                            div()
                                .debug_selector(move || format!("combobox-row-{i}-aside"))
                                .flex_none()
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .child(aside),
                        )
                    }),
                });
            if i == active {
                Marked {
                    spot: spot.clone(),
                    child: row.into_any_element(),
                }
                .into_any_element()
            } else {
                row.into_any_element()
            }
        });
        let list = div()
            .relative()
            .p_1()
            .on_children_prepainted({
                let drawn = drawn.clone();
                move |bounds, _, _| *drawn.borrow_mut() = bounds
            })
            .when(n > 0, |b| {
                b.child(Highlight {
                    id: "highlight".into(),
                    spot: spot.clone(),
                    reduced: motion_reduced(cx),
                })
            })
            .children(rows)
            .when(n == 0, |b| {
                b.child(
                    div()
                        .debug_selector(|| "combobox-empty".into())
                        .px_3()
                        .py_6()
                        .text_center()
                        .tw_text_sm()
                        .text_color(MUTED_FG())
                        .child(self.empty),
                )
            });
        div()
            .id(self.id)
            .debug_selector(|| "combobox".into())
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(BACKGROUND())
            .capture_key_down(keys)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(border())
                    .px_3()
                    .child(icon("search", 16., MUTED_FG()))
                    .child(
                        div()
                            .debug_selector(|| "combobox-search".into())
                            .flex_1()
                            .min_w_0()
                            .h_10()
                            .flex()
                            .items_center()
                            .child(self.search),
                    ),
            )
            .child(
                div()
                    .id("list")
                    .debug_selector(|| "combobox-list".into())
                    .max_h(px(256.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(list)
                    .scrollbars()
                    .handle(&self.scroll),
            )
    }
}

/// An option's row at `opacity`: gpui does not tell the tests what opacity it draws at, so this does.
fn faded(row: Stateful<Div>, opacity: f32) -> Stateful<Div> {
    #[cfg(test)]
    tests::OPACITY.with_borrow_mut(|drawn| drawn.push(opacity));
    row.opacity(opacity)
}

/// Scrolls `scroll` so that `row`, drawn below or above what it shows, is shown 4px inside it (gasho-web's, as ↑/↓
/// move to it).
fn scroll_into_view(scroll: &ScrollHandle, row: Bounds<Pixels>) {
    let view = scroll.bounds();
    let mut offset = scroll.offset();
    if row.top() < view.top() {
        offset.y += view.top() + px(4.) - row.top();
    } else if row.bottom() > view.bottom() {
        offset.y -= row.bottom() + px(4.) - view.bottom();
    } else {
        return;
    }
    scroll.set_offset(offset);
}

/// Where the active option is laid out this frame, for the highlight to go to.
type Spot = Rc<Cell<Option<LayoutId>>>;

/// The active option, which tells the highlight where it is laid out.
struct Marked {
    spot: Spot,
    child: AnyElement,
}

impl Element for Marked {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let id = self.child.request_layout(window, cx);
        self.spot.set(Some(id));
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// The one highlight (`absolute inset-x-1 top-0 rounded-lg bg-surface-raised`), drawn before the options: its top and
/// its height go to the active option's by framer-motion's spring 520/40/0.6 ([`Spring::GLIDE`]), from where they
/// are and as fast as they go, and there at once as it is first drawn (`initial={false}`) or with less motion.
struct Highlight {
    id: ElementId,
    spot: Spot,
    reduced: bool,
}

/// The highlight's top and height as the active option is laid out at `to`, by `timing` from where they were going:
/// there at once as it is first drawn.
fn glide(was: Option<[Course; 2]>, to: [f32; 2], timing: Timing, now: Instant) -> [Course; 2] {
    match was {
        Some(mut courses) => {
            for (course, to) in courses.iter_mut().zip(to) {
                course.set(to, timing, now);
            }
            courses
        }
        None => to.map(Course::at),
    }
}

impl Element for Highlight {
    type RequestLayoutState = ();
    type PrepaintState = Option<Bounds<Pixels>>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let style = Style {
            position: Position::Absolute,
            inset: gpui::Edges {
                top: px(0.).into(),
                left: px(4.).into(),
                right: px(4.).into(),
                bottom: gpui::Length::Auto,
            },
            size: gpui::size(gpui::Length::Auto, px(0.).into()),
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let now = cx.background_executor().now();
        let id = id.expect("a highlight has an id");
        let to = self.spot.get().map(|row| window.layout_bounds(row));
        let timing: Timing = if self.reduced {
            Tween::TRANSITION.lasting(0).into()
        } else {
            Spring::GLIDE.into()
        };
        let drawn = window.with_element_state(id, |was: Option<Option<[Course; 2]>>, _| {
            let Some(to) = to else {
                return (None, None);
            };
            let to = [f32::from(to.top() - bounds.top()), f32::from(to.size.height)];
            let courses = glide(was.flatten(), to, timing, now);
            let [y, h] = courses;
            let drawn = Bounds::new(
                bounds.origin + gpui::point(px(0.), px(y.value(now))),
                gpui::size(bounds.size.width, px(h.value(now))),
            );
            (Some((drawn, y.moving(now) || h.moving(now))), Some(courses))
        });
        let (drawn, moving) = drawn.unzip();
        if moving == Some(true) {
            window.request_animation_frame();
        }
        drawn
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        drawn: &mut Option<Bounds<Pixels>>,
        window: &mut Window,
        _: &mut App,
    ) {
        if let Some(bounds) = *drawn {
            #[cfg(test)]
            tests::HIGHLIGHT.set(Some(bounds));
            window.paint_quad(fill(bounds, SURFACE_RAISED()).corner_radii(px(RADIUS_LG)));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::time::Duration;

    use gpui::{Context, Focusable, Modifiers, Render, TestAppContext, VisualTestContext};

    use super::super::anim::set_motion_reduced;
    use super::*;

    thread_local! {
        /// The highlight as drawn last.
        pub(super) static HIGHLIGHT: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
        /// The opacity of each option drawn last, in order.
        pub(super) static OPACITY: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    }

    const MS: Duration = Duration::from_millis(1);

    struct Combo {
        search: Entity<TextInput>,
        options: Vec<&'static str>,
        active: usize,
        /// Something under way, and the option it is for.
        busy: Option<Option<&'static str>>,
        picked: Vec<SharedString>,
        scroll: ScrollHandle,
    }

    impl Render for Combo {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let options = self
                .options
                .iter()
                .map(|&path| ComboOption {
                    value: path.into(),
                    label: path.rsplit('/').next().unwrap_or(path).to_owned().into(),
                    description: Some(path.into()),
                    aside: Some("worktree 1".into()),
                })
                .collect();
            let mover = cx.entity().downgrade();
            let picker = mover.clone();
            let list = combobox_list(
                "combo",
                &self.search,
                options,
                "一致するリポジトリはありません。",
                &self.scroll,
                move |i, _, cx| {
                    mover
                        .update(cx, |combo, cx| {
                            combo.active = i;
                            cx.notify();
                        })
                        .ok();
                },
                move |value, _, cx| {
                    picker
                        .update(cx, |combo, cx| {
                            combo.picked.push(value.clone());
                            cx.notify();
                        })
                        .ok();
                },
            )
            .active(self.active);
            let list = match self.busy {
                Some(row) => list.busy(row.map(|value| {
                    let spinner = div().debug_selector(|| "spinner".into()).size_4().into_any_element();
                    (SharedString::from(value), spinner)
                })),
                None => list,
            };
            div().p_10().child(div().w(px(400.)).child(list))
        }
    }

    const REPOS: [&str; 3] = ["/r/gasho", "/r/Gasho.Web", "/x/tools"];

    fn combo<'a>(app: &'a mut TestAppContext, options: &[&'static str]) -> (Entity<Combo>, &'a mut VisualTestContext) {
        let options = options.to_vec();
        let (combo, cx) = app.add_window_view(|_, cx| Combo {
            search: cx.new(|cx| TextInput::new(false, "", "リポジトリの名前やパスで絞り込む", cx).search()),
            options,
            active: 0,
            busy: None,
            picked: vec![],
            scroll: ScrollHandle::new(),
        });
        redraw(&combo, cx);
        (combo, cx)
    }

    fn redraw(combo: &Entity<Combo>, cx: &mut VisualTestContext) {
        HIGHLIGHT.set(None);
        OPACITY.with_borrow_mut(Vec::clear);
        combo.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is not drawn"))
    }

    fn row(cx: &mut VisualTestContext, i: usize) -> Bounds<Pixels> {
        let selector: &'static str = format!("combobox-row-{i}").leak();
        bounds(cx, selector)
    }

    fn focus_search(combo: &Entity<Combo>, cx: &mut VisualTestContext) {
        let handle = combo.read_with(cx, |combo, cx| combo.search.read(cx).focus_handle(cx));
        cx.update(|window, cx| window.focus(&handle, cx));
        redraw(combo, cx);
    }

    fn typed(combo: &Entity<Combo>, text: &str, cx: &mut VisualTestContext) {
        combo.update(cx, |combo, cx| {
            combo.search.update(cx, |input, cx| input.set_text(text, cx))
        });
        redraw(combo, cx);
    }

    fn active(combo: &Entity<Combo>, cx: &mut VisualTestContext) -> usize {
        combo.read_with(cx, |combo, _| combo.active)
    }

    // `overflow-hidden rounded-xl border`, a search row `border-b px-3 gap-2` with a `size-4` magnifier and an `h-10`
    // field, and a `max-h-64` list `p-1` of options `px-2.5 py-2`, a `text-sm` name over a `text-xs` path.
    #[gpui::test]
    fn the_list_is_framed_under_its_search_box_and_the_highlight_lies_on_the_active_option(app: &mut TestAppContext) {
        let (_, cx) = combo(app, &REPOS);
        let outer = bounds(cx, "combobox");
        let search = bounds(cx, "combobox-search");
        assert_eq!(
            search.origin,
            outer.origin + gpui::point(px(1. + 12. + 16. + 8.), px(1.))
        );
        assert_eq!((search.size.height, search.right()), (px(40.), outer.right() - px(13.)));
        let list = bounds(cx, "combobox-list");
        assert_eq!(list.top(), search.bottom() + px(1.), "under the search row's border");
        let first = row(cx, 0);
        assert_eq!(first.origin, list.origin + gpui::point(px(4.), px(4.)));
        assert_eq!(first.size, gpui::size(px(400. - 2. - 8.), px(8. + 20. + 16. + 8.)));
        assert_eq!(row(cx, 1).top(), first.bottom());
        let (text, aside) = (bounds(cx, "combobox-row-0-text"), bounds(cx, "combobox-row-0-aside"));
        assert_eq!(
            (
                text.left() - first.left(),
                aside.left() - text.right(),
                first.right() - aside.right()
            ),
            (px(10.), px(10.), px(10.))
        );
        assert_eq!(list.bottom(), row(cx, 2).bottom() + px(4.));
        assert_eq!(outer.bottom(), list.bottom() + px(1.));
        assert_eq!(HIGHLIGHT.get(), Some(first));
    }

    #[gpui::test]
    fn the_list_shows_256px_of_its_options_and_scrolls(app: &mut TestAppContext) {
        let many: Vec<&'static str> = (0..8).map(|i| &*format!("/r/repo{i}").leak()).collect();
        let (_, cx) = combo(app, &many);
        assert_eq!(bounds(cx, "combobox-list").size.height, px(256.));
    }

    // framer-motion's `animate={{ y, height }}` by `{ type: "spring", stiffness: 520, damping: 40, mass: 0.6 }`, from
    // where they are and as fast as they go, and `initial={false}`.
    #[test]
    fn the_highlight_glides_by_spring_glide_and_turns_as_fast_as_it_went() {
        let start = Instant::now();
        let first = glide(None, [4., 52.], Spring::GLIDE.into(), start);
        assert_eq!(first.map(|c| c.value(start)), [4., 52.], "there at once at first");
        let next = glide(Some(first), [108., 36.], Spring::GLIDE.into(), start);
        let (y, h) = (Spring::GLIDE.set_off(4., 108., 0.), Spring::GLIDE.set_off(52., 36., 0.));
        for ms in [0, 40, 120] {
            let t = ms as f32 / 1000.;
            let [top, height] = next.map(|c| c.value(start + MS * ms));
            assert!((top - y.value(t)).abs() < 1e-3, "{ms}ms: {top}");
            assert!((height - h.value(t)).abs() < 1e-3, "{ms}ms: {height}");
        }
        let turned = start + MS * 40;
        let back = glide(Some(next), [56., 52.], Spring::GLIDE.into(), turned);
        let gone_on = Spring::GLIDE.set_off(y.value(0.04), 56., y.velocity(0.04));
        let top = back[0].value(turned + MS * 30);
        assert!((top - gone_on.value(0.03)).abs() < 1e-2, "{top}");
        assert_eq!(Spring::GLIDE, Spring::new(520., 40., 0.6));
    }

    #[gpui::test]
    fn the_highlight_jumps_where_less_motion_is_asked_for(app: &mut TestAppContext) {
        let (combo, cx) = combo(app, &REPOS);
        cx.update(|_, cx| set_motion_reduced(cx, true));
        combo.update(cx, |combo, _| combo.active = 2);
        redraw(&combo, cx);
        assert_eq!(HIGHLIGHT.get(), Some(row(cx, 2)));
    }

    #[gpui::test]
    fn the_pointer_moves_the_highlight_which_glides_there_and_a_click_picks(app: &mut TestAppContext) {
        let (combo, cx) = combo(app, &REPOS);
        let (first, third) = (row(cx, 0), row(cx, 2));
        cx.simulate_mouse_move(third.center(), None, Modifiers::none());
        redraw(&combo, cx);
        assert_eq!(active(&combo, cx), 2);
        cx.executor().advance_clock(MS * 30);
        redraw(&combo, cx);
        let gliding = HIGHLIGHT.get().expect("drawn");
        assert!(
            first.top() < gliding.top() && gliding.top() < third.top(),
            "{gliding:?}"
        );
        cx.executor()
            .advance_clock(Spring::GLIDE.set_off(0., 1., 0.).duration());
        redraw(&combo, cx);
        assert_eq!(HIGHLIGHT.get(), Some(third));
        cx.simulate_click(third.center(), Modifiers::none());
        redraw(&combo, cx);
        assert_eq!(combo.read_with(cx, |combo, _| combo.picked.clone()), ["/x/tools"]);
    }

    #[gpui::test]
    fn up_and_down_go_round_the_ends_home_and_end_to_them_and_enter_picks(app: &mut TestAppContext) {
        let (combo, cx) = combo(app, &REPOS);
        focus_search(&combo, cx);
        for (key, want) in [
            ("down", 1),
            ("down", 2),
            ("down", 0),
            ("up", 2),
            ("home", 0),
            ("end", 2),
        ] {
            cx.simulate_keystrokes(key);
            redraw(&combo, cx);
            assert_eq!(active(&combo, cx), want, "{key}");
        }
        cx.simulate_keystrokes("enter");
        redraw(&combo, cx);
        assert_eq!(combo.read_with(cx, |combo, _| combo.picked.clone()), ["/x/tools"]);
        // The keys move the highlight, not the cursor of the box, nor anything past it.
        let text = combo.read_with(cx, |combo, cx| combo.search.read(cx).text().to_owned());
        assert_eq!(text, "");
    }

    // `scrollTop` so that the row the keys go to shows 4px inside the list.
    #[gpui::test]
    fn the_keys_scroll_the_option_they_go_to_into_view_4px_inside(app: &mut TestAppContext) {
        let many: Vec<&'static str> = (0..8).map(|i| &*format!("/r/repo{i}").leak()).collect();
        let (combo, cx) = combo(app, &many);
        focus_search(&combo, cx);
        for _ in 0..4 {
            cx.simulate_keystrokes("down");
            redraw(&combo, cx);
        }
        let list = bounds(cx, "combobox-list");
        assert_eq!(row(cx, 4).bottom(), list.bottom() - px(4.));
        cx.simulate_keystrokes("end");
        redraw(&combo, cx);
        assert_eq!(row(cx, 7).bottom(), list.bottom() - px(4.));
        cx.simulate_keystrokes("up");
        redraw(&combo, cx);
        assert_eq!(
            row(cx, 7).bottom(),
            list.bottom() - px(4.),
            "still in view: it does not scroll"
        );
        cx.simulate_keystrokes("home");
        redraw(&combo, cx);
        assert_eq!(row(cx, 0).top(), list.top() + px(4.));
    }

    #[gpui::test]
    fn what_is_typed_finds_options_by_name_or_path_and_none_found_is_said(app: &mut TestAppContext) {
        let (combo, cx) = combo(app, &REPOS);
        combo.update(cx, |combo, _| combo.active = 2);
        typed(&combo, " GASHO ", cx);
        let rows = || OPACITY.with_borrow(Vec::len);
        assert_eq!(rows(), 2);
        // The highlight goes to the last one, as the one it was on is not found.
        cx.executor()
            .advance_clock(Spring::GLIDE.set_off(0., 1., 0.).duration());
        redraw(&combo, cx);
        assert_eq!(HIGHLIGHT.get(), Some(row(cx, 1)));
        typed(&combo, "/X/", cx);
        assert_eq!(rows(), 1);
        assert_eq!(cx.debug_bounds("combobox-empty"), None);
        typed(&combo, "web/", cx);
        assert_eq!(rows(), 0);
        assert_eq!(HIGHLIGHT.get(), None);
        let empty = bounds(cx, "combobox-empty");
        let list = bounds(cx, "combobox-list");
        assert_eq!(empty.size.height, px(24. + 20. + 24.));
        assert_eq!(
            (empty.left(), empty.right()),
            (list.left() + px(4.), list.right() - px(4.))
        );
        // With none found, the keys are the box's own.
        focus_search(&combo, cx);
        cx.simulate_keystrokes("enter");
        assert!(combo.read_with(cx, |combo, _| combo.picked.is_empty()));
    }

    // `underline decoration-muted-foreground` on the first match in the name, case ignored.
    #[test]
    fn the_first_match_in_a_name_is_underlined() {
        assert_eq!(matched("Gasho.GPUI", "gpu"), Some(6..9));
        assert_eq!(matched("gasho-gasho", "sho"), Some(2..5));
        assert_eq!(matched("リポジトリ", "ジト"), Some(6..12));
        assert_eq!(matched("Gasho", "web"), None);
        assert_eq!(matched("Gasho", ""), None);
        let line = underline().underline.expect("underlined");
        assert_eq!(
            (line.thickness, line.color, line.wavy),
            (px(1.), Some(MUTED_FG().into()), false)
        );
    }

    // `blocked ? "cursor-default"`, `blocked && busy !== o.value && "opacity-50"`, and the busy one's spinner in place
    // of its `aside`.
    #[gpui::test]
    fn while_something_is_under_way_none_is_picked_and_the_others_are_dimmed(app: &mut TestAppContext) {
        let (combo, cx) = combo(app, &REPOS);
        assert_eq!(OPACITY.with_borrow(Vec::clone), [1.; 3]);
        combo.update(cx, |combo, _| combo.busy = Some(Some("/r/Gasho.Web")));
        redraw(&combo, cx);
        assert_eq!(OPACITY.with_borrow(Vec::clone), [0.5, 1., 0.5]);
        let (spinner, busy) = (bounds(cx, "spinner"), row(cx, 1));
        assert_eq!(spinner.right(), busy.right() - px(10.));
        assert!(busy.top() < spinner.top() && spinner.bottom() < busy.bottom());
        let first = row(cx, 0).center();
        cx.simulate_click(first, Modifiers::none());
        focus_search(&combo, cx);
        cx.simulate_keystrokes("enter");
        redraw(&combo, cx);
        assert!(combo.read_with(cx, |combo, _| combo.picked.is_empty()));
        // Under way for none of them, all are dimmed.
        combo.update(cx, |combo, _| combo.busy = Some(None));
        redraw(&combo, cx);
        assert_eq!(OPACITY.with_borrow(Vec::clone), [0.5; 3]);
        assert_eq!(cx.debug_bounds("spinner"), None);
    }
}
