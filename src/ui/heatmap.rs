//! gasho-web's Activity Heatmap (`components/ui/activity-heatmap.tsx`): a calendar with a cell for each day, colored
//! by the quarter of the days with use it is in. Its cells grow in as it is first drawn, later down each week and along
//! the weeks. The pointer over a day, or the arrow keys once it has the focus, put a frame round the day and a tooltip
//! over it with the day's count and date.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gasho_gpui::dashboard::{HeatCell, Heatmap};
use gasho_gpui::motion::{Spring, Tween, ease};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, BoxShadow, Div, ElementId, FontWeight, GlobalElementId, HighlightStyle,
    HoverListenerMode, Hsla, InspectorElementId, LayoutId, MouseMoveEvent, Pixels, Point, ShapedLine, Style,
    StyledText, TextAlign, TextRun, Window, div, fill, hsla, point, prelude::*, px, quad, relative, rgb, size,
    transparent_black,
};

use super::ScrollFocus;
use super::anim::{Course, Timing};
use super::focus_ring::FocusRingExt;
use super::stat_card::Scrub;
use super::theme::{RADIUS_MD, RADIUS_XL, TwText, alpha};

/// The column of the weekdays' names, the row of the months' over the cells, and the gap between cells.
const LABEL_WIDTH: f32 = 20.;
const TOP: f32 = 18.;
const GAP: f32 = 3.;
/// The narrowest cell before the oldest weeks are left out, the widest, and the most weeks.
const MIN_CELL: f32 = 11.;
const MAX_CELL: f32 = 16.;
const WEEKS: usize = 53;
/// The steps of use on the tiles' near-black surface: the more use, the further from it (`dark:fill-white/[0.06]`,
/// then blue 900, 700, 500 and 300).
pub(super) const LEVELS: [u32; 5] = [0x191919, 0x1c398e, 0x1447e6, 0x2b7fff, 0x8ec5ff];
const NEUTRAL_500: u32 = 0x737373;
const NEUTRAL_100: u32 = 0xf5f5f5;
/// Each cell growing in, from this much of its size and transparent, as the heatmap is first drawn (`heat-cell`).
const ENTER: Tween = Tween::new(550, ease::WEB_EASE_OUT);
const ENTER_FROM: f32 = 0.4;
/// How much later each week's cells set off than the week before's, and each day's than the day above's.
const WEEK_DELAY: u64 = 12;
const DAY_DELAY: u64 = 20;
/// The frame round the day going to it and fading (`duration: 0.12`, framer-motion's `easeOut`).
const CURSOR: Tween = Tween::new(120, ease::FRAMER_EASE_OUT);
const CURSOR_WIDTH: f32 = 1.5;
/// The tooltip going to the day, and fading.
const TIP: Spring = Spring::new(520., 42., 0.6);
const TIP_FADE: Tween = Tween::new(140, ease::WEB_EASE_OUT);
/// The tooltip's room from the day under it, or from the top of the day over it.
const TIP_ABOVE: f32 = 12.;
const TIP_BELOW: f32 = 18.;
const TIP_MIN_WIDTH: f32 = 112.;
/// The month names' size and their baseline, and the weekday names' size (`text-[11px]`, `y={11}`, `text-[10.5px]`).
const MONTH_SIZE: f32 = 11.;
const MONTH_BASELINE: f32 = 11.;
const WEEKDAY_SIZE: f32 = 10.5;
const WEEKDAYS: [&str; 7] = ["日", "月", "火", "水", "木", "金", "土"];

/// The weeks shown across `width`, and how wide each cell is: the oldest weeks are left out where cells would be
/// narrower than [`MIN_CELL`].
pub(super) fn fit(width: f32) -> (usize, f32) {
    let inner = (width - LABEL_WIDTH).max(40.);
    let weeks = (((inner + GAP) / (MIN_CELL + GAP)).floor() as usize).clamp(4, WEEKS);
    (weeks, ((inner - (weeks - 1) as f32 * GAP) / weeks as f32).min(MAX_CELL))
}

/// A heatmap of days.
pub(super) struct ActivityHeatmap {
    pub(super) map: Rc<Heatmap>,
    /// How wide it is, as the browser measures it (`Math.round(clientWidth)`).
    pub(super) width: f32,
    /// What is counted ("トークン"), and how a count is written.
    pub(super) unit: &'static str,
    pub(super) format: fn(u64) -> String,
    pub(super) focus: ScrollFocus,
    /// The day pointed at: its week and its weekday (`week * 7 + weekday`).
    pub(super) active: Option<usize>,
    /// Points at a day, or at none.
    pub(super) on_scrub: Rc<Scrub>,
    pub(super) reduced: bool,
}

/// The heatmap, with what it sums up over it and its key under it; where `reduced`, its cells are there at once.
pub(super) fn activity_heatmap(heatmap: ActivityHeatmap) -> AnyElement {
    let ActivityHeatmap {
        map,
        width,
        unit,
        format,
        focus,
        active,
        on_scrub,
        reduced,
    } = heatmap;
    let (weeks, cell) = fit(width);
    let active = active.filter(|&i| i < map.cells.len());
    let span = if weeks >= 52 {
        "過去1年".to_owned()
    } else if weeks >= 8 {
        format!("過去 {} か月", (weeks as f32 / 4.345).round())
    } else {
        format!("過去 {weeks} 週間")
    };
    let summary = format!("{span}で {} {unit}", format(map.total));
    let best = map
        .best
        .as_ref()
        .and_then(|(date, value)| Some((day_title(map.cells.iter().find(|c| c.date == *date)?), *value)));
    #[cfg(test)]
    tests::TEXTS.set((
        summary.clone(),
        best.as_ref()
            .map(|(title, value)| format!("最も多い日 {title} · {}", format(*value))),
    ));
    let header = div()
        .mb_3()
        .flex()
        .flex_wrap()
        .items_baseline()
        .justify_between()
        .gap_x_4()
        .gap_y_1()
        .child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .text_color(rgb(NEUTRAL_100))
                .child(summary),
        )
        .when_some(best, |b, (title, value)| {
            b.child(
                div()
                    .debug_selector(|| "heatmap-best".into())
                    .flex()
                    .text_size(px(12.))
                    .text_color(rgb(NEUTRAL_500))
                    .child(format!("最も多い日 {title} · "))
                    .child(div().tabular_nums().child(format(value))),
            )
        });

    let day = active.map(|i| {
        let day = &map.cells[i];
        (format(day.value), unit, day_title(day))
    });
    #[cfg(test)]
    tests::TIP_TEXT.set(
        day.as_ref()
            .map(|(count, unit, title)| (format!("{count} {unit}"), title.clone())),
    );
    let tip = tip_box(day);
    let pitch = cell + GAP;
    let days = map.cells.len();
    let bounds = focus.layout.clone();
    let (moved, left, keyed) = (on_scrub.clone(), on_scrub.clone(), on_scrub);
    let grid = div()
        .id("heatmap")
        .debug_selector(|| "heatmap".into())
        .rounded(px(RADIUS_MD))
        .track_focus(&focus.handle)
        .track_scroll(&focus.layout)
        .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
            let at = event.position - bounds.bounds().origin;
            moved(day_at(at, pitch, days), window, cx);
        })
        .on_hover(move |hovered, window, cx| {
            if !*hovered {
                left(None, window, cx);
            }
        })
        // A key pressed with the pointer still over it leaves it pointed at, as a browser's pointer events do.
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_key_down(move |event, window, cx| {
            let key = event.keystroke.key.as_str();
            if key == "escape" {
                // One Esc does one thing: once it lets the day go, the screen does not take it too.
                if active.is_none() {
                    return;
                }
                keyed(None, window, cx);
            } else if let Some(to) = stepped(active, key, weeks, days) {
                keyed(Some(to), window, cx);
            } else {
                return;
            }
            cx.stop_propagation();
        })
        .focus_ring(Some(&focus.handle))
        .ring_color(alpha(0xffffff, 0x4d))
        .child(Grid {
            map,
            cell,
            width,
            active,
            reduced,
            tip: Some(tip),
        });

    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .child(header)
        .child(grid)
        .child(
            div()
                .mt_3()
                .flex()
                .items_center()
                .justify_end()
                .gap_2()
                .text_size(px(11.5))
                .text_color(rgb(NEUTRAL_500))
                .child("少ない")
                .child(
                    div()
                        .flex()
                        .gap(px(3.))
                        .children(LEVELS.iter().enumerate().map(|(i, &color)| {
                            div()
                                .debug_selector(move || format!("heatmap-swatch-{i}"))
                                .size(px(11.))
                                .rounded(px(3.))
                                .bg(rgb(color))
                        })),
                )
                .child("多い"),
        )
        .into_any_element()
}

/// "2026-12-13" of a Sunday → "2026年12月13日(日)", as `Intl.DateTimeFormat("ja-JP")` writes it with the weekday.
fn day_title(day: &HeatCell) -> String {
    let mut parts = day.date.split('-').map(|p| p.trim_start_matches('0'));
    let date = match (parts.next(), parts.next(), parts.next()) {
        (Some(y), Some(m), Some(d)) => format!("{y}年{m}月{d}日"),
        _ => day.date.clone(),
    };
    format!("{date}({})", WEEKDAYS[day.row])
}

/// The day at `at` from the top left, of `days` in cells `pitch` apart with their gaps; none off them (past the
/// latest week, the days are more than there are).
fn day_at(at: Point<Pixels>, pitch: f32, days: usize) -> Option<usize> {
    let (x, y) = (f32::from(at.x) - LABEL_WIDTH, f32::from(at.y) - TOP);
    if x < 0. || y < 0. || y >= 7. * pitch {
        return None;
    }
    let day = (x / pitch).floor() as usize * 7 + (y / pitch).floor() as usize;
    (day < days).then_some(day)
}

/// The day an arrow `key` points at from `active`, of `days` in `weeks` weeks: from the latest week's Sunday where
/// none is; not past the first week or the last day. None for another key.
fn stepped(active: Option<usize>, key: &str, weeks: usize, days: usize) -> Option<usize> {
    let (across, down) = match key {
        "right" => (1, 0),
        "left" => (-1, 0),
        "down" => (0, 1),
        "up" => (0, -1),
        _ => return None,
    };
    let from = active.unwrap_or((weeks - 1) * 7);
    let week = (from as i64 / 7 + across).clamp(0, weeks as i64 - 1);
    let day = (from as i64 % 7 + down).clamp(0, 6);
    let to = (week * 7 + day) as usize;
    Some(if to < days { to } else { from })
}

/// The corners of a cell `cell` wide (`rx={Math.min(3, cell / 4)}`), and of the frame round it.
fn cell_radius(cell: f32) -> f32 {
    3_f32.min(cell / 4.)
}

fn cursor_radius(cell: f32) -> f32 {
    4_f32.min(cell / 3.)
}

/// How long after the heatmap is first drawn the cell of `week` and `day` sets off.
fn delay(week: usize, day: usize) -> Duration {
    Duration::from_millis(WEEK_DELAY * week as u64 + DAY_DELAY * day as u64)
}

/// How far a cell has grown in, 0 to 1, `since` it was first drawn.
fn grown(since: Duration, week: usize, day: usize) -> f32 {
    let along = since.saturating_sub(delay(week, day)).as_secs_f32() / ENTER.duration.as_secs_f32();
    ENTER.ease.at(along.min(1.))
}

/// The tooltip's top left for a day at `day` (the middle of its top) of a tooltip `tip` large, in a heatmap `width`
/// wide: over the day, or under it where the top has no room; within the width.
fn placed(day: (f32, f32), tip: (f32, f32), width: f32) -> (f32, f32) {
    let ((x, y), (w, h)) = (day, tip);
    let left = (x - w / 2.).clamp(0., (width - w).max(0.));
    let top = if y - h - TIP_ABOVE < 0. {
        y + TIP_BELOW
    } else {
        y - h - TIP_ABOVE
    };
    (left, top)
}

/// The tooltip, with a day's count, what is counted and its date; empty while it fades out.
fn tip_box(day: Option<(String, &'static str, String)>) -> Div {
    div()
        .min_w(px(TIP_MIN_WIDTH))
        .rounded(px(RADIUS_XL))
        .bg(alpha(0x171717, 0xf2))
        .px_3()
        .py_2()
        .text_size(px(12.))
        .whitespace_nowrap()
        // `ring-1 ring-white/[0.07]` over `shadow-lg`.
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), alpha(0xffffff, 0x12).into()).spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(10.), hsla(0., 0., 0., 0.1))
                .blur_radius(px(15.))
                .spread_radius(px(-3.)),
            BoxShadow::new(px(0.), px(4.), hsla(0., 0., 0., 0.1))
                .blur_radius(px(6.))
                .spread_radius(px(-4.)),
        ])
        .when_some(day, |b, (count, unit, title)| {
            let text = format!("{count} {unit}");
            let unit_at = text.len() - unit.len();
            b.child(
                div()
                    .debug_selector(|| "heatmap-tip-count".into())
                    .font_weight(FontWeight::MEDIUM)
                    .tabular_nums()
                    .text_color(rgb(NEUTRAL_100))
                    .child(StyledText::new(text.clone()).with_highlights([(
                        unit_at..text.len(),
                        HighlightStyle {
                            color: Some(rgb(NEUTRAL_500).into()),
                            font_weight: Some(FontWeight::NORMAL),
                            ..HighlightStyle::default()
                        },
                    )])),
            )
            .child(
                div()
                    .debug_selector(|| "heatmap-tip-date".into())
                    .mt(px(2.))
                    .text_color(rgb(NEUTRAL_500))
                    .child(title),
            )
        })
}

/// The heatmap's names of months and weekdays, its cells, the frame round the day pointed at, and the tooltip.
struct Grid {
    map: Rc<Heatmap>,
    cell: f32,
    width: f32,
    active: Option<usize>,
    reduced: bool,
    tip: Option<Div>,
}

/// What a heatmap keeps between its drawings.
struct Drawn {
    /// When each day's cell was first drawn, which it grows in from.
    born: HashMap<String, Instant>,
    /// The frame's left, top and opacity; the tooltip's.
    cursor: [Course; 3],
    tip: [Course; 3],
    /// Whether the tooltip was on a day the drawing before: it jumps to the first it is put on.
    seen: bool,
}

/// What a heatmap draws at a frame.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Frame {
    /// How far each cell has grown in.
    pub(super) cells: Vec<f32>,
    /// The frame's left and top and how opaque it is; the tooltip's.
    pub(super) cursor: ((f32, f32), f32),
    pub(super) tip: ((f32, f32), f32),
    /// How large the tooltip is.
    pub(super) tip_size: (f32, f32),
    /// The baselines of the month names and the weekday names.
    pub(super) baselines: (f32, Vec<f32>),
    /// How wide it takes itself to be, which its cells are fitted to.
    pub(super) width: f32,
    /// How long after the first cell was drawn.
    #[cfg(test)]
    pub(super) since: Duration,
}

/// A name at its place: its line, and its top left.
type Label = (ShapedLine, Point<Pixels>);

pub(super) struct Prepainted {
    frame: Frame,
    labels: Vec<Label>,
    tip: AnyElement,
}

impl Grid {
    /// The left and top of the cell of `week` and `day`.
    fn at(&self, week: usize, day: usize) -> (f32, f32) {
        let pitch = self.cell + GAP;
        (LABEL_WIDTH + week as f32 * pitch, TOP + day as f32 * pitch)
    }

    /// The names of the months and of Monday, Wednesday and Friday, in neutral 500: the months on their baseline
    /// ([`MONTH_BASELINE`]), the weekdays with the middle of their x-height at the middle of their row
    /// (`dominant-baseline: middle`).
    fn labels(&self, origin: Point<Pixels>, window: &mut Window) -> (Vec<Label>, (f32, Vec<f32>)) {
        let font = window.text_style().font();
        let font_id = window.text_system().resolve_font(&font);
        let mut labels = Vec::new();
        let mut put = |text: &str, size: f32, left: f32, baseline: f32, window: &mut Window| {
            let run = TextRun {
                len: text.len(),
                font: font.clone(),
                color: rgb(NEUTRAL_500).into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window
                .text_system()
                .shape_line(text.to_owned().into(), px(size), &[run], None);
            // Drawn in a line just as high as the font: its baseline is its ascent down.
            let top = px(baseline) - line.ascent;
            labels.push((line, origin + point(px(left), top)));
        };
        for (week, name) in &self.map.months {
            put(name, MONTH_SIZE, self.at(*week, 0).0, MONTH_BASELINE, window);
        }
        let middle = f32::from(window.text_system().x_height(font_id, px(WEEKDAY_SIZE))) / 2.;
        let weekdays: Vec<f32> = [1, 3, 5].map(|day| self.at(0, day).1 + self.cell / 2. + middle).into();
        for (&day, &baseline) in [1, 3, 5].iter().zip(&weekdays) {
            put(WEEKDAYS[day], WEEKDAY_SIZE, 0., baseline, window);
        }
        (labels, (MONTH_BASELINE, weekdays))
    }
}

impl Element for Grid {
    /// When it was laid out: the time it is drawn at.
    type RequestLayoutState = Instant;
    type PrepaintState = Prepainted;

    fn id(&self) -> Option<ElementId> {
        Some("heat-grid".into())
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
        style.size.height = px(TOP + 7. * self.cell + 6. * GAP + 2.).into();
        (window.request_layout(style, [], cx), cx.background_executor().now())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        &mut now: &mut Instant,
        window: &mut Window,
        cx: &mut App,
    ) -> Prepainted {
        let target = self.active.map(|i| (i / 7, i % 7));
        let (week, day) = target.unwrap_or((0, 0));
        let (left, top) = self.at(week, day);
        let shown = if target.is_some() { 1. } else { 0. };
        let cursor = Timing::Tween(if self.reduced { CURSOR.lasting(0) } else { CURSOR });
        let id = id.expect("a heatmap has an id");
        let tip = self.tip.take().expect("a heatmap is prepainted once");
        let (frame, mut tip, moving) = window.with_element_state(id, |drawn: Option<Drawn>, window| {
            let mut drawn = drawn.unwrap_or_else(|| Drawn {
                born: HashMap::new(),
                cursor: [left - 1., top - 1., shown].map(Course::at),
                tip: [Course::at(0.), Course::at(0.), Course::at(shown)],
                seen: false,
            });
            // A day comes in as the latest, or as an older week where it gets wider: only its cell grows in.
            drawn
                .born
                .retain(|date, _| self.map.cells.iter().any(|c| c.date == *date));
            for c in &self.map.cells {
                drawn.born.entry(c.date.clone()).or_insert(now);
            }
            for (course, to) in drawn.cursor.iter_mut().zip([left - 1., top - 1., shown]) {
                course.set(to, cursor, now);
            }
            drawn.tip[2].set(shown, Timing::Tween(TIP_FADE), now);
            let mut tip = tip.opacity(drawn.tip[2].value(now)).into_any_element();
            let tip_size = tip.layout_as_root(AvailableSpace::min_size(), window, cx);
            let tip_size = (f32::from(tip_size.width), f32::from(tip_size.height));
            if target.is_some() {
                let (x, y) = placed((left + self.cell / 2., top), tip_size, self.width);
                if drawn.seen {
                    drawn.tip[0].set(x, Timing::Spring(TIP), now);
                    drawn.tip[1].set(y, Timing::Spring(TIP), now);
                } else {
                    drawn.tip[0] = Course::at(x);
                    drawn.tip[1] = Course::at(y);
                }
            }
            drawn.seen = target.is_some();

            #[cfg(test)]
            let first = drawn.born.values().min().copied().unwrap_or(now);
            let since = |date: &str| now.saturating_duration_since(drawn.born.get(date).copied().unwrap_or(now));
            let cells: Vec<f32> = self
                .map
                .cells
                .iter()
                .map(|c| {
                    if self.reduced {
                        1.
                    } else {
                        grown(since(&c.date), c.column, c.row)
                    }
                })
                .collect();
            let value = |courses: &[Course; 3]| ((courses[0].value(now), courses[1].value(now)), courses[2].value(now));
            let frame = Frame {
                cursor: value(&drawn.cursor),
                tip: value(&drawn.tip),
                tip_size,
                baselines: (0., Vec::new()),
                width: self.width,
                #[cfg(test)]
                since: now.saturating_duration_since(first),
                cells,
            };
            let moving =
                frame.cells.iter().any(|&c| c < 1.) || drawn.cursor.iter().chain(&drawn.tip).any(|c| c.moving(now));
            ((frame, tip, moving), drawn)
        });
        if moving {
            window.request_animation_frame();
        }
        let ((x, y), _) = frame.tip;
        tip.prepaint_at(bounds.origin + point(px(x), px(y)), window, cx);
        let (labels, baselines) = self.labels(bounds.origin, window);
        let frame = Frame { baselines, ..frame };
        #[cfg(test)]
        tests::FRAME.set(Some(frame.clone()));

        Prepainted { frame, labels, tip }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Instant,
        prepainted: &mut Prepainted,
        window: &mut Window,
        cx: &mut App,
    ) {
        let at = |x: f32, y: f32| bounds.origin + point(px(x), px(y));
        for (line, origin) in &prepainted.labels {
            let height = line.ascent + line.descent;
            line.paint(*origin, height, TextAlign::Left, None, window, cx).ok();
        }
        let frame = &prepainted.frame;
        // Each cell grows in from its middle, its corners with it (`transform-box: fill-box`).
        let radius = cell_radius(self.cell);
        for (c, &grown) in self.map.cells.iter().zip(&frame.cells) {
            if grown <= 0. {
                continue;
            }
            let scale = ENTER_FROM + (1. - ENTER_FROM) * grown;
            let (left, top) = self.at(c.column, c.row);
            let side = self.cell * scale;
            let inset = (self.cell - side) / 2.;
            window.paint_quad(
                fill(
                    Bounds::new(at(left + inset, top + inset), size(px(side), px(side))),
                    Hsla::from(rgb(LEVELS[usize::from(c.level)])).opacity(grown),
                )
                .corner_radii(px(radius * scale)),
            );
        }
        // A stroke on the edge of a square 2 larger than the cell: gpui draws a border inside its bounds.
        let ((x, y), opacity) = frame.cursor;
        if opacity > 0. {
            let half = CURSOR_WIDTH / 2.;
            let side = self.cell + 2. + CURSOR_WIDTH;
            window.paint_quad(quad(
                Bounds::new(at(x - half, y - half), size(px(side), px(side))),
                px(cursor_radius(self.cell) + half),
                transparent_black(),
                px(CURSOR_WIDTH),
                Hsla::from(rgb(0xffffff)).opacity(opacity),
                Default::default(),
            ));
        }
        if frame.tip.1 > 0. {
            prepainted.tip.paint(window, cx);
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::cell::RefCell;

    use super::*;

    thread_local! {
        pub(in crate::ui) static FRAME: RefCell<Option<Frame>> = const { RefCell::new(None) };
        /// What it sums up, and its best day.
        pub(in crate::ui) static TEXTS: RefCell<(String, Option<String>)> = const { RefCell::new((String::new(), None)) };
        /// The tooltip's count with what is counted, and date.
        pub(in crate::ui) static TIP_TEXT: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    }

    // These are read by the home's tests, which run on Linux only.
    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn texts() -> (String, Option<String>) {
        TEXTS.with_borrow(Clone::clone)
    }

    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn tip() -> Option<(String, String)> {
        TIP_TEXT.with_borrow(Clone::clone)
    }

    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn title(date: &str, weekday: usize) -> String {
        day_title(&cell(date, weekday))
    }

    #[cfg(target_os = "linux")]
    /// What the heatmap drew last.
    pub(in crate::ui) fn frame() -> Frame {
        FRAME.with_borrow(|frame| frame.clone().expect("the heatmap is drawn"))
    }

    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn grown_at(since: Duration, week: usize, day: usize) -> f32 {
        grown(since, week, day)
    }

    #[cfg(target_os = "linux")]
    pub(in crate::ui) fn placed_at(day: (f32, f32), tip: (f32, f32), width: f32) -> (f32, f32) {
        placed(day, tip, width)
    }

    fn cell(date: &str, row: usize) -> HeatCell {
        HeatCell {
            column: 0,
            row,
            date: date.into(),
            value: 0,
            level: 0,
        }
    }

    #[test]
    fn the_weeks_fit_the_width_as_gasho_web_fits_them() {
        // A year where it is wide; the oldest weeks left out of 11-wide cells, 4 weeks at the least.
        assert_eq!(fit(950.), (53, (930. - 52. * 3.) / 53.));
        assert_eq!(fit(1200.), (53, 16.));
        assert_eq!(fit(500.), (34, (480. - 33. * 3.) / 34.));
        assert_eq!(fit(30.), (4, (40. - 9.) / 4.));
    }

    #[test]
    fn the_corners_are_gasho_webs() {
        assert_eq!((cell_radius(14.6), cell_radius(11.)), (3., 2.75));
        assert_eq!((cursor_radius(14.6), cursor_radius(11.)), (4., 11. / 3.));
    }

    #[test]
    fn a_day_is_written_with_its_weekday() {
        assert_eq!(day_title(&cell("2026-12-13", 0)), "2026年12月13日(日)");
        assert_eq!(day_title(&cell("2026-01-05", 1)), "2026年1月5日(月)");
    }

    #[test]
    fn the_pointer_is_on_the_day_whose_cell_or_gap_after_it_it_is_over() {
        let pitch = 14.;
        let at = |x: f32, y: f32| point(px(LABEL_WIDTH + x), px(TOP + y));
        // 4 weeks, the last up to its Tuesday: 3 * 7 + 3 days.
        assert_eq!(day_at(at(0., 0.), pitch, 24), Some(0));
        assert_eq!(day_at(at(13.9, 13.9), pitch, 24), Some(0));
        assert_eq!(day_at(at(14., 14.), pitch, 24), Some(8));
        assert_eq!(day_at(at(3. * 14., 2. * 14.), pitch, 24), Some(23));
        assert_eq!(day_at(at(3. * 14., 3. * 14.), pitch, 24), None);
        assert_eq!(day_at(at(-0.1, 0.), pitch, 24), None);
        assert_eq!(day_at(at(0., -0.1), pitch, 24), None);
        assert_eq!(day_at(at(4. * 14., 0.), pitch, 24), None);
        assert_eq!(day_at(at(0., 7. * 14.), pitch, 24), None);
    }

    #[test]
    fn the_arrows_step_from_the_latest_sunday_and_stop_at_the_ends() {
        // 4 weeks, the last up to its Tuesday.
        assert_eq!(stepped(None, "left", 4, 24), Some(14));
        assert_eq!(stepped(None, "right", 4, 24), Some(21));
        assert_eq!(stepped(None, "down", 4, 24), Some(22));
        assert_eq!(stepped(None, "up", 4, 24), Some(21));
        assert_eq!(stepped(Some(23), "down", 4, 24), Some(23));
        assert_eq!(stepped(Some(18), "right", 4, 24), Some(18));
        assert_eq!(stepped(Some(16), "right", 4, 24), Some(23));
        assert_eq!(stepped(Some(3), "left", 4, 24), Some(3));
        assert_eq!(stepped(Some(6), "down", 4, 24), Some(6));
        assert_eq!(stepped(Some(7), "up", 4, 24), Some(7));
        assert_eq!(stepped(Some(7), "enter", 4, 24), None);
    }

    #[test]
    fn the_tooltip_is_over_the_day_or_under_it_within_the_width() {
        // 54 high: over a day 66 down, under one 65 down.
        assert_eq!(placed((100., 66.), (130., 54.), 900.), (35., 0.));
        assert_eq!(placed((100., 65.), (130., 54.), 900.), (35., 83.));
        assert_eq!(placed((20., 100.), (130., 54.), 900.), (0., 34.));
        assert_eq!(placed((890., 100.), (130., 54.), 900.), (770., 34.));
        assert_eq!(placed((50., 100.), (130., 54.), 100.), (0., 34.));
        assert_eq!(placed((80., 100.), (130., 54.), 100.), (0., 34.));
    }

    #[test]
    fn the_cells_grow_in_as_gasho_webs() {
        assert_eq!(delay(52, 6), Duration::from_millis(744));
        assert_eq!(grown(Duration::ZERO, 0, 0), 0.);
        assert_eq!(grown(Duration::from_millis(43), 2, 1), 0.);
        assert_eq!(grown(Duration::from_millis(1294), 52, 6), 1.);
        let half = grown(Duration::from_millis(44 + 275), 2, 1);
        assert_eq!(half, ease::WEB_EASE_OUT.at(0.5));
        assert_eq!(
            (ENTER.duration, ENTER.ease, ENTER_FROM),
            (Duration::from_millis(550), ease::WEB_EASE_OUT, 0.4)
        );
    }

    #[test]
    fn the_frame_and_the_tooltip_move_as_gasho_webs() {
        assert_eq!(
            (CURSOR.duration, CURSOR.ease, CURSOR_WIDTH),
            (Duration::from_millis(120), ease::FRAMER_EASE_OUT, 1.5)
        );
        assert_eq!(
            (TIP, TIP_FADE.duration, TIP_FADE.ease),
            (
                Spring::new(520., 42., 0.6),
                Duration::from_millis(140),
                ease::WEB_EASE_OUT
            )
        );
    }
}
