// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An agent that operates the browser (4rtofl/Gasho.GPUI#818): the tab it works in is seen to be its own, by the edge of
//! the page, the tab's mark and its cursor, and is taken over from it and given back.
//!
//! While it works there, nothing the person does goes to that page: gasho-daemon would drop it, and what is held or
//! composed there is let go of here. The rest stays the person's: the other tabs, the comments, the Console.

use gasho_gpui::browser::cursor::{Cursor, Words};
use gasho_gpui::browser::input::Pace;
use gasho_gpui::browser::{Agent, AgentState, Control, Request, State};
use gasho_gpui::i18n;
use gasho_gpui::state::{CLAUDE, SessionInfo, agent_speaker};
use gpui::{AnyElement, Context, FontWeight, Hsla, Transformation, Window, div, point, prelude::*, px, radians, size};

use super::super::anim::motion_reduced;
use super::super::dock_panel::panel_button;
use super::super::icons::icon;
use super::super::session_tabs::{agent_icon, mark_of};
use super::super::theme::*;
use super::host::Around;
use super::pointer::Shown;
use super::{Browser, Open};

/// Across the cursor, whose tip is `TIP` from its left and from its top.
const CURSOR: f32 = 24.;
const TIP: f32 = 4.;
/// Across the ring of a press, and its line.
const RING: f32 = 34.;
const RING_LINE: f32 = 3.;
/// The widest the cursor's words are.
const WORDS: f32 = 220.;
/// How near to the page's edges the words come.
const MARGIN: f32 = 6.;

/// The cursor drawn, and what waits for it to change again.
pub(super) struct Pointer {
    shown: Shown,
    _changes: gpui::Task<()>,
}

impl Open {
    pub(super) fn agent(&self) -> Option<&Agent> {
        self.state.as_ref()?.agent.as_ref()
    }

    /// Whether the agent operates `tab`, the person not having taken it over.
    pub(super) fn acts_in(&self, tab: &str) -> bool {
        (self.agent()).is_some_and(|agent| agent.state == AgentState::Acting && agent.tab == tab)
    }

    /// Whether the agent operates the tab shown.
    pub(super) fn acts(&self) -> bool {
        self.tab().is_some_and(|tab| self.acts_in(&tab.id))
    }
}

impl Browser {
    /// Whether the agent operates the tab shown: what the person does goes not to it.
    pub(super) fn agent_acts(&self) -> bool {
        self.open().is_some_and(Open::acts)
    }
}

/// What is told of the agent, and who has its tab.
impl Browser {
    /// The state of the view told: `first`, the first of it. Once it is taken in, what the agent's having the tab, or
    /// not, leaves to do.
    pub(super) fn agent_told(&mut self, first: bool, cx: &mut Context<Self>) {
        let Some(of) = self.of.clone() else { return };
        let Some(open) = self.open_mut() else { return };
        open.agent_was = open.agent().cloned();
        let agent = open.agent().map(|agent| agent.state);
        open.pointer.take_if(|pointer| {
            !open
                .state
                .as_ref()
                .is_some_and(|state| points(state, &pointer.shown.tab))
        });
        let view = open.id.clone();
        // A view opened again says so within the time gasho-daemon waits for it, or the agent goes on.
        match agent {
            Some(AgentState::Held) if first && self.taken.contains(&of) => {
                let to = Control::User;
                self.send(Request::Control { view, to }, cx);
            }
            None => {
                self.taken.remove(&of);
            }
            Some(AgentState::Acting) if first => {
                self.taken.remove(&of);
            }
            _ => {}
        }
        self.leave_page_to_agent(cx);
    }

    /// Lets go of what the person has begun in the page the agent operates now, with no word of it: gasho-daemon has
    /// done so there.
    fn leave_page_to_agent(&mut self, cx: &mut Context<Self>) {
        if !self.agent_acts() {
            return;
        }
        let Some(open) = self.open_mut() else { return };
        open.composing = None;
        open.select = None;
        open.held.clear();
        open.pressed = None;
        open.over = false;
        open.pace = Pace::default();
        open.pacing = None;
        if !open.adding {
            self.editing = false;
        }
        cx.notify();
    }

    /// 「操作を代わる」, and 「Claude に返す」: shown as soon as it is sent, until gasho-daemon tells how it is.
    fn control(&mut self, to: Control, cx: &mut Context<Self>) {
        if to == Control::Agent {
            self.release_page(cx);
        }
        let Some(view) = self.open().map(|open| open.id.clone()) else {
            return;
        };
        self.ask(cx, move |root, cx| {
            let view_of = view.clone();
            if root.browser_send(Request::Control { view, to }) {
                (root.browser(cx)).update(cx, |browser, cx| browser.control_asked(&view_of, to, cx));
            }
        });
    }

    fn control_asked(&mut self, view: &str, to: Control, cx: &mut Context<Self>) {
        let Some(of) = self.of.clone().filter(|_| self.view_mut(view).is_some()) else {
            return;
        };
        let (taken, now) = match to {
            Control::User => {
                self.focus_page = true;
                (!self.taken.insert(of), AgentState::Held)
            }
            Control::Agent => (self.taken.remove(&of), AgentState::Acting),
        };
        let Some(open) = self.open_mut() else { return };
        open.taken_was = taken;
        open.pointer = None;
        if let Some(agent) = open.state.as_mut().and_then(|state| state.agent.as_mut()) {
            agent.state = now;
        }
        self.leave_page_to_agent(cx);
        cx.notify();
    }

    /// What was asked of who has the tab was refused: it is as gasho-daemon last told, which may be after it was asked.
    pub(super) fn control_refused(&mut self, cx: &mut Context<Self>) {
        let Some(of) = self.of.clone() else { return };
        let Some(open) = self.open_mut() else { return };
        let agent = open.agent_was.clone();
        let held = (agent.as_ref()).is_some_and(|agent| agent.state == AgentState::Held);
        let taken = open.taken_was && held;
        if let Some(state) = open.state.as_mut() {
            state.agent = agent;
        }
        if taken {
            self.taken.insert(of);
        } else {
            self.taken.remove(&of);
        }
        self.leave_page_to_agent(cx);
        cx.notify();
    }

    /// Where the agent's cursor goes next. One of another tab than the agent's is passed over.
    pub(super) fn agent_points(&mut self, told: Cursor, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let still = motion_reduced(cx);
        let space = self.space();
        let Some(open) = self.view_mut(&told.view) else {
            return;
        };
        if !open.state.as_ref().is_some_and(|state| points(state, &told.tab)) {
            return;
        }
        // Out of sight, it is there at once.
        let space = space.filter(|_| open.acts());
        let before = open.pointer.as_ref().map(|pointer| &pointer.shown);
        let Some(shown) = Shown::next(before, &told, space.as_ref(), now, still) else {
            return;
        };
        let view = told.view;
        open.pointer = Some(Pointer {
            shown,
            // It is drawn again as each thing that moves of it begins, and draws itself on from there: the panel alone.
            _changes: cx.spawn(async move |this, cx| {
                loop {
                    let wait = this.update(cx, |this, cx| {
                        let now = cx.background_executor().now();
                        let wait = this.view_mut(&view)?.pointer.as_ref()?.shown.wait(now);
                        cx.notify();
                        wait
                    });
                    let Ok(Some(wait)) = wait else { break };
                    cx.background_executor().timer(wait).await;
                }
            }),
        });
    }
}

/// Whether the agent of `session` operates its browser, as gasho-hub tells while no view is open on it.
pub(in crate::ui) fn at_work(session: &SessionInfo) -> bool {
    (session.browser.as_ref()).is_some_and(|browser| browser.agent == Some(AgentState::Acting))
}

/// Whether the agent has its cursor in `tab`.
fn points(state: &State, tab: &str) -> bool {
    (state.agent.as_ref()).is_some_and(|agent| agent.state == AgentState::Acting && agent.tab == tab)
}

fn color(agent: &str) -> Hsla {
    // One this app has no mark of is drawn as Claude's.
    let (_, color) = (agent_icon(agent).or_else(|| agent_icon(CLAUDE))).unwrap_or(("", 0xd97757));
    rgb(color).into()
}

/// The mark, in the place of its icon, of the tab `id` the agent operates.
pub(super) fn tab_mark(browser: &Browser, around: &Around, id: &str) -> Option<AnyElement> {
    browser.open().filter(|open| open.acts_in(id))?;
    let agent = &around.agent;
    let seen = format!("browser-tab-agent-{id}");
    let mark =
        mark_of(agent, 14.).unwrap_or_else(|| div().flex_none().child(icon("mouse-pointer-2", 14., color(agent))));
    Some(mark.debug_selector(move || seen).into_any_element())
}

/// Over the button that opens the browser: the mark of the agent at work in it.
pub(in crate::ui) fn header_mark(agent: &str) -> impl IntoElement + use<> {
    div()
        .debug_selector(|| "header-browser-agent".into())
        .absolute()
        .right(px(1.))
        .bottom(px(1.))
        .p(px(1.))
        .rounded_full()
        .bg(BACKGROUND())
        .child(mark_of(agent, 11.).unwrap_or_else(|| div().child(icon("mouse-pointer-2", 11., color(agent)))))
}

/// The line over the page of the tab the agent works in: who operates it, and the button that changes that.
pub(super) fn band(browser: &Browser, around: &Around, cx: &Context<Browser>) -> Option<AnyElement> {
    let open = browser.open()?;
    let agent = open
        .agent()
        .filter(|agent| open.tab().is_some_and(|tab| tab.id == agent.tab))?;
    let speaker = agent_speaker(&around.agent);
    let of_agent = |id| i18n::text_with(id, [("agent", speaker.into())]);
    let (mark, says, id, label, to) = match agent.state {
        AgentState::Acting => (
            spinning(
                "browser-agent-works",
                "loader-circle",
                14.,
                rgb(SKY_400),
                1.,
                &around.layer,
            ),
            of_agent("browser-agent-acting"),
            "browser-take",
            i18n::text("browser-agent-take").into(),
            Control::User,
        ),
        AgentState::Held => (
            icon("mouse-pointer-2", 14., rgb(AMBER_400)).into_any_element(),
            of_agent("browser-agent-held"),
            "browser-give",
            of_agent("browser-agent-give"),
            Control::Agent,
        ),
    };
    Some(
        div()
            .debug_selector(|| "browser-agent".into())
            .flex_none()
            .h(px(41.))
            .pl(px(16.))
            .pr(px(12.))
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(border())
            .bg(SURFACE())
            .tw_text_xs()
            .child(mark)
            .child(div().flex_1().min_w_0().truncate().child(says))
            .child(
                panel_button(id, true)
                    .debug_selector(move || id.into())
                    .on_click(cx.listener(move |browser, _, _, cx| browser.control(to, cx)))
                    .child(label),
            )
            .into_any_element(),
    )
}

/// The edge of the page the agent operates.
pub(super) fn edge(browser: &Browser, around: &Around) -> Option<AnyElement> {
    browser.agent_acts().then(|| {
        div()
            .debug_selector(|| "browser-edge".into())
            .absolute()
            .inset_0()
            .border_2()
            .border_color(color(&around.agent))
            .into_any_element()
    })
}

/// The agent's cursor over the page, which asks for frames only while something of it moves.
pub(super) fn cursor(browser: &Browser, around: &Around, window: &Window, cx: &Context<Browser>) -> Option<AnyElement> {
    let open = browser.open().filter(|open| open.acts())?;
    let shown = &open.pointer.as_ref()?.shown;
    let space = browser.space()?;
    let area = browser.area?.0;
    let (now, still) = (cx.background_executor().now(), motion_reduced(cx));
    if shown.moves(now, still) {
        window.request_animation_frame();
    }
    let look = shown.look(&space, now, still);
    let (x, y) = (look.at.0 - f32::from(area.left()), look.at.1 - f32::from(area.top()));
    let color = color(&around.agent);
    // The icon turns and shrinks about its tip, and gpui does so about its middle.
    let turned = {
        let (from_middle, (sin, cos)) = (TIP - CURSOR / 2., look.turn.to_radians().sin_cos());
        let off = |turned: f32| px(from_middle - look.scale * from_middle * turned);
        Transformation::rotate(radians(look.turn.to_radians()))
            .with_scaling(size(look.scale, look.scale))
            .with_translation(point(off(cos - sin), off(sin + cos)))
    };
    let drawn = |name: &'static str, color: Hsla, down: f32| {
        icon(name, CURSOR, color)
            .absolute()
            .left(px(-TIP))
            .top(px(down - TIP))
            .with_transformation(turned)
    };
    let ring = look.ring.map(|grown| {
        let across = RING * (0.22 + 0.78 * grown);
        let faint = 0.95 * (1. - grown);
        div()
            .absolute()
            .left(px(-across / 2.))
            .top(px(-across / 2.))
            .size(px(across))
            .rounded_full()
            .border(px(RING_LINE * across / RING))
            .border_color(color.opacity(faint))
            .bg(color.opacity(0.3 * faint))
    });
    let page = (f32::from(area.size.width), f32::from(area.size.height));
    Some(
        div()
            .absolute()
            .inset_0()
            .overflow_hidden()
            .child(
                div()
                    .debug_selector(|| "browser-cursor".into())
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .size_0()
                    .children(ring)
                    .child(drawn("agent-cursor-line", Hsla::from(rgb(0x000000)).opacity(0.25), 1.))
                    .child(drawn("agent-cursor", color.opacity(look.fill), 0.))
                    .child(drawn("agent-cursor-line", rgb(0xffffff).into(), 0.)),
            )
            .children(
                (shown.words.as_ref())
                    .filter(|_| look.said > 0.)
                    .map(|said| words(said, (x, y), page).bg(color).opacity(look.said)),
            )
            .into_any_element(),
    )
}

/// What the cursor at `x`, `y` says: under it on its right, or on the other side where the page ends.
fn words(said: &Words, (x, y): (f32, f32), page: (f32, f32)) -> gpui::Div {
    // About as wide as its text: a letter of a script written wide takes twice another's.
    let wide = |text: &str| text.chars().map(|c| if c.is_ascii() { 7. } else { 12. }).sum::<f32>();
    let width = [Some(&said.before), said.name.as_ref(), Some(&said.after)];
    let width = (width.into_iter().flatten().map(|text| wide(text.as_str())).sum::<f32>() + 16.).min(WORDS);
    let (left, up) = (x + 20. + width > page.0 - MARGIN, y + 46. > page.1 - MARGIN);
    let (near, far) = (px(4.), px(10.));
    div()
        .debug_selector(|| "browser-cursor-says".into())
        .absolute()
        .max_w(px(WORDS))
        .flex()
        .px_2()
        .py(px(3.))
        .rounded(far)
        .map(|b| {
            if left {
                b.right(px(page.0 - x - 2.)).rounded_tr(near)
            } else {
                b.left(px(x + 14.)).rounded_tl(near)
            }
        })
        .map(|b| {
            if up {
                b.bottom(px(page.1 - y + 8.))
            } else {
                b.top(px(y + 18.))
            }
        })
        .shadow(vec![css_shadow(0., 1., 3., 0., alpha(0x000000, 0x33))])
        .text_color(rgb(0xffffff))
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(div().flex_none().child(said.before.clone()))
        .when_some(said.name.clone(), |b, name| {
            b.child(div().min_w_0().truncate().child(name))
        })
        .when(!said.after.is_empty(), |b| {
            b.child(div().flex_none().child(said.after.clone()))
        })
}
