//! gasho-web's half-ring gauge (`SemiGauge`, `components/ui/semi-gauge.tsx`): a picker of one of a few steps, lowest on
//! the left. Each step is an arc with round ends, filled up to the one picked, which is drawn thicker, with its name
//! outside the ring. The centre names the one picked, and what it does is said under the ring, each giving way to the
//! next over [`Tween::GAUGE_FADE`]. It is drawn at most [`W`] wide, and smaller in less room, its names as they are. The
//! names take the keys as Torque Dial's: ←/↓ one step lower, →/↑ one higher, Home and End the ends, the keys going
//! with the step.

use crate::ui::theme::rgb;
use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;

use gasho_gpui::motion::Tween;
use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, Div, Element, ElementId, FocusHandle, FontWeight, GlobalElementId, Hitbox,
    HitboxBehavior, Hsla, InspectorElementId, KeyDownEvent, LayoutId, LineCap, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PathBuilder, PathStyle, Pixels, Point, Position, SharedString, Stateful,
    StrokeOptions, Style, Window, div, point, prelude::*, px, relative, size,
};

use super::anim::{Course, HoverColors, HoverColorsExt, Hovered, Timing, Way, mix_oklab, motion_reduced, swap};
use super::focus_ring::FocusRingExt;
use super::theme::{FOREGROUND, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_MD, TwText, border, border_hover};

// The drawing's own units (`W`, `H`, `R`, `THICKNESS`, `CENTRE`, `LABEL_R`, `PAD` of semi-gauge.tsx).
const W: f32 = 320.;
const H: f32 = 150.;
const R: f32 = 100.;
const THICKNESS: f32 = 14.;
/// How much thicker the arc of the step picked is.
const PICKED: f32 = 4.;
const CENTRE: (f32, f32) = (W / 2., 138.);
/// How far outside the ring the names are.
const LABEL_R: f32 = R + 28.;
/// Between two arcs: a gap, and the round ends.
const PAD: f32 = 3.5 / R + THICKNESS / 2. / R;
/// How wide the band around an arc is that the pointer finds it in (a transparent 32px stroke).
const BAND: f32 = 32.;

/// What is done with the step picked, by its index.
pub(super) type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A step of a gauge: its name, and what it does.
pub(super) struct GaugeStep {
    pub(super) name: SharedString,
    pub(super) description: SharedString,
}

/// Where the point `r` from the centre at `angle` (0 straight up, clockwise) is in the drawing.
fn pt(r: f32, angle: f32) -> Point<Pixels> {
    point(px(CENTRE.0 + r * angle.sin()), px(CENTRE.1 - r * angle.cos()))
}

/// The angles the arc of step `i` of `count` spans, its round ends outside them.
fn span(i: usize, count: usize) -> (f32, f32) {
    let span = PI / count as f32;
    (-PI / 2. + i as f32 * span + PAD, -PI / 2. + (i + 1) as f32 * span - PAD)
}

/// The step at `at` in the drawing, its arcs drawn `widths` thick: in the band along its arc, or on its round ends.
fn step_at(at: Point<Pixels>, widths: &[f32]) -> Option<usize> {
    let (x, y) = (f32::from(at.x) - CENTRE.0, CENTRE.1 - f32::from(at.y));
    let (r, angle) = (x.hypot(y), x.atan2(y));
    let away = |from: Point<Pixels>| f32::from(from.x - at.x).hypot(f32::from(from.y - at.y));
    (0..widths.len()).find(|&i| {
        let (start, end) = span(i, widths.len());
        let in_band = (r - R).abs() <= BAND / 2. && (start..=end).contains(&angle);
        in_band || [start, end].into_iter().any(|end| away(pt(R, end)) <= widths[i] / 2.)
    })
}

/// The arcs of a gauge: `at` picked, each lit as the pointer comes over it, and picked by a click.
struct Arcs {
    id: ElementId,
    count: usize,
    at: Option<usize>,
    pick: Option<Pick>,
}

/// Where the pointer is over the arcs, and where each arc is going: its width, how filled and how lit it is.
#[derive(Default)]
struct ArcsState {
    hovered: Rc<Cell<Option<usize>>>,
    pressed: Rc<Cell<Option<usize>>>,
    arcs: Vec<[Course; 3]>,
}

/// The arcs as a frame draws them: each one's width, how filled and how lit it is.
struct Drawn {
    hitbox: Hitbox,
    /// How large the drawing is drawn, of its own size.
    scale: f32,
    arcs: Vec<[f32; 3]>,
    hovered: Rc<Cell<Option<usize>>>,
    pressed: Rc<Cell<Option<usize>>>,
}

impl Arcs {
    /// Where arc `i` goes, with the pointer over `hovered`: thicker picked, filled up to the step picked, and lit under
    /// the pointer.
    fn targets(&self, i: usize, hovered: Option<usize>) -> [f32; 3] {
        let one = |on: bool| if on { 1. } else { 0. };
        [
            THICKNESS + PICKED * one(self.at == Some(i)),
            one(self.at.is_some_and(|at| i <= at)),
            one(hovered == Some(i)),
        ]
    }
}

/// An arc's color, filled `filled` of the way to `stroke-primary` from `stroke-white/[0.07]`, which is lit `lit` of the
/// way to `stroke-white/[0.16]`.
fn arc_color(filled: f32, lit: f32) -> Hsla {
    let white = |alpha: f32| Hsla::white().opacity(alpha);
    mix_oklab(mix_oklab(white(0.07), white(0.16), lit), PRIMARY().into(), filled)
}

impl Element for Arcs {
    type RequestLayoutState = ();
    type PrepaintState = Drawn;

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
        // `absolute inset-0 size-full` in a box `W` wide at most, of the drawing's proportions.
        let mut style = Style {
            position: Position::Absolute,
            size: size(relative(1.).into(), relative(1.).into()),
            ..Style::default()
        };
        style.inset.top = px(0.).into();
        style.inset.left = px(0.).into();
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
    ) -> Drawn {
        let now = cx.background_executor().now();
        // `transition-[stroke,stroke-width] duration-200 motion-reduce:transition-none`.
        let timing = Timing::Css(Tween::TRANSITION.lasting(if motion_reduced(cx) { 0 } else { 200 }));
        let id = id.expect("a gauge's arcs have an id");
        let (arcs, moving, hovered, pressed) = window.with_element_state(id, |state: Option<ArcsState>, _| {
            let mut state = state.unwrap_or_default();
            let hovered = state.hovered.get();
            if state.arcs.len() != self.count {
                state.arcs = (0..self.count)
                    .map(|i| self.targets(i, hovered).map(Course::at))
                    .collect();
            }
            for (i, arc) in state.arcs.iter_mut().enumerate() {
                for (course, to) in arc.iter_mut().zip(self.targets(i, hovered)) {
                    course.set(to, timing, now);
                }
            }
            let arcs = state
                .arcs
                .iter()
                .map(|arc| arc.map(|course| course.value(now)))
                .collect();
            let moving = state.arcs.iter().flatten().any(|course| course.moving(now));
            ((arcs, moving, state.hovered.clone(), state.pressed.clone()), state)
        });
        if moving {
            window.request_animation_frame();
        }
        Drawn {
            hitbox: window.insert_hitbox(bounds, HitboxBehavior::Normal),
            scale: f32::from(bounds.size.width) / W,
            arcs,
            hovered,
            pressed,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        drawn: &mut Drawn,
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = bounds.origin;
        let scale = drawn.scale;
        for (i, &[width, filled, lit]) in drawn.arcs.iter().enumerate() {
            let (start, end) = span(i, self.count);
            let stroke = StrokeOptions {
                line_width: width * scale,
                line_cap: LineCap::Round,
                ..StrokeOptions::default()
            };
            let mut path = PathBuilder::stroke(px(width * scale)).with_style(PathStyle::Stroke(stroke));
            path.move_to(origin + pt(R, start) * scale);
            path.arc_to(
                point(px(R * scale), px(R * scale)),
                px(0.),
                false,
                true,
                origin + pt(R, end) * scale,
            );
            let color = arc_color(filled, lit);
            #[cfg(test)]
            tests::PAINTED.with_borrow_mut(|painted| painted.push((width * scale, color, stroke.line_cap)));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        }

        let widths: Vec<f32> = drawn.arcs.iter().map(|&[width, ..]| width).collect();
        let under = {
            let (hitbox, widths) = (drawn.hitbox.clone(), widths.clone());
            move |window: &Window| {
                hitbox
                    .is_hovered(window)
                    .then(|| step_at((window.mouse_position() - origin) / scale, &widths))
                    .flatten()
            }
        };
        let view = window.current_view();
        let hovered = drawn.hovered.clone();
        if window.last_input_was_keyboard() {
            // From a key's press until the pointer moves, gpui finds nothing under it: what is, it finds in a frame
            // drawn, as the hover parts do (`anim::Hovered`).
            let (hitbox, widths, hovered) = (drawn.hitbox.clone(), widths.clone(), hovered.clone());
            window.defer(cx, move |window, cx| {
                let at = window.mouse_position();
                let over = hitbox
                    .is_hovered_at(at, window)
                    .then(|| step_at((at - origin) / scale, &widths))
                    .flatten();
                if over != hovered.get() {
                    hovered.set(over);
                    cx.notify(view);
                }
            });
        } else {
            let over = under(window);
            // Drawn under the pointer, or away from it, without the pointer moving.
            if over != drawn.hovered.get() {
                drawn.hovered.set(over);
                window.request_animation_frame();
            }
        }
        if drawn.hovered.get().is_some() {
            window.set_cursor_style(CursorStyle::PointingHand, &drawn.hitbox);
        }
        window.on_mouse_event({
            let under = under.clone();
            move |_: &MouseMoveEvent, phase, window, cx| {
                let over = under(window);
                if phase == DispatchPhase::Capture && over != hovered.get() {
                    hovered.set(over);
                    cx.notify(view);
                }
            }
        });
        let Some(pick) = self.pick.clone() else {
            return;
        };
        let pressed = drawn.pressed.clone();
        window.on_mouse_event({
            let (under, pressed) = (under.clone(), pressed.clone());
            move |event: &MouseDownEvent, phase, window, cx| {
                if phase.bubble()
                    && event.button == MouseButton::Left
                    && let Some(i) = under(window)
                {
                    pressed.set(Some(i));
                    cx.stop_propagation();
                }
            }
        });
        let at = self.at;
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if !phase.bubble() || event.button != MouseButton::Left {
                return;
            }
            let Some(i) = pressed.take() else { return };
            if under(window) == Some(i) && at != Some(i) {
                pick(&i, window, cx);
            }
        });
    }
}

/// A half-ring gauge of `steps`, `at` the one picked (none picked, its centre says `empty`'s), `pick` picking another
/// (none while it cannot be changed), the keys coming to the name of each step by its `focus`. Under it, what is given
/// to its children: the other radios of its group.
pub(super) fn semi_gauge(
    id: &'static str,
    steps: Vec<GaugeStep>,
    at: Option<usize>,
    empty: GaugeStep,
    pick: Option<Pick>,
    focus: Vec<FocusHandle>,
    cx: &App,
) -> Div {
    assert_eq!(focus.len(), steps.len(), "a focus for each step's name");
    let focus: std::rc::Rc<[FocusHandle]> = focus.into();
    let count = steps.len();
    let still = motion_reduced(cx);
    let shown = at.and_then(|at| steps.get(at)).unwrap_or(&empty);
    let (name, description) = (shown.name.clone(), shown.description.clone());
    let key = at.map_or(0, |at| at + 1);
    let fade = Timing::Tween(Tween::GAUGE_FADE);
    let way = |from: f32, to: f32, gone: f32| Way {
        from,
        to,
        gone,
        enter: fade,
        exit: fade,
    };
    // `initial={{ opacity: 0, y: still ? 0 : 4 }}`, `exit={{ opacity: 0, y: still ? 0 : -4 }}`.
    let rise = if still { 0. } else { 4. };
    let name = swap(
        (id, 0usize),
        key,
        name,
        [way(rise, 0., -rise), way(0., 1., 0.)],
        move |name, [y, opacity]| {
            div()
                .debug_selector(move || format!("{id}-name"))
                .relative()
                .top(px(y))
                .opacity(opacity)
                .text_size(px(24.))
                .line_height(px(24.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(FOREGROUND())
                .child(name.clone())
                .into_any_element()
        },
    );
    let description = swap(
        (id, 1usize),
        key,
        description,
        [way(0., 1., 0.)],
        |description, [opacity]| {
            div()
                .w_full()
                .text_center()
                .opacity(opacity)
                .child(description.clone())
                .into_any_element()
        },
    );
    let arcs = Arcs {
        id: (id, 1000usize).into(),
        count,
        at,
        pick: pick.clone(),
    };
    let labels = steps.iter().enumerate().map(|(i, step)| {
        let at_label = pt(LABEL_R, -PI / 2. + (i as f32 + 0.5) * PI / count as f32);
        let active = at == Some(i);
        let keys = {
            let (pick, focus) = (pick.clone(), focus.clone());
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let last = count - 1;
                let to = match event.keystroke.key.as_str() {
                    "left" | "down" => i.saturating_sub(1),
                    "right" | "up" => (i + 1).min(last),
                    "home" => 0,
                    "end" => last,
                    // A `button`'s.
                    "enter" | "space" => {
                        if !event.is_held
                            && at != Some(i)
                            && let Some(pick) = &pick
                        {
                            pick(&i, window, cx);
                        }
                        cx.stop_propagation();
                        return;
                    }
                    _ => return,
                };
                cx.stop_propagation();
                if at != Some(to)
                    && let Some(pick) = &pick
                {
                    pick(&to, window, cx);
                }
                window.focus(&focus[to], cx);
            }
        };
        let label = div()
            .id((id, 2 + i))
            .track_focus(&focus[i])
            .on_key_down(keys)
            .px(px(6.))
            .py(px(2.))
            .rounded(px(RADIUS_MD))
            .tw_text_xs()
            .whitespace_nowrap()
            .when(active, |b| b.font_weight(FontWeight::MEDIUM))
            .debug_selector(move || format!("{id}-label-{i}"))
            .text_color(rgb(if active { FOREGROUND() } else { MUTED_FG() }))
            .hover_colors(
                HoverColors::default().text(rgb(if active { FOREGROUND() } else { MUTED_FG() }), FOREGROUND()),
            )
            .when_some(pick.clone().filter(|_| !active), |b, pick| {
                b.on_click(move |_, window, cx| pick(&i, window, cx))
            })
            .child(step.name.clone())
            .focus_ring(Some(&focus[i]));
        // Centred on its place (`-translate-x-1/2 -translate-y-1/2`), which is a part of the way across and down.
        div()
            .absolute()
            .left(relative(f32::from(at_label.x) / W))
            .top(relative(f32::from(at_label.y) / H))
            .child(
                div()
                    .absolute()
                    .left(px(-60.))
                    .top(px(-10.))
                    .w(px(120.))
                    .h(px(20.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(label),
            )
    });
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(
            div()
                .relative()
                .w_full()
                .max_w(px(W))
                .aspect_ratio(W / H)
                .child(arcs)
                .children(labels)
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .flex()
                        .justify_center()
                        .child(name),
                ),
        )
        .child(
            div()
                .mt(px(-4.))
                .w_full()
                .flex()
                .flex_col()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(description),
        )
}

/// A radio of a gauge's group beside its steps (the default under the ring): `bg-primary` picked, framed not.
pub(super) fn gauge_radio(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    picked: bool,
) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .px_3()
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .tw_text_sm()
        .map(|radio| {
            if picked {
                radio
                    .bg(PRIMARY())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(PRIMARY_FG())
            } else {
                radio.border_1().border_color(border())
            }
        })
        .hover_now(move |b| if picked { b } else { b.border_color(border_hover()) })
        .child(label.into())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use gpui::{Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext};

    use super::super::anim::set_motion_reduced;
    use super::*;

    thread_local! {
        /// Each arc painted, its width, color and ends, in order.
        pub(super) static PAINTED: RefCell<Vec<(f32, Hsla, LineCap)>> = const { RefCell::new(Vec::new()) };
    }

    /// The middle of step `i` of five's arc.
    fn middle(i: usize) -> f32 {
        -PI / 2. + (i as f32 + 0.5) * PI / 5.
    }

    // `components/ui/semi-gauge.tsx`: a 100px ring centred at (160, 138), arcs 14px thick with round ends, `PAD` apart,
    // found in a 32px band.
    #[test]
    fn the_arcs_lie_on_a_ring_with_round_ends_7px_apart_and_are_found_in_a_32px_band() {
        let widths = [14.; 5];
        for i in 0..5 {
            for r in [R - 15.9, R, R + 15.9] {
                assert_eq!(step_at(pt(r, middle(i)), &widths), Some(i), "step {i}, {r}px out");
            }
            for r in [R - 16.1, R + 16.1] {
                assert_eq!(step_at(pt(r, middle(i)), &widths), None, "step {i}, {r}px out");
            }
        }
        // The ends of two arcs, 10.5px each way from where they meet: 3.5px apart beside their 7px round ends.
        let (_, end) = span(1, 5);
        let (start, _) = span(2, 5);
        let between = (end + start) / 2.;
        assert!((R * (start - end) - 21.).abs() < 1e-3, "{}", R * (start - end));
        assert_eq!(step_at(pt(R, between), &widths), None);
        assert_eq!(step_at(pt(R, end + 6.9 / R), &widths), Some(1), "on the round end");
        assert_eq!(step_at(pt(R, start - 6.9 / R), &widths), Some(2), "on the round end");
        assert_eq!(
            step_at(pt(R, start - 8.9 / R), &[14., 14., 18., 14., 14.]),
            Some(2),
            "a thicker arc's ends reach further"
        );
        // The names, 128px out.
        assert_eq!(pt(LABEL_R, 0.), point(px(160.), px(10.)));
    }

    /// A gauge of five steps, `at` the one picked, keeping what is picked.
    struct Gauge {
        at: Option<usize>,
        picked: Vec<usize>,
        focus: Vec<FocusHandle>,
        /// How wide the room for it is.
        width: f32,
    }

    impl Render for Gauge {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let step = |i: usize| GaugeStep {
                name: format!("S{i}").into(),
                description: format!("D{i}").into(),
            };
            let pick = Rc::new(cx.listener(|this, &i: &usize, _, cx| {
                this.picked.push(i);
                this.at = Some(i);
                cx.notify();
            })) as Pick;
            let empty = GaugeStep {
                name: "既定".into(),
                description: "そのまま".into(),
            };
            let gauge = semi_gauge(
                "gauge",
                (0..5).map(step).collect(),
                self.at,
                empty,
                Some(pick),
                self.focus.clone(),
                cx,
            );
            div()
                .size_full()
                .p_10()
                .child(div().w(px(self.width)).debug_selector(|| "gauge".into()).child(gauge))
        }
    }

    fn gauge(app: &mut TestAppContext, at: Option<usize>, reduced: bool) -> (Entity<Gauge>, &mut VisualTestContext) {
        let (gauge, cx) = app.add_window_view(|_, cx| Gauge {
            at,
            picked: Vec::new(),
            focus: (0..5).map(|_| cx.focus_handle().tab_stop(true)).collect(),
            width: W,
        });
        cx.update(|_, cx| set_motion_reduced(cx, reduced));
        redraw(&gauge, cx);
        (gauge, cx)
    }

    fn redraw(gauge: &Entity<Gauge>, cx: &mut VisualTestContext) {
        PAINTED.with_borrow_mut(Vec::clear);
        gauge.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    /// Moves the window's clock on by `millis`, and draws the gauge again.
    fn after(millis: u64, gauge: &Entity<Gauge>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(Duration::from_millis(millis));
        redraw(gauge, cx);
    }

    /// The arcs painted last, each with round ends (`strokeLinecap="round"`).
    fn painted() -> Vec<(f32, Hsla)> {
        let arcs = PAINTED.with_borrow(|painted| painted[painted.len() - 5..].to_vec());
        assert!(arcs.iter().all(|&(.., cap)| cap == LineCap::Round), "{arcs:?}");
        arcs.into_iter().map(|(width, color, _)| (width, color)).collect()
    }

    fn at(cx: &mut VisualTestContext, r: f32, angle: f32) -> Point<Pixels> {
        cx.debug_bounds("gauge").expect("drawn").origin + pt(r, angle)
    }

    fn primary() -> Hsla {
        PRIMARY().into()
    }

    // `stroke-primary` up to the step picked, `stroke-white/[0.07]` after it, the one picked 18px thick.
    #[gpui::test]
    fn arcs_are_filled_up_to_the_step_picked_which_is_thicker(app: &mut TestAppContext) {
        let (gauge, cx) = gauge(app, Some(2), true);
        let white = Hsla::white().opacity(0.07);
        assert_eq!(
            painted(),
            [
                (14., primary()),
                (14., primary()),
                (18., primary()),
                (14., white),
                (14., white),
            ]
        );
        gauge.update(cx, |gauge, _| gauge.at = None);
        redraw(&gauge, cx);
        assert_eq!(painted(), [(14., white); 5], "none picked, the ring is empty");
    }

    // `[@media(hover:hover)]:group-hover:stroke-white/[0.16]`, on an arc not filled.
    #[gpui::test]
    fn an_arc_not_filled_is_lit_under_the_pointer_in_its_band(app: &mut TestAppContext) {
        let (gauge, cx) = gauge(app, Some(1), true);
        for (i, r, lit) in [(3, R + 15., Hsla::white().opacity(0.16)), (0, R - 15., primary())] {
            let over = at(cx, r, middle(i));
            cx.simulate_mouse_move(over, None, Modifiers::none());
            redraw(&gauge, cx);
            assert_eq!(painted()[i].1, lit, "step {i}");
        }
        // As Chromium's `:hover`, a key leaves it lit.
        let over = at(cx, R, middle(3));
        cx.simulate_mouse_move(over, None, Modifiers::none());
        cx.simulate_keystrokes("a");
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        redraw(&gauge, cx);
        assert_eq!(painted()[3].1, Hsla::white().opacity(0.16), "a key leaves it lit");
        let away = at(cx, R + 20., middle(3));
        cx.simulate_mouse_move(away, None, Modifiers::none());
        redraw(&gauge, cx);
        assert_eq!(painted()[3].1, Hsla::white().opacity(0.07));
    }

    // `transition-[stroke,stroke-width] duration-200`, by Tailwind's curve.
    #[gpui::test]
    fn the_arcs_change_their_width_and_color_over_200ms(app: &mut TestAppContext) {
        let (gauge, cx) = gauge(app, Some(1), false);
        gauge.update(cx, |gauge, cx| {
            gauge.at = Some(3);
            cx.notify();
        });
        cx.run_until_parked();
        after(80, &gauge, cx);
        let want = Tween::TRANSITION.ease.at(80. / 200.);
        let arcs = painted();
        let (picked, left) = (arcs[3].0 - THICKNESS, 1. - (arcs[1].0 - THICKNESS) / PICKED);
        for (along, what) in [
            (picked / PICKED, "the step picked thickening"),
            (left, "the one left thinning"),
        ] {
            assert!((along - want).abs() < 1e-4, "{what}: {along}, not {want}");
        }
        after(120, &gauge, cx);
        assert_eq!(painted()[3], (18., primary()));
    }

    #[gpui::test]
    fn a_click_on_an_arc_or_a_name_picks_its_step_but_not_the_one_picked(app: &mut TestAppContext) {
        let (gauge, cx) = gauge(app, Some(1), true);
        for (r, angle) in [
            (R, middle(1)),
            (R, middle(3)),
            (R + 15., middle(3)),
            (R - 15., middle(4)),
            (R, -PI / 2. + 2. * PI / 5.),
            (LABEL_R, middle(0)),
            (LABEL_R, middle(0)),
        ] {
            let on = at(cx, r, angle);
            cx.simulate_click(on, Modifiers::none());
            redraw(&gauge, cx);
        }
        assert_eq!(gauge.read_with(cx, |gauge, _| gauge.picked.clone()), [3, 4, 0]);
    }

    // Torque Dial's keys (`semi-gauge.tsx`): ←/↓ one step lower, →/↑ one higher, Home and End the ends, the keys going
    // with the step; Enter and Space press a name, as a `button`'s.
    #[gpui::test]
    fn the_arrows_home_and_end_pick_a_step_and_take_the_keys_to_it(app: &mut TestAppContext) {
        let (gauge, cx) = gauge(app, Some(2), true);
        let focus = gauge.read_with(cx, |gauge, _| gauge.focus.clone());
        cx.update(|window, cx| window.focus(&focus[2], cx));
        for (key, at) in [
            ("left", 1),
            ("down", 0),
            ("down", 0),
            ("right", 1),
            ("up", 2),
            ("end", 4),
            ("right", 4),
            ("home", 0),
        ] {
            cx.simulate_keystrokes(key);
            redraw(&gauge, cx);
            assert_eq!(gauge.read_with(cx, |gauge, _| gauge.at), Some(at), "{key}");
            assert!(
                cx.update(|window, _| focus[at].is_focused(window)),
                "{key} takes the keys to {at}"
            );
        }
        for key in ["enter", "space"] {
            cx.update(|window, cx| window.focus(&focus[3], cx));
            cx.simulate_keystrokes(key);
            redraw(&gauge, cx);
            cx.update(|window, cx| window.focus(&focus[1], cx));
            cx.simulate_keystrokes(key);
            redraw(&gauge, cx);
        }
        assert_eq!(
            gauge.read_with(cx, |gauge, _| gauge.picked.clone()),
            [1, 0, 1, 2, 4, 0, 3, 1, 3, 1]
        );
    }

    // `relative w-full` up to `maxWidth: W`, `aspectRatio: W / H`: in less room, the drawing is drawn smaller, its names
    // where they are on it, as they are.
    #[gpui::test]
    fn in_less_room_it_is_drawn_smaller_with_its_names_in_their_places(app: &mut TestAppContext) {
        let (gauge, cx) = gauge(app, Some(4), true);
        gauge.update(cx, |gauge, _| gauge.width = 240.);
        redraw(&gauge, cx);
        let scale = 240. / W;
        assert_eq!(
            painted().iter().map(|&(width, _)| width).collect::<Vec<_>>(),
            [10.5, 10.5, 10.5, 10.5, 13.5]
        );
        let origin = cx.debug_bounds("gauge").expect("drawn").origin;
        for i in 0..5 {
            let label = cx
                .debug_bounds(Box::leak(format!("gauge-label-{i}").into_boxed_str()))
                .expect("drawn");
            let want = origin + pt(LABEL_R, middle(i)) * scale;
            let centre = label.center();
            assert!(
                (centre.x - want.x).abs() < px(0.5) && (centre.y - want.y).abs() < px(0.5),
                "{i}: {centre:?} for {want:?}"
            );
            assert_eq!(label.size.height, px(20.), "the names are not made smaller");
        }
        let name = cx.debug_bounds("gauge-name").expect("drawn");
        assert_eq!(name.bottom(), origin.y + px(H * scale));
        cx.simulate_click(origin + pt(R, middle(1)) * scale, Modifiers::none());
        redraw(&gauge, cx);
        assert_eq!(gauge.read_with(cx, |gauge, _| gauge.picked.clone()), [1]);
    }

    // `left: p.x, top: p.y` 128px out, `-translate-x-1/2 -translate-y-1/2`; the centre's name `text-2xl leading-none`
    // at the drawing's foot.
    #[gpui::test]
    fn the_names_lie_centred_outside_the_ring_and_the_one_picked_at_its_foot(app: &mut TestAppContext) {
        let (_, cx) = gauge(app, Some(1), true);
        let origin = cx.debug_bounds("gauge").expect("drawn").origin;
        for i in 0..5 {
            let label = cx
                .debug_bounds(Box::leak(format!("gauge-label-{i}").into_boxed_str()))
                .expect("drawn");
            let want = origin + pt(LABEL_R, middle(i));
            let centre = label.center();
            assert!(
                (centre.x - want.x).abs() < px(0.5) && (centre.y - want.y).abs() < px(0.5),
                "{i}: {centre:?} for {want:?}"
            );
            assert_eq!(label.size.height, px(20.), "a 16px line, 2px above and below");
        }
        let name = cx.debug_bounds("gauge-name").expect("drawn");
        assert_eq!((name.size.height, name.bottom()), (px(24.), origin.y + px(H)));
    }

    // `initial={{ opacity: 0, y: still ? 0 : 4 }}`, `exit={{ opacity: 0, y: still ? 0 : -4 }}` over FADE, one after the
    // other (`mode="wait"`).
    #[gpui::test]
    fn the_centre_s_name_goes_4px_up_before_the_next_comes_4px_down_or_in_place(app: &mut TestAppContext) {
        for reduced in [false, true] {
            let (gauge, cx) = gauge(app, Some(1), reduced);
            let foot = cx.debug_bounds("gauge").expect("drawn").origin.y + px(H);
            let up =
                |cx: &mut VisualTestContext| f32::from(cx.debug_bounds("gauge-name").expect("drawn").bottom() - foot);
            gauge.update(cx, |gauge, cx| {
                gauge.at = Some(3);
                cx.notify();
            });
            cx.run_until_parked();
            after(60, &gauge, cx);
            let going = up(cx);
            after(170, &gauge, cx);
            let coming = up(cx);
            after(200, &gauge, cx);
            if reduced {
                assert_eq!([going, coming, up(cx)], [0.; 3]);
            } else {
                // Laid out to the whole pixel.
                let want = -4. * Tween::GAUGE_FADE.ease.at(60. / 160.);
                assert!((going - want).abs() <= 1., "going up: {going}, not {want}");
                assert!((-4. ..0.).contains(&going), "going up: {going}");
                assert_eq!(coming, 4., "coming down from 4px under");
                assert_eq!(up(cx), 0.);
            }
        }
    }
}
