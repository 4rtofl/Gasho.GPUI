// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of Web's `Body`, from the spec already normalized by `check_visual`.

use egpui::{
    AreaGoodWhen, BarChart, BarChartVariant, BarDatum, BarSeries, CandlestickBar, CandlestickChart, CandlestickLocale,
    CandlestickTimeframe, ChartPoint, DonutChart, DonutChartVariant, DonutDatum, Earnings, EarningsPeriod,
    EarningsSource, FunnelChart, FunnelStage, GoodWhen, HeatDay, InteractiveAreaChart, StatCard, TrafficCard,
    TrafficChannel, TrafficPoint, TrafficRange,
};
use gasho_gpui::dashboard::civil_from_days;
use gasho_gpui::i18n::{self, JAPANESE, dates};
use gasho_gpui::reply_visual::{Format, MAX_SERIES, Style, currency_digits};
use gasho_gpui::usage::parse_iso;
use gpui::{AnyElement, App, SharedString, Window, canvas, div, hsla, prelude::*, px};
use serde_json::Value;

use super::data_table;
use crate::ui::conversation_pick::{Kind, Path};
use crate::ui::detail::VisualTurn;
use crate::ui::markdown_view::{Md, sideways_only};
use crate::ui::theme::{BACKGROUND, alpha, css_shadow, rgb, with_ring};
use crate::ui::touch::ScrollsAcross as _;
use crate::ui::{anim, focus_ring, heatmap, stat_card, tooltip, touch};

pub(super) const SERIES: [u32; MAX_SERIES] = [
    0x338ced, 0xe76624, 0x00a888, 0xd28e05, 0xe24d8b, 0x0aac23, 0x9887ef, 0xeb6263,
];

/// The text of a chart that has nothing to draw.
const NO_DATA: &str = "visuals-no-data";

fn animated(turn: VisualTurn, reduced: bool) -> bool {
    turn != VisualTurn::Past && !reduced
}

pub(super) fn draw(key: &str, spec: &Value, md: &Md, path: &Path) -> Option<AnyElement> {
    let animate = animated(md.visual_turn, anim::motion_reduced(md.cx));
    let id = SharedString::from(format!("{key}-part"));
    let part = match spec["component"].as_str()? {
        "stat-card" => {
            let cards = spec["stats"]
                .as_array()?
                .iter()
                .enumerate()
                .map(|(i, s)| stat(SharedString::from(format!("{key}-stat-{i}")), s, spec, animate))
                .collect();
            return Some(
                StatGrid {
                    id,
                    cards,
                    wide: md.wide,
                }
                .into_any_element(),
            );
        }
        "donut-chart" => {
            let format = Format::read(spec.get("format"))?;
            let data = spec["data"].as_array()?;
            let numbers = donut_numbers(&data.iter().map(|d| number(&d["value"])).collect::<Vec<_>>());
            let data = data
                .iter()
                .enumerate()
                .map(|(i, d)| DonutDatum::new(text(d, "label"), number(&d["value"])).color(rgb(SERIES[i])))
                .collect();
            DonutChart::new(id)
                .data(data)
                .variant(if spec["variant"] == "semi" {
                    DonutChartVariant::Semi
                } else {
                    DonutChartVariant::Donut
                })
                .center_label(text_or(spec, "centerLabel", "visuals-total"))
                .format_value(move |n| format.full(total_or_part(n, &numbers)))
                .size(200.)
                .animated(animate)
                .into_any_element()
        }
        "activity-heatmap" => {
            let format = Format::read(spec.get("format"))?;
            let days = spec["days"].as_array()?;
            let end = text(days.last()?, "date");
            let weeks = weeks(days.first()?["date"].as_str()?, &end)?;
            let data = days
                .iter()
                .map(|d| HeatDay::new(text(d, "date"), number(&d["value"])))
                .collect();
            let unit = text_or(spec, "unit", "visuals-unit");
            let map = heatmap::calendar(id.clone(), data, end, weeks, unit, animate).format(move |n| format.full(n));
            // EGPUI drops weeks that do not fit, including them neither in the cells nor in the total.
            div()
                .id(id)
                .debug_selector(|| "heatmap-box".into())
                .scroll_across()
                .map(sideways_only)
                .child(
                    div()
                        .debug_selector(|| "heatmap-weeks".into())
                        .min_w(px(heatmap::label_width() + 14. * weeks as f32 - 3.))
                        .child(heatmap::growing(SharedString::from(format!("{key}-born")), map)),
                )
                .into_any_element()
        }
        "bar-chart" => {
            let format = Format::read(spec.get("format"))?;
            let tick = format.clone();
            let series = spec["series"].as_array()?;
            BarChart::new(id)
                .data(
                    bars(spec)?
                        .into_iter()
                        .map(|(label, values)| {
                            values
                                .into_iter()
                                .fold(BarDatum::new(label), |bar, (key, value)| bar.value(key, value))
                        })
                        .collect(),
                )
                .series(
                    series
                        .iter()
                        .enumerate()
                        .map(|(i, s)| BarSeries::new(text(s, "key"), text(s, "label")).color(rgb(SERIES[i])))
                        .collect(),
                )
                .variant(if spec["variant"] == "stacked" {
                    BarChartVariant::Stacked
                } else {
                    BarChartVariant::Grouped
                })
                .height(220.)
                .format_value(move |n| format.full(n))
                .format_tick(move |n| tick.tick(n))
                .show_legend(series.len() > 1)
                .labels(|l| {
                    l.total = i18n::text("visuals-total").into();
                    l.empty = i18n::text(NO_DATA).into();
                })
                .lean_labels(true)
                .animated(animate)
                .into_any_element()
        }
        "funnel-chart" => {
            let format = Format::read(spec.get("format"))?;
            // One series, so one colour (EasyUI's is a gradient of two).
            let stages = spec["stages"]
                .as_array()?
                .iter()
                .map(|s| FunnelStage::new(text(s, "label"), number(&s["value"])).color(rgb(SERIES[0])))
                .collect();
            FunnelChart::new(id)
                .stages(stages)
                .format_value(move |n| format.full(n))
                .labels(|l| {
                    l.conversion = i18n::text("visuals-conversion").into();
                    l.drop_prefix = i18n::text("visuals-biggest-drop").into();
                    l.value = i18n::text("visuals-count").into();
                    l.of_top = i18n::text("visuals-of-first-stage").into();
                    l.next = i18n::text("visuals-to-next-stage").into();
                    l.empty = i18n::text(NO_DATA).into();
                })
                // Gasho: a stage larger than the one before it says 「+16%」, not 「−-16%」.
                .signed_changes(true)
                .chip_background(BACKGROUND())
                .animated(animate)
                .into_any_element()
        }
        "traffic-card" => {
            let format = Format::read(spec.get("format"))?;
            let channels = spec["channels"].as_array()?;
            let ids: Vec<String> = channels.iter().map(|c| text(c, "id")).collect();
            let ranges = spec["ranges"].as_array()?;
            let numbers = traffic_numbers(ranges, &ids);
            let ranges = ranges.iter().map(|r| traffic_range(r, &ids)).collect::<Option<_>>()?;
            let (title, unit) = traffic_words(spec);
            TrafficCard::new(id)
                .ranges(ranges)
                .channels(
                    channels
                        .iter()
                        .enumerate()
                        .map(|(i, c)| TrafficChannel::new(text(c, "id"), text(c, "label")).color(rgb(SERIES[i])))
                        .collect(),
                )
                .title(title)
                .unit(unit)
                .format(move |n| format.full(total_or_part(n, &numbers)))
                .height(200.)
                .value_size(if md.wide { 40. } else { 36. })
                .background(BACKGROUND())
                .ring(alpha(0xffffff, 0x12))
                .empty_label(i18n::text("visuals-too-little-data"))
                .show_legend(channels.len() > 1)
                .animated(animate)
                .into_any_element()
        }
        "interactive-area-chart" => {
            let format = Format::read(spec.get("format"))?;
            let tick = format.clone();
            let data = spec["ranges"]
                .as_object()?
                .iter()
                .map(|(range, points)| Some((SharedString::from(range.clone()), area_points(points)?)))
                .collect::<Option<_>>()?;
            let chart = InteractiveAreaChart::new(id)
                .data(data)
                .title(text_or(spec, "title", "visuals-trend"))
                .height(220.)
                .format(move |n| format.full(n))
                .format_tick(move |n| tick.tick(n))
                .format_date(|ms| {
                    let (y, m, d) = day_of(ms);
                    dates::year_month_day(y, m, d)
                })
                .format_axis_date(axis_date)
                .range_prefix(i18n::text("visuals-last-range"))
                .calendar_ticks(true)
                .good_when(match spec["goodWhen"].as_str() {
                    Some("down") => AreaGoodWhen::Down,
                    Some("neither") => AreaGoodWhen::Neither,
                    _ => AreaGoodWhen::Up,
                })
                .stacked_header(!md.wide)
                .animated(animate);
            match spec["defaultRange"].as_str() {
                Some(range) => chart.default_range(range.to_owned()),
                None => chart,
            }
            .into_any_element()
        }
        "earnings" => {
            let periods = spec["periods"]
                .as_array()?
                .iter()
                .map(earnings_period)
                .collect::<Option<_>>()?;
            let currency = spec["currency"].as_str().unwrap_or("JPY").to_owned();
            let money = Format {
                style: Style::Currency,
                currency: Some(currency.clone()),
                ..Format::default()
            };
            Earnings::new(id)
                .periods(periods)
                .title(text_or(spec, "title", "visuals-earnings"))
                .currency(currency)
                // A total of 10,000 or more without its fraction digits, as Web writes it.
                .format_money(move |n, big| {
                    Format {
                        digits: big.then_some(0),
                        ..money.clone()
                    }
                    .full(n)
                })
                .total_label(i18n::text("visuals-total"))
                .format_share(|share| i18n::text_with("visuals-share-of-total", [("share", share.into())]))
                .point_labels(|i| i18n::text_with("visuals-point", [("number", i18n::plain(i))]), "")
                .good_when(if spec["goodWhen"] == "down" {
                    GoodWhen::Down
                } else {
                    GoodWhen::Up
                })
                .accent(rgb(SERIES[0]))
                .background(BACKGROUND())
                .shadow(with_ring(
                    vec![
                        css_shadow(0., 1., 2., 0., hsla(0., 0., 0., 0.04)),
                        css_shadow(0., 28., 56., -36., hsla(0., 0., 0., 0.25)),
                    ],
                    1.,
                    alpha(0xffffff, 0x12),
                ))
                .compact(!md.wide)
                .animated(animate)
                .into_any_element()
        }
        "candlestick-chart" => {
            let bars: Vec<CandlestickBar> = spec["bars"]
                .as_array()?
                .iter()
                .map(|b| {
                    let bar = CandlestickBar::new(
                        text(b, "time"),
                        number(&b["open"]),
                        number(&b["high"]),
                        number(&b["low"]),
                        number(&b["close"]),
                    );
                    match b["volume"].as_f64() {
                        Some(volume) => bar.volume(volume),
                        None => bar,
                    }
                })
                .collect();
            let currency = spec["currency"].as_str().unwrap_or("USD").to_owned();
            let frames = candle_frames(bars.len());
            let price = Format {
                style: Style::Currency,
                currency: Some(currency.clone()),
                ..Format::default()
            };
            let volume = Format {
                compact: true,
                ..Format::default()
            };
            let chart = CandlestickChart::new(id)
                .data(bars)
                .symbol(text(spec, "symbol"))
                // None where the block writes none (gasho-web's `{name && …}`, 4rtofl/Gasho.Epic#1073): egpui draws
                // 「NVIDIA Corporation」 and 「NASDAQ」 unless told, hides an empty exchange, and keeps an empty name's line.
                .name(text(spec, "name"))
                .exchange(text(spec, "exchange"))
                .price_precision(currency_digits(&currency))
                .currency(currency)
                .height(280.)
                .labels(|l| {
                    l.no_data = i18n::text("visuals-candles-no-price").into();
                    // egpui fills the places in as it draws them.
                    l.as_of = i18n::text_with("visuals-candles-as-of", [("date", "{date}".into())]).into();
                    l.as_of_volume = i18n::text_with("visuals-candles-volume", [("volume", "{volume}".into())]).into();
                    l.waiting = i18n::text("visuals-candles-waiting").into();
                    l.no_readout = i18n::text("visuals-candles-no-readout").into();
                    l.open = i18n::text("visuals-open").into();
                    l.high = i18n::text("visuals-high").into();
                    l.low = i18n::text("visuals-low").into();
                    l.close = i18n::text("visuals-close").into();
                    l.volume = i18n::text("visuals-volume").into();
                    l.loading = i18n::text("visuals-candles-loading").into();
                    l.error = i18n::text("visuals-candles-error").into();
                    l.empty = i18n::text(NO_DATA).into();
                    // Web leaves EasyUI's 「Try again」 and the empty chart's sentence in English.
                    l.hints = [
                        i18n::text("visuals-candles-zoom").into(),
                        i18n::text("visuals-candles-pan").into(),
                        i18n::text("visuals-candles-reset").into(),
                    ];
                })
                .compact(!md.wide)
                // The theme's, where gasho-web keeps `#0a0a0a`: its canvas cannot read a CSS variable.
                .background(BACKGROUND());
            // egpui knows Japanese and English alone: the dates are in English in the other languages.
            let chart = if *i18n::in_use() == JAPANESE {
                chart.locale(CandlestickLocale::JaJp)
            } else {
                chart
                    .format_price(move |n| price.full(n))
                    .format_volume(move |n| volume.full(n))
            };
            let all = frames.iter().any(|(_, bars)| bars.is_none());
            let chart = chart.timeframes(
                frames
                    .into_iter()
                    .map(|(label, bars)| match bars {
                        Some(_) => CandlestickTimeframe::new(label, bars),
                        None => CandlestickTimeframe::new(i18n::text(ALL_BARS), None),
                    })
                    .collect(),
            );
            let chart = if all {
                chart.default_timeframe(i18n::text(ALL_BARS))
            } else {
                chart
            };
            // Web's `rounded-[20px] ring-1 ring-[var(--cc-border)]`, over the card's own shadows.
            let ring = egpui::focus::outline(px(20.), 1., 0., alpha(0xffffff, 0x14).into())
                .debug_selector(|| "candlestick-ring".into());
            div().relative().child(chart).child(ring).into_any_element()
        }
        "data-table" => data_table::TableFigure {
            id,
            spec: spec.clone(),
            animate,
            texts: data_table::Texts {
                picks: md.picks.clone(),
                table: path.inside(format!("{key}-part"), Kind::Block),
            },
        }
        .into_any_element(),
        _ => return None,
    };
    let component = text(spec, "component");
    // The rows of a table are lit under the pointer, and tell nothing more.
    let tells = component != "data-table";
    let figure = div()
        .debug_selector(move || format!("figure-{component}"))
        .min_w_0()
        .child(part);
    Some(if tells { touch::stays(figure) } else { figure }.into_any_element())
}

/// A category of a bar chart: its name, and the value of each series the check found in it.
type Bar = (String, Vec<(String, f64)>);

fn bars(spec: &Value) -> Option<Vec<Bar>> {
    let keys: Vec<&str> = spec["series"]
        .as_array()?
        .iter()
        .filter_map(|s| s["key"].as_str())
        .collect();
    let values = |d: &Value| {
        keys.iter()
            .filter_map(|&key| Some((key.to_owned(), d.get(key)?.as_f64()?)))
            .collect()
    };
    Some(
        spec["data"]
            .as_array()?
            .iter()
            .map(|d| (text(d, "label"), values(d)))
            .collect(),
    )
}

fn traffic_range(r: &Value, ids: &[String]) -> Option<TrafficRange> {
    let points = r["points"]
        .as_array()?
        .iter()
        .map(|p| {
            ids.iter().fold(TrafficPoint::new(text(p, "label")), |point, id| {
                point.value(id.clone(), number(&p["values"][id]))
            })
        })
        .collect();
    let range = TrafficRange::new(text(r, "id"), text(r, "label"), points);
    Some(match r["caption"].as_str() {
        Some(caption) => range.caption(caption.to_owned()),
        None => range,
    })
}

/// A traffic card's title and unit, as Web's `TrafficCard` has them when the block does not.
fn traffic_words(spec: &Value) -> (String, String) {
    (
        text_or(spec, "title", "visuals-traffic"),
        text_or(spec, "unit", "visuals-unit"),
    )
}

/// The year, month and day of a moment (UTC milliseconds).
fn day_of(ms: f64) -> (i64, i64, i64) {
    civil_from_days((ms / 86_400_000.).floor() as i64)
}

/// A tick under an area chart of `len` points as Web writes it with `Intl.DateTimeFormat`: the weekday for a week or
/// so, the month and day, or the month alone for many points.
fn axis_date(ms: f64, len: usize, narrow: bool) -> String {
    let (_, m, d) = day_of(ms);
    if len <= 10 {
        // The first of January 1970 was a Thursday.
        let day = (ms / 86_400_000.).floor() as i64;
        dates::weekday((day + 4).rem_euclid(7) as usize)
    } else if narrow {
        format!("{m}/{d}")
    } else if len <= 60 {
        dates::month_day(m, d)
    } else {
        dates::months().into_iter().nth(m as usize - 1).unwrap_or_default()
    }
}

fn area_points(points: &Value) -> Option<Vec<ChartPoint>> {
    points
        .as_array()?
        .iter()
        .map(|p| {
            Some(ChartPoint {
                date: parse_iso(&format!("{}T00:00:00Z", p["date"].as_str()?))?,
                value: number(&p["value"]),
            })
        })
        .collect()
}

fn earnings_period(p: &Value) -> Option<EarningsPeriod> {
    let sources = p["sources"]
        .as_array()?
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let source =
                EarningsSource::new(text(s, "id"), text(s, "label"), number(&s["amount"])).color(rgb(SERIES[i]));
            match s["change"].as_f64() {
                Some(change) => source.change(change),
                None => source,
            }
        })
        .collect();
    let mut period = EarningsPeriod::new(text(p, "id"), text(p, "label"))
        .trend(p["trend"].as_array()?.iter().map(number).collect())
        .sources(sources)
        .comparison(text_or(p, "comparison", "visuals-since-previous-period"));
    if let Some(previous) = p["previous"].as_f64() {
        period = period.previous(previous);
    }
    if let Some(labels) = p["trendLabels"].as_array() {
        period = period.trend_labels(
            labels
                .iter()
                .map(|l| SharedString::from(l.as_str().unwrap_or_default().to_owned()))
                .collect(),
        );
    }
    Some(period)
}

/// The text of the range of all of a candlestick chart's bars.
const ALL_BARS: &str = "visuals-candles-all";

/// A candlestick chart's ranges (Web's `CANDLE_FRAMES`, by bars of trading days): those shorter than its `bars`, and
/// all of them ([`ALL_BARS`]); none when no range is shorter.
fn candle_frames(bars: usize) -> Vec<(&'static str, Option<usize>)> {
    let mut frames: Vec<_> = [("1M", 22), ("3M", 66), ("6M", 132)]
        .into_iter()
        .filter(|&(_, n)| n < bars)
        .map(|(label, n)| (label, Some(n)))
        .collect();
    if !frames.is_empty() {
        frames.push((ALL_BARS, None));
    }
    frames
}

/// The number EGPUI counted up to: it counts in `f32`s, and stops at the nearest to it (123,456,792 for 123,456,789).
/// The first of `numbers` that `n` is the nearest `f32` to; `n` itself on the way to one.
fn settled(n: f64, numbers: &[f64]) -> f64 {
    let stops_at = |number: &f64| f64::from(*number as f32) == n;
    numbers.iter().copied().find(stops_at).unwrap_or(n)
}

/// The numbers a number tile counts to: its value, and the points of its trend.
fn stat_numbers(s: &Value) -> Vec<f64> {
    let trend = s["trend"].as_array().into_iter().flatten();
    std::iter::once(&s["value"]).chain(trend).map(number).collect()
}

/// As [`settled`], in a part whose total alone is counted up to: its other numbers come as they are.
fn total_or_part(n: f64, numbers: &[f64]) -> f64 {
    if numbers.contains(&n) { n } else { settled(n, numbers) }
}

/// The numbers a donut writes: the total of those of `values` its legend leaves on, all of them first, and each of
/// them. At most [`MAX_SERIES`], so 255 totals.
fn donut_numbers(values: &[f64]) -> Vec<f64> {
    let total = |off: usize| -> f64 {
        let on = values.iter().enumerate().filter(|(i, _)| off & (1 << i) == 0);
        on.map(|(_, value)| value).sum()
    };
    // The last, with none of them on, is not to be had.
    (0..(1 << values.len()) - 1)
        .map(total)
        .chain(values.iter().copied())
        .collect()
}

/// The numbers a traffic card writes: the total of each of its `ranges`, and of each of their points, and the value of
/// each channel (`ids`) there.
fn traffic_numbers(ranges: &[Value], ids: &[String]) -> Vec<f64> {
    let points = |range: &Value| -> Vec<Vec<f64>> {
        let points = range["points"].as_array().into_iter().flatten();
        points
            .map(|p| ids.iter().map(|id| number(&p["values"][id])).collect())
            .collect()
    };
    let ranges: Vec<_> = ranges.iter().map(points).collect();
    let point_total = |point: &Vec<f64>| point.iter().sum::<f64>();
    let totals = ranges.iter().map(|points| points.iter().map(point_total).sum::<f64>());
    let parts = ranges
        .iter()
        .flatten()
        .flat_map(|point| point.iter().copied().chain([point_total(point)]));
    totals.chain(parts).collect()
}

fn weeks(first: &str, last: &str) -> Option<usize> {
    let midnight = |date: &str| parse_iso(&format!("{date}T00:00:00Z"));
    let span = midnight(last)? - midnight(first)?;
    Some(((span / (7. * 86_400_000.)).ceil() as usize + 1).clamp(4, 53))
}

fn text(item: &Value, field: &str) -> String {
    item[field].as_str().unwrap_or_default().to_owned()
}

/// The text at `field`, or the one `id` in the language the screens are in where the block has none.
fn text_or(item: &Value, field: &str, id: &str) -> String {
    item[field]
        .as_str()
        .map_or_else(|| i18n::text(id).into(), str::to_owned)
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or_default()
}

fn trend_labels(s: &Value, count: usize) -> Vec<SharedString> {
    (0..count)
        .map(|i| match s["trendLabels"][i].as_str() {
            Some(label) => label.to_owned().into(),
            None => i18n::text_with("visuals-nth", [("number", i18n::plain(i + 1))]).into(),
        })
        .collect()
}

fn delta(s: &Value) -> Option<f64> {
    // Without an explicit change EGPUI also infers one from the ends of the trend.
    s["delta"].as_f64().or_else(|| {
        let previous = s["previous"].as_f64().filter(|n| *n != 0.)?;
        Some((number(&s["value"]) - previous) / previous.abs() * 100.)
    })
}

/// A number tile, and whether its change is neither good nor bad.
struct Stat {
    id: SharedString,
    card: StatCard,
    neutral: bool,
}

fn stat(id: SharedString, s: &Value, spec: &Value, animate: bool) -> Stat {
    let format = Format::read(s.get("format").or_else(|| spec.get("format"))).unwrap_or_default();
    let numbers = stat_numbers(s);
    let mut card = StatCard::new(id.clone(), text(s, "label"), number(&s["value"]))
        .color(rgb(SERIES[0]))
        .format(move |n| format.full(settled(n, &numbers)))
        .animated(animate)
        .good_when(if s["goodWhen"] == "down" {
            GoodWhen::Down
        } else {
            GoodWhen::Up
        })
        .delta_pill(false);
    card = match s["period"].as_str() {
        Some(period) if !period.is_empty() => card.period(period.to_owned()),
        _ => card.without_period(),
    };
    if let Some(delta) = delta(s) {
        card = card
            .delta(delta)
            .delta_pill(true)
            .delta_tooltip(tooltip::text(i18n::text("visuals-since-previous-period")));
    }
    // One point makes no line.
    if let Some(trend) = s["trend"].as_array().filter(|trend| trend.len() > 1) {
        card = card
            .trend(trend.iter().map(number).collect())
            .trend_labels(trend_labels(s, trend.len()));
    } else {
        card = card.reserve_sparkline(false);
    }
    Stat {
        id,
        card,
        neutral: s["goodWhen"] == "neither",
    }
}

const GAP: f32 = 12.;
fn columns(width: f32, count: usize) -> u16 {
    (((width + GAP) / (200. + GAP)).floor() as usize).min(count).max(1) as u16
}

#[derive(IntoElement)]
struct StatGrid {
    id: SharedString,
    cards: Vec<Stat>,
    wide: bool,
}

impl RenderOnce for StatGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // EGPUI's StatGrid uses 210px and 16px. Web fits 200px tiles with a 12px gap.
        let count = self.cards.len();
        let state = window.use_keyed_state(self.id, cx, |_, _| 1u16);
        let cols = *state.read(cx);
        let measure = canvas(
            move |bounds, window, cx| {
                let next = columns(f32::from(bounds.size.width), count);
                if next != cols {
                    state.update(cx, |value, cx| {
                        *value = next;
                        cx.notify();
                    });
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        div()
            .debug_selector(|| "figure-stat-card".to_owned())
            .relative()
            .min_w_0()
            .grid()
            .grid_cols(cols)
            .gap(px(GAP))
            .child(measure)
            .children(self.cards.into_iter().map(|Stat { id, card, neutral }| {
                // Its own handle, to find whether a key gave it the focus.
                let focus = window
                    .use_keyed_state(SharedString::from(format!("{id}-focus")), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                let keyed = focus_ring::focus_visible(&focus, window, cx);
                let tile = stat_card::framed_tile(
                    SharedString::from(format!("{id}-ring")),
                    keyed,
                    card.focus_handle(&focus),
                    self.wide,
                    move |c| {
                        if neutral {
                            stat_card::neutral_delta(c);
                        }
                    },
                );
                div()
                    .debug_selector(move || format!("figure-stat-{}", if keyed { "keyed" } else { "rest" }))
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(tile)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_turns_seen_at_work_move_and_never_with_reduced_motion() {
        assert!(!animated(VisualTurn::Past, false));
        for turn in [VisualTurn::Streaming, VisualTurn::Seen] {
            assert!(animated(turn, false));
            assert!(!animated(turn, true));
        }
    }

    #[test]
    fn stats_fit_whole_tiles_and_do_not_infer_a_change_from_the_trend() {
        assert_eq!(columns(184., 4), 1);
        assert_eq!(columns(411., 3), 1);
        assert_eq!(columns(412., 3), 2);
        assert_eq!(columns(624., 4), 3);
        assert_eq!(columns(900., 2), 2);
        let stat = json!({"value": 9,"trend":[4,9],"trendLabels":["月"]});
        assert_eq!(delta(&stat), None);
        let labels = trend_labels(&stat, 2);
        assert_eq!(labels[0].as_ref(), "月");
        assert_eq!(labels[1].as_ref(), "2 番目");
        assert_eq!(delta(&json!({"value":4,"previous":0})), None);
        assert_eq!(delta(&json!({"value":-6,"previous":-8})), Some(25.));
        assert_eq!(delta(&json!({"value":4,"previous":8,"delta":0})), Some(0.));
    }

    /// As egpui gives a number it counted up to: the `f32` nearest to it.
    fn counted(n: f64) -> f64 {
        f64::from(n as f32)
    }

    // 4rtofl/Gasho.Epic#1238: gasho-web counts in doubles, and stops at the number written.
    #[test]
    fn a_number_tile_stops_at_the_number_its_block_has() {
        let shown = |stat: Value| {
            let format = Format::read(stat.get("format")).expect("a format");
            format.full(settled(counted(number(&stat["value"])), &stat_numbers(&stat)))
        };
        assert_eq!(shown(json!({"value": 123_456_789})), "123,456,789");
        assert_eq!(shown(json!({"value": -123_456_789})), "-123,456,789");
        assert_eq!(
            shown(json!({"value": 9_007_199_254_740_991_i64})),
            "9,007,199,254,740,991"
        );
        let usd = json!({"style": "currency", "currency": "USD"});
        assert_eq!(shown(json!({"value": 1_234_567.89, "format": usd})), "$1,234,567.89");
        assert_eq!(shown(json!({"value": -1_234_567.89, "format": usd})), "-$1,234,567.89");
        let percent = json!({"style": "percent"});
        assert_eq!(shown(json!({"value": 2.35, "format": percent})), "2.4%");
        assert_eq!(shown(json!({"value": 1.15, "format": percent})), "1.2%");

        // The points of its trend as they are pointed at; the numbers on the way to one stay as they are.
        let stat = json!({"value": 123_456_789, "trend": [100_000_001, 110_000_001.5]});
        let numbers = stat_numbers(&stat);
        assert_eq!(settled(counted(100_000_001.), &numbers), 100_000_001.);
        assert_eq!(settled(counted(110_000_001.5), &numbers), 110_000_001.5);
        for on_the_way in [0., 61_728_396., 123_456_784., 123_456_800.] {
            assert_eq!(settled(on_the_way, &numbers), on_the_way);
        }
    }

    #[test]
    fn a_donut_s_total_is_the_sum_of_the_parts_its_legend_leaves_on() {
        let values = [123_456_789., 1_234_567.89, 0.1, 40.];
        let numbers = donut_numbers(&values);
        // With all of them, without the first, without the second, and without either.
        for off in 0..4 {
            let on = values.iter().enumerate().filter(|(i, _)| off & (1 << i) == 0);
            let total: f64 = on.map(|(_, value)| value).sum();
            assert_eq!(total_or_part(counted(total), &numbers), total, "without {off:02b}");
        }
        // The legend's numbers come as they are.
        for value in values {
            assert_eq!(total_or_part(value, &numbers), value);
        }
        assert_eq!(total_or_part(0., &numbers).to_string(), "0", "as it starts to count");
    }

    #[test]
    fn a_traffic_card_s_total_is_the_sum_of_its_range_s_points() {
        let ids = ["a".to_owned(), "b".to_owned()];
        let ranges = [
            json!({"points": [{"values": {"a": 123_456_789, "b": 1}}, {"values": {"a": 2.5}}]}),
            json!({"points": [{"values": {"a": 1_000_000_001}}, {"values": {"b": 2}}]}),
        ];
        let numbers = traffic_numbers(&ranges, &ids);
        for total in [123_456_792.5, 1_000_000_003.] {
            assert_eq!(total_or_part(counted(total), &numbers), total);
        }
        for part in [123_456_789., 1., 123_456_790., 2.5, 1_000_000_001., 2.] {
            assert_eq!(total_or_part(part, &numbers), part, "in the tooltip");
        }
    }

    #[test]
    fn bars_hold_their_series_values_and_a_traffic_card_says_web_s_words() {
        let spec = json!({
            "series": [{"key": "a", "label": "A"}, {"key": "b", "label": "B"}],
            "data": [{"label": "1月", "a": 3, "b": 1.5}, {"label": "2月", "a": 2}],
        });
        let bar = |label: &str, values: &[(&str, f64)]| {
            let values = values.iter().map(|&(k, v)| (k.to_owned(), v)).collect();
            (label.to_owned(), values)
        };
        assert_eq!(
            bars(&spec),
            Some(vec![bar("1月", &[("a", 3.), ("b", 1.5)]), bar("2月", &[("a", 2.)])])
        );
        let words = |spec| {
            let (title, unit) = traffic_words(&spec);
            [title, unit]
        };
        assert_eq!(words(json!({})), ["流入", "件"]);
        assert_eq!(words(json!({"title": "訪問", "unit": "人"})), ["訪問", "人"]);
    }

    #[test]
    fn area_points_are_days_at_midnight_utc() {
        let points = area_points(&json!([{"date": "1970-01-02", "value": 3}])).expect("read");
        assert_eq!(
            points,
            [ChartPoint {
                date: 86_400_000.,
                value: 3.
            }]
        );
        assert_eq!(area_points(&json!([{"value": 3}])), None);
    }

    // As `Intl.DateTimeFormat("ja-JP", …)` writes them, in UTC.
    #[test]
    fn an_area_chart_s_days_are_written_in_japanese() {
        let friday = area_points(&json!([{"date": "2026-11-20", "value": 3}])).expect("read")[0].date;
        assert_eq!(day_of(friday), (2026, 11, 20));
        assert_eq!(axis_date(friday, 7, false), "金");
        assert_eq!(axis_date(friday, 30, true), "11/20");
        assert_eq!(axis_date(friday, 30, false), "11月20日");
        assert_eq!(axis_date(friday, 90, false), "11月");
        assert_eq!(axis_date(0., 7, false), "木");
    }

    #[test]
    fn candlesticks_offer_the_ranges_shorter_than_their_bars_and_all_of_them() {
        assert_eq!(candle_frames(22), []);
        assert_eq!(candle_frames(23), [("1M", Some(22)), (ALL_BARS, None)]);
        assert_eq!(
            candle_frames(200),
            [("1M", Some(22)), ("3M", Some(66)), ("6M", Some(132)), (ALL_BARS, None)]
        );
    }

    #[test]
    fn the_calendar_counts_from_the_first_day_through_the_last() {
        assert_eq!(weeks("2024-02-08", "2024-02-29"), Some(4));
        assert_eq!(weeks("2024-02-08", "2024-03-01"), Some(5));
        assert_eq!(weeks("2025-02-08", "2025-03-01"), Some(4));
        assert_eq!(weeks("2024-02-08", "2026-03-01"), Some(53));
    }
}
