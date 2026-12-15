// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's Stat Card (`components/ui/stat-card.tsx`): a number tile. Its number counts up as it is first drawn,
//! a pill tells its change from the period before, and its trend is a smooth line that draws itself, with a fill under
//! it that fades in. The pointer over the tile, or the arrow keys once it has the focus, scrub along the trend: a
//! cursor springs to the point, and the number and the line under it tell that point's.

use crate::ui::theme::NEUTRAL_300;
use crate::ui::theme::rgb;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gasho_gpui::dashboard::{compact, grouped};
use gasho_gpui::motion::{Spring, Tween, ease};
use gpui::{
    AnyElement, App, Bounds, Div, ElementId, FontWeight, GlobalElementId, HoverListenerMode, Hsla, InspectorElementId,
    LayoutId, LineCap, LineJoin, MouseMoveEvent, PathBuilder, PathStyle, Pixels, SharedString, Stateful, StrokeOptions,
    Style, Window, div, fill, hsla, linear_color_stop, linear_gradient, point, prelude::*, px, relative, size,
};

use super::ScrollFocus;
use super::anim::{Course, Timing, TransitionExt};
use super::focus_ring::FocusRingExt;
use super::icons::icon;
use super::theme::{BACKGROUND, RADIUS_2XL, SUBTLE_FG, TwText, alpha, css_shadow};
use super::tooltip;

/// The accent of a single series (`CHART_BLUE`).
pub const CHART_BLUE: u32 = 0x3987e5;
/// The number, but on a narrow window (`text-[28px] sm:text-[30px]`).
const VALUE_SIZE: f32 = 30.;
const NARROW_VALUE_SIZE: f32 = 28.;
/// The window narrower than which the number is smaller (Tailwind's `sm`, 40rem).
pub(super) const NARROW: f32 = 640.;
/// How much closer the number's figures are than the font sets them (`tracking-[-0.035em]`).
const TRACKING: f32 = -0.035;
/// The trend's height, and how far its highest and lowest points are from its top and bottom.
const SPARK_HEIGHT: f32 = 52.;
const SPARK_TOP: f32 = 8.;
const SPARK_BOTTOM: f32 = 6.;
/// The number counting up from 0 as the card is first drawn, and to another afterwards (a point scrubbed to).
const COUNT_UP: Tween = Tween::new(1100, ease::WEB_EASE_OUT);
const COUNT: Tween = Tween::new(220, ease::WEB_EASE_OUT);
/// The line drawing itself (its `pathLength`), once the card has been drawn this long.
const DRAW: Tween = Tween::new(1100, ease::WEB_EASE_OUT);
const DRAW_DELAY: Duration = Duration::from_millis(150);
/// The fill under the line fading in (framer-motion's opacity, which the browser runs by its own `ease-out`).
const AREA: Tween = Tween::new(800, ease::FRAMER_EASE_OUT);
const AREA_DELAY: Duration = Duration::from_millis(500);
/// The fill's color at the top of the line, fading out to nothing at the bottom.
const AREA_OPACITY: f32 = 0.22;
/// The cursor going to the point scrubbed to.
const CURSOR: Spring = Spring::new(600., 44., 0.5);
/// The latest point fading out while the trend is scrubbed (`transition: opacity .15s`), and the cursor fading in.
const DOT_FADE: Tween = Tween::new(150, ease::CSS_EASE);
const CURSOR_FADE: Tween = Tween::new(120, ease::FRAMER_EASE_OUT);

/// The surface of every tile on the home screen (the Stat Card's, `TILE`): as the page's ground, with a shadow only.
pub(super) fn tile_surface() -> Div {
    div()
        // Let intrinsic content size the grid tracks before stretching the tile to fill its cell.
        .w_full()
        .flex_grow(1.)
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_2XL))
        .bg(BACKGROUND())
        .text_color(NEUTRAL_300())
        // `TILE_SHADOW`, `0 1px 2px rgba(0,0,0,0.04), 0 18px 36px -28px rgba(0,0,0,0.2)`, the first drawn over the other;
        // the tile's own `boxShadow`, in place of `TILE`'s ring.
        .shadow(vec![
            css_shadow(0., 18., 36., -28., hsla(0., 0., 0., 0.2)),
            css_shadow(0., 1., 2., 0., hsla(0., 0., 0., 0.04)),
        ])
}

/// A number tile.
pub(super) struct StatCard {
    pub(super) label: &'static str,
    pub(super) icon: &'static str,
    pub(super) value: u64,
    /// How the number is written, as it counts too.
    pub(super) format: fn(f64) -> String,
    /// A color for a number that asks for attention.
    pub(super) value_color: Option<u32>,
    /// The line under the number.
    pub(super) period: SharedString,
    /// Without a trend: a thin meter at the bottom, `value` out of a total, in a color.
    pub(super) meter: Option<(usize, u32)>,
    pub(super) trend: Option<CardTrend>,
}

/// Puts the cursor of a trend on a step, or takes it away.
pub(super) type Scrub = dyn Fn(Option<usize>, &mut Window, &mut App);

/// A number tile's trend, which it draws and is scrubbed along.
pub(super) struct CardTrend {
    /// Oldest first.
    pub(super) steps: Vec<u64>,
    /// The line under the number while each step is scrubbed to.
    pub(super) labels: Vec<String>,
    /// The number of the period before, which the pill compares with, and what it is.
    pub(super) previous: Option<u64>,
    pub(super) previous_label: &'static str,
    pub(super) focus: ScrollFocus,
    /// The step scrubbed to.
    pub(super) active: Option<usize>,
    /// Puts the cursor on a step, or takes it away.
    pub(super) on_scrub: Rc<Scrub>,
}

/// The tile, `wide` where the window is at least [`NARROW`] wide; where `reduced`, nothing counts or draws itself.
pub(super) fn stat_card(card: StatCard, wide: bool, reduced: bool) -> AnyElement {
    let spark = card.trend.filter(|t| t.steps.len() > 1);
    let active = spark.as_ref().and_then(|t| t.active.filter(|&i| i < t.steps.len()));
    let shown = match (&spark, active) {
        (Some(trend), Some(i)) => trend.steps[i],
        _ => card.value,
    };
    let sub: SharedString = match (&spark, active) {
        (Some(trend), Some(i)) => trend
            .labels
            .get(i)
            .cloned()
            .unwrap_or_else(|| format!("{} 番目", i + 1))
            .into(),
        _ => card.period,
    };
    let label = card.label;
    let change = spark
        .as_ref()
        .and_then(|t| Some((change(card.value, t.previous?)?, t.previous_label)));

    let header = div()
        .flex()
        .flex_wrap()
        .items_start()
        .justify_between()
        .gap_x_2()
        .gap_y_1()
        .px_4()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.5))
                .text_color(SUBTLE_FG())
                .child(icon(card.icon, 14., SUBTLE_FG()))
                .child(card.label),
        )
        .when_some(change, |b, (change, what)| b.child(change_pill(label, change, what)));
    #[cfg(test)]
    tests::SUB.with_borrow_mut(|shown| shown.insert(card.label, sub.to_string()));
    let size = if wide { VALUE_SIZE } else { NARROW_VALUE_SIZE };
    let format = card.format;
    let to = shown as f32;
    let exact = format(shown as f64);
    let number = div()
        .debug_selector(move || format!("stat-value-{label}"))
        .mt(px(6.))
        .px_4()
        .flex()
        .text_size(px(size))
        .line_height(px(size))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(card.value_color.unwrap_or(0xfafafa)))
        .with_transition(
            "count",
            to,
            Timing::Tween(if reduced { COUNT.lasting(0) } else { COUNT }),
            move |number, value| {
                // At rest, the number itself, which an f32 does not hold for the largest.
                let text = if value == to {
                    exact.clone()
                } else {
                    format(f64::from(value))
                };
                #[cfg(test)]
                tests::NUMBER.with_borrow_mut(|shown| shown.insert(label, text.clone()));

                number.children(tracked(&text, size))
            },
        );
    let number = if reduced {
        number
    } else {
        number.entering([0.], [Timing::Tween(COUNT_UP)])
    };

    let card_box = tile_surface()
        .id("stat-card")
        .debug_selector(move || format!("stat-card-{label}"))
        .relative()
        .overflow_hidden()
        .pt_4()
        .when(spark.is_none(), |b| b.pb_4())
        .child(header)
        .child(number)
        .child(
            div()
                .debug_selector(move || format!("stat-sub-{label}"))
                .mt(px(6.))
                .px_4()
                .truncate()
                .text_size(px(12.))
                .text_color(SUBTLE_FG())
                .child(sub),
        )
        .when_some(card.meter.filter(|_| spark.is_none()), |b, (total, color)| {
            let share = if total > 0 {
                card.value as f32 / total as f32
            } else {
                0.
            };
            b.child(
                div().mt_auto().px_4().pt_3().child(
                    div()
                        .h(px(6.))
                        .rounded_full()
                        .overflow_hidden()
                        .bg(alpha(color, 0x29))
                        .child(super::home::meter_fill(
                            SharedString::from(format!("meter-{}", card.label)),
                            share,
                            color,
                        )),
                ),
            )
        });
    let Some(trend) = spark else {
        return card_box.into_any_element();
    };
    let n = trend.steps.len();
    let bounds = trend.focus.layout.clone();
    let (moved, left, keyed) = (trend.on_scrub.clone(), trend.on_scrub.clone(), trend.on_scrub.clone());
    card_box
        .track_focus(&trend.focus.handle)
        .track_scroll(&trend.focus.layout)
        .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
            let bounds = bounds.bounds();
            moved(
                Some(step_at(event.position.x - bounds.left(), bounds.size.width, n)),
                window,
                cx,
            );
        })
        .on_hover(move |hovered, window, cx| {
            if !*hovered {
                left(None, window, cx);
            }
        })
        // A key pressed with the pointer still over it leaves the step, as a browser's pointer events do.
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_key_down(move |event, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            match event.keystroke.key.as_str() {
                "right" => keyed(Some((active.map_or(n - 1, |a| a + 1)).min(n - 1)), window, cx),
                "left" => keyed(Some(active.map_or(n - 1, |a| a.saturating_sub(1))), window, cx),
                // gasho-web lets the screen have Esc too.
                "escape" => return keyed(None, window, cx),
                _ => return,
            }
            cx.stop_propagation();
        })
        .focus_ring(Some(&trend.focus.handle))
        .ring_color(alpha(0xffffff, 0x66))
        .child(div().mt_auto().pt_3().h(px(SPARK_HEIGHT + 12.)).child(Sparkline {
            label,
            steps: trend.steps,
            active,
            reduced,
        }))
        .into_any_element()
}

/// The step at `x` across a trend `width` wide of `n` steps: the nearest (`Math.round`), within them.
fn step_at(x: Pixels, width: Pixels, n: usize) -> usize {
    let step = f32::from(width.round()) / (n - 1) as f32;
    (f32::from(x) / step + 0.5).floor().clamp(0., (n - 1) as f32) as usize
}

/// The number's characters, each closer to the next by [`TRACKING`] of the size: gpui spaces no letters.
fn tracked(text: &str, size: f32) -> impl Iterator<Item = Div> {
    text.chars()
        .map(move |c| div().mr(px(TRACKING * size)).child(SharedString::from(c.to_string())))
}

/// The change from `previous` to `value`, in percent to a tenth (`Math.round`); none from 0.
fn change(value: u64, previous: u64) -> Option<f64> {
    (previous != 0).then(|| {
        let percent = (value as f64 - previous as f64) / previous as f64 * 100.;
        (percent * 10. + 0.5).floor() / 10.
    })
}

/// A change in percent as the pill writes it: whole from 10 on, else to a tenth (`pctText`).
fn percent_text(change: f64) -> String {
    let change = change.abs();
    if change >= 10. {
        format!("{}%", change.round())
    } else {
        format!("{change:.1}%")
    }
}

/// The pill of the change, gray as neither good nor bad (`goodWhen="neither"`): a triangle up or down, and the change.
/// `what` it compares with shows over it.
fn change_pill(label: &'static str, change: f64, what: &'static str) -> Stateful<Div> {
    div()
        .id("change")
        .debug_selector(move || format!("stat-change-{label}"))
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .rounded_full()
        .px_2()
        .py(px(2.))
        .bg(alpha(0xffffff, 0x0f))
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .tabular_nums()
        .text_color(SUBTLE_FG())
        .when(change != 0., |b| b.child(triangle(change < 0.)))
        .child(percent_text(change))
        .tooltip(tooltip::text(what))
}

/// The pill's triangle, 8 square (`M5 1.5 9 7.5H1Z` of 10), pointing down where `down`.
fn triangle(down: bool) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let scale = f32::from(bounds.size.width) / 10.;
            let at = |x: f32, y: f32| {
                let y = if down { 10. - y } else { y };
                point(bounds.origin.x + px(x * scale), bounds.origin.y + px(y * scale))
            };
            let mut path = PathBuilder::fill();
            path.add_polygon(&[at(5., 1.5), at(9., 7.5), at(1., 7.5)], true);
            if let Ok(path) = path.build() {
                window.paint_path(path, SUBTLE_FG());
            }
        },
    )
    .flex_none()
    .size(px(8.))
}

/// A count as gasho-web writes it as it counts: to a tenth at most, in groups of three (`ja-JP`).
pub(super) fn tenths(value: f64) -> String {
    let tenths = (value * 10.).round().max(0.) as u64;
    match tenths % 10 {
        0 => grouped(tenths / 10),
        fraction => format!("{}.{fraction}", grouped(tenths / 10)),
    }
}

/// Tokens as gasho-web writes them as they count: whole below ten thousand, else at a glance ([`compact`]).
pub(super) fn tokens(value: f64) -> String {
    let whole = value.round().max(0.) as u64;
    if value < 10_000. {
        grouped(whole)
    } else {
        compact(whole)
    }
}

/// A point of the trend, across and down from its top left.
type At = (f32, f32);

/// The points of `steps` across `width`: the lowest [`SPARK_BOTTOM`] from the bottom, the highest [`SPARK_TOP`] from
/// the top; all at the bottom where they are all one.
fn points(steps: &[u64], width: f32) -> Vec<At> {
    let min = steps.iter().copied().min().unwrap_or(0) as f32;
    let span = steps.iter().copied().max().unwrap_or(1) as f32 - min;
    let span = if span == 0. { 1. } else { span };
    let step = width / (steps.len() - 1) as f32;
    steps
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let y = SPARK_TOP + (1. - (v as f32 - min) / span) * (SPARK_HEIGHT - SPARK_TOP - SPARK_BOTTOM);
            (i as f32 * step, y)
        })
        .collect()
}

/// The curves through `points` that never go beyond them (a monotone cubic, `monotonePath`): for each but the first,
/// its two control points and itself.
fn monotone(points: &[At]) -> Vec<[At; 3]> {
    let n = points.len();
    if n < 2 {
        return Vec::new();
    }
    let dx: Vec<f32> = points.windows(2).map(|p| p[1].0 - p[0].0).collect();
    let slope: Vec<f32> = points
        .windows(2)
        .zip(&dx)
        .map(|(p, &dx)| (p[1].1 - p[0].1) / if dx == 0. { 1e-9 } else { dx })
        .collect();
    let mut tangent = vec![0.; n];
    tangent[0] = slope[0];
    tangent[n - 1] = slope[n - 2];
    for i in 1..n - 1 {
        tangent[i] = if slope[i - 1] * slope[i] <= 0. {
            0.
        } else {
            (slope[i - 1] + slope[i]) / 2.
        };
    }
    for i in 0..n - 1 {
        let m = slope[i];
        if m == 0. {
            tangent[i] = 0.;
            tangent[i + 1] = 0.;
        } else {
            let (a, b) = (tangent[i] / m, tangent[i + 1] / m);
            let s = a * a + b * b;
            if s > 9. {
                let k = 3. / s.sqrt();
                tangent[i] = k * a * m;
                tangent[i + 1] = k * b * m;
            }
        }
    }
    (0..n - 1)
        .map(|i| {
            let h = dx[i] / 3.;
            let ((x0, y0), (x1, y1)) = (points[i], points[i + 1]);
            [
                (x0 + h, y0 + tangent[i] * h),
                (x1 - h, y1 - tangent[i + 1] * h),
                (x1, y1),
            ]
        })
        .collect()
}

/// How long the curves are, each cut in this many lines to measure.
fn length(start: At, curves: &[[At; 3]]) -> f32 {
    const PIECES: usize = 32;
    let mut from = start;
    let mut length = 0.;
    for &[c1, c2, to] in curves {
        let p0 = from;
        let mut last = p0;
        for k in 1..=PIECES {
            let t = k as f32 / PIECES as f32;
            let u = 1. - t;
            let along = |a: f32, b: f32, c: f32, d: f32| {
                u * u * u * a + 3. * u * u * t * b + 3. * u * t * t * c + t * t * t * d
            };
            let p = (along(p0.0, c1.0, c2.0, to.0), along(p0.1, c1.1, c2.1, to.1));
            length += ((p.0 - last.0).powi(2) + (p.1 - last.1).powi(2)).sqrt();
            last = p;
        }
        from = to;
    }
    length
}

/// The trend's line, its fill and its latest point, with the cursor on the step scrubbed to.
struct Sparkline {
    /// The card's, which it is kept by between its drawings.
    label: &'static str,
    steps: Vec<u64>,
    active: Option<usize>,
    reduced: bool,
}

/// What a sparkline keeps between its drawings.
struct Drawn {
    /// When it was first drawn: the line draws itself and the fill fades in from then.
    born: Instant,
    /// The latest point's opacity, and the cursor's.
    dot: Course,
    shown: Course,
    /// Where the cursor is, across and down.
    cursor: [Course; 2],
    /// Whether the cursor was on a step the drawing before: it jumps to the first it is put on.
    seen: bool,
}

/// What a sparkline draws at a frame.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Frame {
    points: Vec<At>,
    /// How much of the line is drawn, how opaque its fill is, and its latest point.
    pub(super) drawn: f32,
    pub(super) area: f32,
    pub(super) dot: f32,
    /// The cursor, where it is and how opaque.
    pub(super) cursor: (At, f32),
    /// How long after it was first drawn.
    #[cfg(test)]
    pub(super) since: Duration,
}

impl Element for Sparkline {
    /// When it was laid out: the time it is drawn at, as the number above it is laid out at its own.
    type RequestLayoutState = Instant;
    type PrepaintState = Frame;

    fn id(&self) -> Option<ElementId> {
        Some(self.label.into())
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
    ) -> (LayoutId, Instant) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = px(SPARK_HEIGHT).into();
        (window.request_layout(style, [], cx), cx.background_executor().now())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        &mut now: &mut Instant,
        window: &mut Window,
        _: &mut App,
    ) -> Frame {
        // As wide as the browser measures it (`Math.round(clientWidth)`).
        let points = points(&self.steps, f32::from(bounds.size.width.round()));
        let target = self.active.map(|i| points[i]);
        let dot = if target.is_some() { 0. } else { 1. };
        let shown = if target.is_some() { 1. } else { 0. };
        let id = id.expect("a sparkline has an id");
        let (frame, moving) = window.with_element_state(id, |drawn: Option<Drawn>, _| {
            let mut drawn = drawn.unwrap_or(Drawn {
                born: now,
                dot: Course::at(dot),
                shown: Course::at(shown),
                cursor: [Course::at(0.), Course::at(0.)],
                seen: false,
            });
            drawn.dot.set(dot, Timing::Css(DOT_FADE), now);
            drawn.shown.set(shown, Timing::Tween(CURSOR_FADE), now);
            match target {
                Some((x, y)) if drawn.seen => {
                    drawn.cursor[0].set(x, CURSOR, now);
                    drawn.cursor[1].set(y, CURSOR, now);
                }
                Some((x, y)) => drawn.cursor = [Course::at(x), Course::at(y)],
                None => {}
            }
            drawn.seen = target.is_some();
            let since = now.saturating_duration_since(drawn.born);
            let part = |tween: Tween, delay: Duration| {
                if self.reduced {
                    return 1.;
                }
                let along = since.saturating_sub(delay).as_secs_f32() / tween.duration.as_secs_f32();
                tween.ease.at(along.min(1.))
            };
            let frame = Frame {
                points: points.clone(),
                drawn: part(DRAW, DRAW_DELAY),
                area: part(AREA, AREA_DELAY),
                dot: drawn.dot.value(now),
                cursor: (
                    (drawn.cursor[0].value(now), drawn.cursor[1].value(now)),
                    drawn.shown.value(now),
                ),
                #[cfg(test)]
                since,
            };
            let entering = !self.reduced && since < AREA_DELAY + AREA.duration;
            let moving = entering
                || drawn.dot.moving(now)
                || drawn.shown.moving(now)
                || drawn.cursor.iter().any(|c| c.moving(now));
            ((frame, moving), drawn)
        });
        if moving {
            window.request_animation_frame();
        }
        #[cfg(test)]
        tests::FRAME.with_borrow_mut(|frames| frames.insert(self.label, frame.clone()));

        frame
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Instant,
        frame: &mut Frame,
        window: &mut Window,
        _: &mut App,
    ) {
        let at = |(x, y): At| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
        let (Some(&first), Some(&last)) = (frame.points.first(), frame.points.last()) else {
            return;
        };
        let curves = monotone(&frame.points);
        let trace = |path: &mut PathBuilder| {
            path.move_to(at(first));
            for &[c1, c2, to] in &curves {
                path.cubic_bezier_to(at(to), at(c1), at(c2));
            }
        };
        let color = |opacity: f32| Hsla::from(rgb(CHART_BLUE)).opacity(opacity);

        if frame.area > 0. {
            let mut area = PathBuilder::fill();
            trace(&mut area);
            area.line_to(at((last.0, SPARK_HEIGHT)));
            area.line_to(at((first.0, SPARK_HEIGHT)));
            area.close();
            if let Ok(path) = area.build() {
                window.paint_path(
                    path,
                    linear_gradient(
                        180.,
                        linear_color_stop(color(AREA_OPACITY * frame.area), 0.),
                        linear_color_stop(color(0.), 1.),
                    ),
                );
            }
        }

        let full = length(first, &curves);
        if frame.drawn > 0. {
            let mut line = PathBuilder::stroke(px(2.)).with_style(PathStyle::Stroke(StrokeOptions {
                line_width: 2.,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..StrokeOptions::default()
            }));
            if frame.drawn < 1. {
                line = line.dash_array(&[px(full * frame.drawn), px(full + 1.)]);
            }
            trace(&mut line);
            if let Ok(path) = line.build() {
                window.paint_path(path, color(1.));
            }
        }

        // A point ringed in the ground: its fill, under a stroke 2 wide in the ground.
        let ringed = |window: &mut Window, center: At, radius: f32, opacity: f32| {
            let ground = Hsla::from(BACKGROUND()).opacity(opacity);
            for (r, color) in [(radius + 1., ground), (radius - 1., color(opacity))] {
                let mut disc = PathBuilder::fill();
                let c = at(center);
                disc.move_to(point(c.x - px(r), c.y));
                disc.arc_to(point(px(r), px(r)), px(0.), false, true, point(c.x + px(r), c.y));
                disc.arc_to(point(px(r), px(r)), px(0.), false, true, point(c.x - px(r), c.y));
                if let Ok(path) = disc.build() {
                    window.paint_path(path, color);
                }
            }
        };
        if frame.dot > 0. {
            ringed(window, last, 4., frame.dot);
        }
        let ((x, y), opacity) = frame.cursor;
        if opacity > 0. {
            window.paint_quad(fill(
                Bounds::new(at((x - 0.5, 0.)), size(px(1.), px(SPARK_HEIGHT))),
                Hsla::from(rgb(0xffffff)).opacity(0.2 * opacity),
            ));
            ringed(window, (x, y), 4.5, opacity);
        }

        // The card cuts what it holds to its rounded corners (`overflow-hidden rounded-2xl`), the line's ends and its
        // latest point among it; gpui cuts to rectangles. Its bottom corners are the trend's: out of their round, the
        // page's ground, the tiles' own, is put back over them.
        let r = px(RADIUS_2XL);
        for (corner, toward) in [(bounds.bottom_left(), 1.), (bounds.bottom_right(), -1.)] {
            let side = point(corner.x, corner.y - r);
            let foot = point(corner.x + r * toward, corner.y);
            let mut cut = PathBuilder::fill();
            cut.move_to(side);
            cut.line_to(corner);
            cut.line_to(foot);
            cut.arc_to(point(r, r), px(0.), false, toward > 0., side);
            cut.close();
            if let Ok(path) = cut.build() {
                window.paint_path(path, BACKGROUND());
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use gasho_gpui::motion::CubicBezier;

    use super::*;

    thread_local! {
        /// By each card's label, the number it drew last, the line under it, and its sparkline's last frame.
        pub(in crate::ui) static NUMBER: RefCell<HashMap<&'static str, String>> = RefCell::default();
        pub(in crate::ui) static SUB: RefCell<HashMap<&'static str, String>> = RefCell::default();
        pub(in crate::ui) static FRAME: RefCell<HashMap<&'static str, Frame>> = RefCell::default();
    }

    // These are read by the home's tests, which run on Linux only.
    #[cfg(target_os = "linux")]
    impl Frame {
        pub(in crate::ui) fn point(&self, i: usize) -> (f32, f32) {
            self.points[i]
        }
    }

    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn number(label: &str) -> String {
        NUMBER.with_borrow(|shown| shown[label].clone())
    }

    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn sub(label: &str) -> String {
        SUB.with_borrow(|shown| shown[label].clone())
    }

    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn frame(label: &str) -> Frame {
        FRAME.with_borrow(|frames| frames[label].clone())
    }

    #[cfg(target_os = "linux")]
    /// How much of the line is drawn `since` the card was first drawn, and how opaque its fill is.
    pub(in crate::ui) fn entered(since: Duration) -> (f32, f32) {
        let part = |tween: Tween, delay: Duration| {
            tween
                .ease
                .at((since.saturating_sub(delay).as_secs_f32() / tween.duration.as_secs_f32()).min(1.))
        };
        (part(DRAW, DRAW_DELAY), part(AREA, AREA_DELAY))
    }

    #[cfg(target_os = "linux")]
    /// The number counting up to `to`, `since` the card was first drawn.
    pub(in crate::ui) fn counted_up(to: f32, since: Duration) -> f32 {
        to * COUNT_UP
            .ease
            .at((since.as_secs_f32() / COUNT_UP.duration.as_secs_f32()).min(1.))
    }

    #[test]
    fn the_motions_are_gasho_webs() {
        // stat-card.tsx: the count (1.1s at first, 0.22s after, EASE_OUT), the line's pathLength (1.1s after 0.15s,
        // EASE_OUT), the fill's opacity (0.8s after 0.5s, by the browser's ease-out), the cursor's springs, the latest
        // point's `transition: opacity .15s` and the cursor's opacity (0.12s).
        assert_eq!(COUNT_UP, Tween::new(1100, CubicBezier::new(0.23, 1., 0.32, 1.)));
        assert_eq!(COUNT, Tween::new(220, CubicBezier::new(0.23, 1., 0.32, 1.)));
        assert_eq!((DRAW, DRAW_DELAY), (COUNT_UP, Duration::from_millis(150)));
        assert_eq!(
            (AREA, AREA_DELAY),
            (
                Tween::new(800, CubicBezier::new(0., 0., 0.58, 1.)),
                Duration::from_millis(500)
            )
        );
        assert_eq!(CURSOR, Spring::new(600., 44., 0.5));
        assert_eq!(DOT_FADE, Tween::new(150, CubicBezier::new(0.25, 0.1, 0.25, 1.)));
        assert_eq!(CURSOR_FADE, Tween::new(120, CubicBezier::new(0., 0., 0.58, 1.)));
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn the_curve_is_gasho_webs_monotone_cubic() {
        // monotonePath of the points of these trends, 250 and 100 wide, as gasho-web writes them (node, `toFixed(2)`).
        let cases: [(&[u64], f32, &str); 3] = [
            (
                &[0, 3, 3, 1, 8, 2],
                250.,
                "M0.00 46.00C16.67 41.25 33.33 31.75 50.00 31.75C66.67 31.75 83.33 31.75 100.00 31.75C116.67 31.75 \
                 133.33 41.25 150.00 41.25C166.67 41.25 183.33 8.00 200.00 8.00C216.67 8.00 233.33 27.00 250.00 36.50",
            ),
            (
                &[5, 5, 5],
                100.,
                "M0.00 46.00C16.67 46.00 33.33 46.00 50.00 46.00C66.67 46.00 83.33 46.00 100.00 46.00",
            ),
            (
                &[0, 1, 10],
                100.,
                "M0.00 46.00C16.67 45.25 33.33 45.93 50.00 42.20C66.67 38.47 83.33 19.40 100.00 8.00",
            ),
        ];
        for (steps, width, web) in cases {
            let points = points(steps, width);
            let mut path = format!("M{:.2} {:.2}", points[0].0, points[0].1);
            for [c1, c2, to] in monotone(&points) {
                path += &format!(
                    "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
                    c1.0, c1.1, c2.0, c2.1, to.0, to.1
                );
            }
            assert_eq!(path, web, "{steps:?}");
        }
    }

    #[test]
    fn the_length_of_a_straight_curve_is_its_ends_distance() {
        let points = points(&[0, 10], 100.);
        let curves = monotone(&points);
        assert!(near(
            length(points[0], &curves),
            (100f32.powi(2) + 38f32.powi(2)).sqrt()
        ));
    }

    #[test]
    fn a_step_is_the_nearest_to_the_pointer_within_the_trend() {
        // 11 steps 300 across: 30 apart.
        assert_eq!(step_at(px(0.), px(300.), 11), 0);
        assert_eq!(step_at(px(14.9), px(300.), 11), 0);
        assert_eq!(step_at(px(15.), px(300.), 11), 1);
        assert_eq!(step_at(px(-40.), px(300.), 11), 0);
        assert_eq!(step_at(px(400.), px(300.), 11), 10);
    }

    #[test]
    fn the_pill_tells_the_change_as_gasho_web_rounds_it() {
        assert_eq!(change(5, 0), None);
        assert_eq!(change(15, 10), Some(50.));
        assert_eq!(change(10, 15), Some(-33.3));
        // Math.round: a half goes up, below 0 too (-12.25%).
        assert_eq!(change(351, 400), Some(-12.2));
        assert_eq!(change(1001, 800), Some(25.1));
        assert_eq!(percent_text(-33.3), "33%");
        // toFixed(1) below 10, and Math.round from it.
        assert_eq!(percent_text(9.96), "10.0%");
        assert_eq!(percent_text(12.5), "13%");
        assert_eq!(percent_text(2.5), "2.5%");
        assert_eq!(percent_text(-0.4), "0.4%");
        assert_eq!(percent_text(0.), "0.0%");
    }

    #[test]
    fn numbers_count_as_gasho_web_writes_them() {
        assert_eq!(tenths(0.), "0");
        assert_eq!(tenths(2.96), "3");
        assert_eq!(tenths(2.34), "2.3");
        assert_eq!(tenths(12_345.67), "12,345.7");
        assert_eq!(tokens(1_234.5), "1,235");
        assert_eq!(tokens(75_808.), "7.6万");
    }
}
