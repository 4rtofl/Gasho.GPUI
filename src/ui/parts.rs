// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of the window drawn as views of their own, so that what changes in one part does not lay out the others
//! again. [`Root`] keeps the state, and each part draws from it. GPUI draws a view again when it is notified, and its
//! parent views with it; a cached view, only then. A part is notified by what changes in it (a hover, a scroll, its
//! clock) and, through [`Root::parts_changed`], once what it is drawn from in [`Root`] changes.
//!
//! The work going on is drawn under the transcript, which scrolls it, and its time goes on each second and its star and
//! word move on each frame: the transcript lays it out without drawing it, and a view of its own is drawn over where it
//! was laid out. So are the parts of the conversation that go on moving ([`super::anim::Motion::over`]).
//!
//! The window's view is [`Shell`], which draws [`Root`] cached, so that what goes on moving in a part does not draw
//! [`Root`] again on each of its frames. GPUI draws a cached view drawn again with every cached view in it drawn
//! again too (`AnyView::prepaint` draws them refreshing), and a notified view makes every view it is drawn in dirty: the
//! parts that change apart from [`Root`] are therefore drawn by [`Shell`] where [`Root`] lays them out, and not in it.
//! Not so what a cached view defers: a cached view in it is not drawn again, but from a place in the scene it may have
//! left. A view that defers a cached one is therefore not cached itself (the detail of a plugin, in [`Shell::layers`]).
//! The message box ([`ComposerView`]) is laid out after [`Root`], and the conversation after the box, which says where it
//! goes, as the box's height decides it. They are painted the other way round, the conversation first: what the box
//! draws over it (the button to the latest) and what [`Root`] draws lie over it. What lies over the conversation and
//! takes the mouse (the panel beside it, the viewers, the accounts, the sheet of the turns) is drawn after the
//! conversation, over it; the sidebar's drawer is egpui's, drawn deferred.
//!
//! A screen can be a view of its own that keeps its state ([`super::devices::DevicesView`]): [`Root`] lays out its place
//! ([`Parts::screen`]), and [`Shell`] draws it there after [`Root`] ([`Root::screen_view`]).

use std::cell::Cell;
use std::ops::Deref;
use std::rc::Rc;

use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, AnyView, App, Bounds, Canvas, ContentMask, Context, Div, Element, ElementId, Empty, Entity, EntityId,
    GlobalElementId, InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    NavigationDirection, Pixels, Render, Size, Style, StyleRefinement, WeakEntity, WeakFocusHandle, Window, canvas,
    deferred, div, prelude::*, px, rems,
};

use super::anim::{self, Layer, Slots};
use super::composer::view::ComposerView;
use super::detail::{self, WorkingSlot};
use super::dock_panel::DockView;
use super::focus_ring;
use super::reading;
use super::session_tabs::view::SessionTabsView;
use super::sidebar::view::SidebarView;
use super::theme::{BACKGROUND, FOREGROUND, TwText};
use super::trail::Way;
use super::undo_toast::UndoToast;
use super::{
    Back, Root, Route, Screen, accounts, attached_image, conversation_pick, dialogs, fonts, palette, plugins_grid,
    session_pages, sidebar, tab_stops, touch, traffic_lights, window_controls,
};

/// Where the panel Gasho Canary lays over the window while all are updated at once (update-together) is deferred:
/// over the dialogs and the menus, which other views than [`Root`] draw, and under the window's own buttons.
pub(super) const UPDATE_LOCK_PRIORITY: usize = palette::PRIORITY;

/// A value with how many times it was taken to be changed, for what is drawn from it to tell whether it changed.
#[derive(Default)]
pub(super) struct Versioned<T> {
    value: T,
    version: u64,
}

impl<T> Versioned<T> {
    pub(super) fn version(&self) -> u64 {
        self.version
    }

    /// The value to change: counted as changed, whether it is or not.
    pub(super) fn make_mut(&mut self) -> &mut T {
        self.version += 1;
        &mut self.value
    }
}

impl<T> Deref for Versioned<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

/// A part of the window, drawn from [`Root`] as a view of its own.
pub(super) struct Part {
    root: WeakEntity<Root>,
    draw: fn(&mut Root, &mut Window, &mut Context<Root>) -> AnyElement,
}

impl Part {
    /// One of a feature with its own parts.
    #[cfg(feature = "canary")]
    pub(super) fn new(
        root: WeakEntity<Root>,
        draw: fn(&mut Root, &mut Window, &mut Context<Root>) -> AnyElement,
    ) -> Self {
        Self { root, draw }
    }
}

impl Render for Part {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        drawn::count(cx.entity_id());
        let draw = self.draw;
        self.root
            .update(cx, |root, cx| draw(root, window, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

/// Where [`Root`] laid out a part it does not draw: the part's bounds, and the bounds it is cut to there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    pub(super) bounds: Bounds<Pixels>,
    pub(super) mask: Bounds<Pixels>,
}

/// Where [`Root`] last laid out a part that [`Shell`] draws there. It keeps it while [`Root`] is drawn from gpui's cache,
/// which lays nothing out again.
#[derive(Clone, Default)]
pub(super) struct Spot(Rc<Cell<Option<Place>>>);

impl Spot {
    pub(super) fn get(&self) -> Option<Place> {
        self.0.get()
    }

    #[cfg(all(test, target_os = "linux", feature = "canary"))]
    pub(super) fn put(&self, place: Place) {
        self.0.set(Some(place));
    }

    /// Forgotten, until it is laid out again.
    pub(super) fn forget(&self) {
        self.0.set(None);
    }

    /// Laid out as it is styled, and drawn empty: keeps where it is laid out, for the part to be drawn there.
    pub(super) fn hold(&self) -> Canvas<()> {
        let spot = self.0.clone();
        canvas(
            move |bounds, window, _| {
                spot.set(Some(Place {
                    bounds,
                    mask: window.content_mask().bounds,
                }));
            },
            |_, (), _, _| {},
        )
    }
}

pub(super) struct Parts {
    /// Where the open session's conversation goes ([`super::detail::view::TranscriptView`]), or the page of its turns
    /// ([`super::session_pages::view::SessionPagesView`]).
    conversation_spot: Spot,
    /// What is picked of the conversation's text, drawn over it: a drag draws it, and not the conversation.
    pub(super) picked: Entity<conversation_pick::Layer>,
    /// The parts of the conversation that go on moving, drawn over it: their frames draw it, and not the conversation.
    pub(super) over_conversation: Entity<Layer>,
    conversation_motion: Slots,
    /// The work going on, drawn over [`Self::working_slot`].
    pub(super) working: Entity<Part>,
    working_slot: WorkingSlot,
    /// The parts of [`Root`] that go on moving, drawn over it: their frames draw it, and not [`Root`]. In [`Root`], a
    /// [`super::anim::Motion`] is laid out `.over(&root.parts.root_motion)`.
    pub(super) over_root: Entity<Layer>,
    pub(super) root_motion: Slots,
    /// The parts of the dialogs that go on moving, drawn over them while [`OverlayHost`] has something open. The dialogs
    /// are deferred, and drawn over the layer of [`Self::root_motion`]: their layer is deferred as they are, and drawn
    /// after them, under the menus.
    over_modals: Entity<Layer>,
    pub(super) modal_motion: Slots,
    /// The parts of the launch form's dialog that go on moving, drawn over it while it is open: apart from those of
    /// the other dialogs, as the form is drawn without them.
    pub(super) over_launch: Entity<Layer>,
    pub(super) launch_motion: Slots,
    /// The parts of the command palette that go on moving. [`OverlayHost`] draws the palette deferred over the menus
    /// ([`palette::PRIORITY`]): its layer is deferred as it is, and drawn after it.
    over_palette: Entity<Layer>,
    pub(super) palette_motion: Slots,
    /// The parts that go on moving of the panel Gasho Canary lays over the window while all are updated at once
    /// (update-together). [`Root`] draws the panel deferred over the dialogs, the menus and the palette
    /// ([`UPDATE_LOCK_PRIORITY`]): its layer is deferred as it is, and drawn after it.
    over_update_lock: Entity<Layer>,
    pub(super) update_lock_motion: Slots,
    /// Where the conversation goes with the message box over its end ([`ComposerView`]), which lays out
    /// [`Self::conversation_spot`] in it.
    composer_spot: Spot,
    /// The parts of the message box that go on moving, drawn over it, and under it where it shows what lies under it:
    /// their frames draw them, and not the box.
    pub(super) over_composer: Entity<Layer>,
    composer_motion: Slots,
    beneath_composer: Entity<Layer>,
    beneath_composer_motion: Slots,
    /// The list of the turns up over the page in a narrow window, and what goes on moving in it: over the message box,
    /// which is drawn after [`Root`] lays it out.
    turn_sheet: Entity<Part>,
    over_turn_sheet: Entity<Layer>,
    turn_sheet_motion: Slots,
    /// Where the screen shown goes, of those that are views of their own ([`Root::screen_view`]): one shows at a time.
    screen_spot: Spot,
    /// The parts of that screen that go on moving, drawn over it: their frames draw it, and not the screen.
    pub(super) over_screen: Entity<Layer>,
    pub(super) screen_motion: Slots,
    /// The parts of that screen that go on moving under it, where it shows what lies under it: laid out
    /// `.over(&root.parts.beneath_screen_motion)`.
    beneath_screen: Entity<Layer>,
    beneath_screen_motion: Slots,
    /// The detail of a plugin, over the screen: gpui draws what is deferred at one priority in the order it was deferred,
    /// and the cards' peek cards are at the detail's ([`dialogs::PLUGIN_DETAIL_PRIORITY`]).
    plugin_detail: Entity<Part>,
    /// Where the sidebar goes ([`SidebarView`]).
    sidebar_spot: Spot,
    /// The parts of the sidebar that go on moving, drawn over it: their frames draw it, and not the sidebar.
    over_sidebar: Entity<Layer>,
    pub(super) sidebar_motion: Slots,
    /// Where the tabs go ([`super::session_tabs::view::SessionTabsView`]).
    tabs_spot: Spot,
    /// The parts of the tabs that go on moving, drawn over them, and those of the list of the past conversations they
    /// open, deferred as it is: their frames draw them, and not the tabs.
    pub(super) over_tabs: Entity<Layer>,
    tabs_motion: Slots,
    over_tabs_popover: Entity<Layer>,
    tabs_popover_motion: Slots,
    /// Where the panel of the session goes ([`super::dock_panel::DockView`]: the files, the Git graph, the terminal):
    /// beside the conversation, over it when the window leaves too little room for both, or in its place in a narrow one.
    dock_spot: Spot,
    /// The room [`Root`] last laid the panel out in.
    dock_room: Cell<f32>,
    /// The parts of the panel that go on moving, drawn over it: their frames draw it, and not the panel.
    over_dock: Entity<Layer>,
    pub(super) dock_motion: Slots,
    /// What lies over the whole window: the viewer of the images, the accounts.
    pub(super) overlays: Entity<Part>,
    /// The parts of what lies over the window that go on moving, drawn over it: their frames draw it, and not the
    /// viewers and the accounts.
    over_overlays: Entity<Layer>,
    pub(super) overlays_motion: Slots,
}

impl Parts {
    pub(super) fn new(cx: &mut Context<Root>) -> Self {
        let root = cx.weak_entity();
        let part = |draw, cx: &mut Context<Root>| {
            cx.new(|_| Part {
                root: root.clone(),
                draw,
            })
        };
        let conversation_motion = Slots::default();
        let root_motion = Slots::default();
        let modal_motion = Slots::default();
        let launch_motion = Slots::default();
        let palette_motion = Slots::default();
        let update_lock_motion = Slots::default();
        let composer_motion = Slots::default();
        let beneath_composer_motion = Slots::default();
        let turn_sheet_motion = Slots::default();
        let screen_motion = Slots::default();
        let beneath_screen_motion = Slots::default();
        let sidebar_motion = Slots::default();
        let tabs_motion = Slots::default();
        let tabs_popover_motion = Slots::default();
        let dock_motion = Slots::default();
        let overlays_motion = Slots::default();
        Self {
            conversation_spot: Spot::default(),
            picked: cx.new(|_| conversation_pick::Layer::new(root.clone())),
            over_conversation: cx.new(|_| Layer::new(conversation_motion.clone())),
            conversation_motion,
            working: part(draw_working, cx),
            working_slot: WorkingSlot::default(),
            over_root: cx.new(|_| Layer::new(root_motion.clone())),
            root_motion,
            over_modals: cx.new(|_| Layer::new(modal_motion.clone())),
            modal_motion,
            over_launch: cx.new(|_| Layer::new(launch_motion.clone())),
            launch_motion,
            over_palette: cx.new(|_| Layer::new(palette_motion.clone())),
            palette_motion,
            over_update_lock: cx.new(|_| Layer::new(update_lock_motion.clone())),
            update_lock_motion,
            composer_spot: Spot::default(),
            over_composer: cx.new(|_| Layer::new(composer_motion.clone())),
            composer_motion,
            beneath_composer: cx.new(|_| Layer::new(beneath_composer_motion.clone())),
            beneath_composer_motion,
            turn_sheet: part(draw_turn_sheet, cx),
            over_turn_sheet: cx.new(|_| Layer::new(turn_sheet_motion.clone())),
            turn_sheet_motion,
            screen_spot: Spot::default(),
            over_screen: cx.new(|_| Layer::new(screen_motion.clone())),
            screen_motion,
            beneath_screen: cx.new(|_| Layer::new(beneath_screen_motion.clone())),
            beneath_screen_motion,
            plugin_detail: part(draw_plugin_detail, cx),
            sidebar_spot: Spot::default(),
            over_sidebar: cx.new(|_| Layer::new(sidebar_motion.clone())),
            sidebar_motion,
            tabs_spot: Spot::default(),
            over_tabs: cx.new(|_| Layer::new(tabs_motion.clone())),
            tabs_motion,
            over_tabs_popover: cx.new(|_| Layer::new(tabs_popover_motion.clone())),
            tabs_popover_motion,
            dock_spot: Spot::default(),
            dock_room: Cell::new(0.),
            over_dock: cx.new(|_| Layer::new(dock_motion.clone())),
            dock_motion,
            overlays: part(draw_overlays, cx),
            over_overlays: cx.new(|_| Layer::new(overlays_motion.clone())),
            overlays_motion,
        }
    }

    /// The layers the parts of the tabs that go on moving are laid out over.
    pub(super) fn tabs_layers(&self) -> TabsLayers<'_> {
        TabsLayers {
            tabs: &self.tabs_motion,
            popover: &self.tabs_popover_motion,
        }
    }

    /// The layer the parts of the conversation that go on moving are laid out over.
    pub(super) fn conversation_layer(&self) -> &Slots {
        &self.conversation_motion
    }

    /// Draws the list of the turns over a narrow window again.
    pub(super) fn redraw_turn_sheet(&self, cx: &mut App) {
        App::notify(cx, self.turn_sheet.entity_id());
    }

    /// Where the conversation lays out the work going on.
    pub(super) fn working_slot(&self) -> WorkingSlot {
        self.working_slot.clone()
    }

    /// Forgets what moves in the conversation, as [`Self::screen_drawn`] does in the screen.
    pub(super) fn conversation_drawn(&self) {
        self.conversation_motion.clear();
        self.working_slot.set(None);
    }

    /// The conversation's last `under` pixels take no pointer ([`Slots::end_under`]).
    pub(super) fn conversation_ends_under(&self, under: Pixels) {
        self.conversation_motion.end_under(under);
    }

    /// Forgets what moves in the tabs, as [`Self::screen_drawn`] does in the screen.
    pub(super) fn tabs_drawn(&self) {
        self.tabs_motion.clear();
        self.tabs_popover_motion.clear();
    }

    /// The layers the parts of the message box of Just Chat's page are laid out over: the page is a view of its own, and
    /// draws the box itself.
    pub(super) fn screen_layers(&self) -> BoxLayers<'_> {
        BoxLayers {
            over: &self.screen_motion,
            beneath: &self.beneath_screen_motion,
        }
    }

    /// The layers the parts of the message box are laid out over, where [`ComposerView`] draws it.
    pub(super) fn composer_layers(&self) -> BoxLayers<'_> {
        BoxLayers {
            over: &self.composer_motion,
            beneath: &self.beneath_composer_motion,
        }
    }

    /// Forgets where the message box laid out the conversation, and what moves in it, as [`Self::screen_drawn`] does in
    /// the screen.
    pub(super) fn composer_drawn(&self) {
        self.conversation_spot.forget();
        self.composer_motion.clear();
        self.beneath_composer_motion.clear();
    }

    /// Forgets what moves in the screen that is a view of its own: run as it is drawn again, which lays out again what
    /// it still has.
    pub(super) fn screen_drawn(&self) {
        self.screen_motion.clear();
        self.beneath_screen_motion.clear();
    }

    /// Forgets what moves in the palettes and the dialogs, as [`Self::screen_drawn`] does in the screen.
    pub(super) fn overlay_drawn(&self) {
        self.modal_motion.clear();
        self.palette_motion.clear();
    }

    /// Forgets where [`Root`] laid out the parts it does not draw, and what moves in it: run as [`Root`] is drawn
    /// again, which lays out again those it still has.
    pub(super) fn root_drawn(&self) {
        self.composer_spot.forget();
        self.screen_spot.forget();
        self.dock_spot.forget();
        self.sidebar_spot.forget();
        self.tabs_spot.forget();
        self.root_motion.clear();
        self.update_lock_motion.clear();
    }

    /// Where the conversation goes, laid out as it is in the message box's column: [`Shell`] draws it there.
    pub(super) fn transcript(&self) -> AnyElement {
        self.conversation_spot.hold().flex_1().min_h_0().into_any_element()
    }

    /// Where the conversation goes with its message box, in the column of the session's screen or a Reaction's: [`Shell`]
    /// draws them there.
    pub(super) fn conversation_and_box(&self) -> AnyElement {
        self.composer_spot.hold().flex_1().min_h_0().into_any_element()
    }

    /// Where the tabs go, `height` high, over the screen under them: [`Shell`] draws them there.
    pub(super) fn tabs(&self, height: f32) -> AnyElement {
        traffic_lights::tabs_laid_out();
        self.tabs_spot
            .hold()
            .flex_none()
            .w_full()
            .h(px(height))
            .into_any_element()
    }

    /// Where a screen that is a view of its own goes, in the room beside the sidebar: [`Shell`] draws it there.
    pub(super) fn screen(&self) -> AnyElement {
        self.screen_spot
            .hold()
            .size_full()
            .flex_1()
            .min_w_0()
            .into_any_element()
    }

    /// `screen`, as the view of its own that draws it where [`Self::screen`] is, and over its top what the window is
    /// dragged by: [`Root`], laid out before it, does not know what it tells is empty.
    pub(super) fn dragged_by_its_top(screen: impl IntoElement) -> AnyElement {
        div()
            .relative()
            .size_full()
            .flex()
            .child(screen)
            .children(window_controls::top("screen-drag", 0.))
            .into_any_element()
    }

    /// What lies over the whole window drawn again, and not [`Root`], as what it alone shows changes.
    pub(super) fn redraw_overlays(&self, cx: &mut App) {
        self.overlays.update(cx, |_, cx| cx.notify());
    }

    /// The ids of what moves under Just Chat's page.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn under_the_chat(&self, cx: &App) -> Vec<String> {
        self.beneath_screen.read(cx).laid_out_ids()
    }

    /// Where the panel beside the conversation goes, laid out as `room` lays it out: [`Shell`] draws it there.
    pub(super) fn docked(&self, layout: super::dock_panel::Dock, room: f32) -> AnyElement {
        self.dock_room.set(room);
        self.dock_spot
            .hold()
            .when(layout.overlay, |b| b.absolute().right_0().top_0())
            .flex_none()
            .min_h_0()
            .h_full()
            .w(gpui::px(layout.width))
            .into_any_element()
    }

    /// Where the panel goes in the conversation's place, `room` wide: [`Shell`] draws it there.
    pub(super) fn panel_alone(&self, room: f32) -> AnyElement {
        self.dock_room.set(room);
        self.dock_spot
            .hold()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .into_any_element()
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn conversation_place(&self) -> Option<Place> {
        self.conversation_at()()
    }

    /// The room the message box last laid out for the conversation.
    pub(super) fn conversation_room(&self) -> gpui::Size<Pixels> {
        self.conversation_spot
            .get()
            .map(|place| place.bounds.size)
            .unwrap_or_default()
    }

    /// Where the message box last laid out the conversation, while [`Root`] lays the box out.
    fn conversation_at(&self) -> impl Fn() -> Option<Place> + Clone + use<> {
        let (within, spot) = (self.composer_spot.clone(), self.conversation_spot.clone());
        move || within.get().and(spot.get())
    }

    pub(super) fn dock_room(&self) -> f32 {
        self.dock_room.get()
    }

    /// The conversation, `view`, where the message box laid it out, what moves in it, and the work going on drawn over
    /// it.
    fn under_root(&self, view: AnyView) -> impl IntoElement + use<> {
        let at = self.conversation_at();
        let picked = (at.clone(), self.picked.clone());
        let over_conversation = (at.clone(), self.over_conversation.clone());
        let working = (at.clone(), self.working_slot.clone(), self.working.clone());
        div()
            .absolute()
            .inset_0()
            // Drawn before [`Root`], Tab goes through it after the sidebar and the tabs ([`Root::tab_session`]).
            .tab_group()
            .child(drawn_at(move || {
                let place = at()?;
                let view = view.cached(StyleRefinement::default().size_full());
                Some((touch::under_box(view), place.bounds, place.mask))
            }))
            .child(drawn_at(move || {
                let (at, layer) = picked;
                let place = at()?;
                Some((AnyView::from(layer).into_any_element(), place.bounds, place.mask))
            }))
            .child(drawn_at(move || {
                let (at, layer) = over_conversation;
                let place = at()?;
                Some((AnyView::from(layer).into_any_element(), place.bounds, place.mask))
            }))
            .child(drawn_at(move || {
                let (at, slot, working) = working;
                let place = at()?;
                let at = slot.get()?;
                let mask = place.mask.intersect(&place.bounds);
                Some((AnyView::from(working).into_any_element(), at, mask))
            }))
    }

    /// The message box, `view`, where [`Root`] laid it out with the conversation, what moves in it and under it. In
    /// groups of its own as the conversation, Tab comes to it after the conversation.
    fn composer_under_root(&self, view: Entity<ComposerView>) -> impl IntoElement + use<> {
        let spot = self.composer_spot.clone();
        let layer = |layer: &Entity<Layer>| {
            let (spot, layer) = (self.composer_spot.clone(), layer.clone());
            drawn_at(move || {
                let place = spot.get()?;
                Some((AnyView::from(layer).into_any_element(), place.bounds, place.mask))
            })
        };
        div()
            .absolute()
            .inset_0()
            .child(Beneath {
                over: drawn_at(move || {
                    let place = spot.get()?;
                    let view = AnyView::from(view).cached(StyleRefinement::default().size_full());
                    Some((view.into_any_element(), place.bounds, place.mask))
                })
                .into_any_element(),
                under: layer(&self.beneath_composer).into_any_element(),
            })
            .child(layer(&self.over_composer))
    }

    /// Where the sidebar goes, `width` wide beside the page, or, where it is a drawer over it, none: [`Shell`] draws it there.
    pub(super) fn sidebar(&self, width: f32) -> AnyElement {
        self.sidebar_spot
            .hold()
            .flex_none()
            .h_full()
            .w(px(width))
            .into_any_element()
    }

    /// The sidebar, `view`, where [`Root`] laid it out: painted before the rest, in no group of its own, Tab comes to it
    /// first, and to the conversation, a group, after what [`Root`] draws.
    fn sidebar_under_root(&self, view: Entity<SidebarView>) -> impl IntoElement + use<> {
        let spot = self.sidebar_spot.clone();
        drawn_at(move || {
            let place = spot.get()?;
            let view = AnyView::from(view).cached(StyleRefinement::default().size_full());
            Some((view.into_any_element(), place.bounds, place.mask))
        })
    }

    /// What moves in the sidebar, drawn with it only, as the panel's is ([`Self::dock_over_root`]).
    fn moving_in_sidebar(&self) -> impl IntoElement + use<> {
        let (spot, layer) = (self.sidebar_spot.clone(), self.over_sidebar.clone());
        drawn_at(move || {
            let place = spot.get()?;
            Some((AnyView::from(layer).into_any_element(), place.bounds, place.mask))
        })
    }

    /// The tabs, `view`, where [`Root`] laid them out: painted after [`Root`], in no group of their own, Tab comes to
    /// them after the bar [`Root`] draws over them, and to what it draws under them ([`under_tabs`]) after them.
    fn tabs_over_root(&self, view: Entity<SessionTabsView>) -> impl IntoElement + use<> {
        let spot = self.tabs_spot.clone();
        drawn_at(move || {
            let place = spot.get()?;
            let view = AnyView::from(view).cached(StyleRefinement::default().size_full());
            Some((view.into_any_element(), place.bounds, place.mask))
        })
    }

    /// What moves in the tabs, drawn with them only, as the panel's is ([`Self::dock_over_root`]).
    fn moving_in_tabs(&self, layer: &Entity<Layer>) -> impl IntoElement + use<> {
        let (spot, layer) = (self.tabs_spot.clone(), layer.clone());
        drawn_at(move || {
            let place = spot.get()?;
            Some((AnyView::from(layer).into_any_element(), place.bounds, place.mask))
        })
    }

    /// The screen shown, `view`, where [`Root`] laid it out, and what moves in it and under it. In no group of its own, Tab comes to
    /// it from the sidebar and the bands over it, as when it was drawn in [`Root`].
    fn screen_over_root(&self, view: AnyView) -> impl IntoElement + use<> {
        let spot = self.screen_spot.clone();
        let over_screen = (self.screen_spot.clone(), self.over_screen.clone());
        let beneath_screen = (self.screen_spot.clone(), self.beneath_screen.clone());
        let screen = drawn_at(move || {
            let place = spot.get()?;
            let view = view.cached(StyleRefinement::default().size_full());
            Some((view.into_any_element(), place.bounds, place.mask))
        });
        let beneath_screen = drawn_at(move || {
            let (spot, layer) = beneath_screen;
            let place = spot.get()?;
            Some((AnyView::from(layer).into_any_element(), place.bounds, place.mask))
        });
        div()
            .absolute()
            .inset_0()
            .child(Beneath {
                over: screen.into_any_element(),
                under: beneath_screen.into_any_element(),
            })
            .child(drawn_at(move || {
                let (spot, layer) = over_screen;
                let place = spot.get()?;
                Some((AnyView::from(layer).into_any_element(), place.bounds, place.mask))
            }))
    }

    /// The panel, `dock`, where [`Root`] laid it out, and what moves in it. Its layer is drawn with
    /// it only: once the panel is not, what it laid out last is not where it lies.
    fn dock_over_root(&self, dock: Entity<DockView>) -> impl IntoElement + use<> {
        let spot = self.dock_spot.clone();
        let over_dock = (self.dock_spot.clone(), self.over_dock.clone());
        let dock = div()
            .absolute()
            .inset_0()
            .child(drawn_at(move || {
                let place = spot.get()?;
                let view = AnyView::from(dock).cached(StyleRefinement::default().size_full());
                Some((view.into_any_element(), place.bounds, place.mask))
            }))
            .child(drawn_at(move || {
                let (spot, layer) = over_dock;
                let place = spot.get()?;
                Some((AnyView::from(layer).into_any_element(), place.bounds, place.mask))
            }));
        // Two groups deep, as the message box, which it comes after ([`Root::tab_session`]).
        div().absolute().inset_0().tab_group().child(dock.tab_group())
    }
}

/// The layers that draw the parts of the tabs that go on moving: those laid out in the tabs, and those in the list of the
/// past conversations they open.
#[derive(Clone, Copy)]
pub(super) struct TabsLayers<'a> {
    pub(super) tabs: &'a Slots,
    pub(super) popover: &'a Slots,
}

/// The layers that draw the parts of the message box that go on moving.
#[derive(Clone, Copy)]
pub(super) struct BoxLayers<'a> {
    /// Over the view the box is drawn in.
    pub(super) over: &'a Slots,
    /// Under it, over the conversation.
    pub(super) beneath: &'a Slots,
}

/// What `part` gives, laid out at its bounds and cut to its mask, over what is drawn before it. It is read as the
/// element is laid out, once what is drawn before it has laid out where it goes.
pub(super) fn drawn_at(
    part: impl FnOnce() -> Option<(AnyElement, Bounds<Pixels>, Bounds<Pixels>)> + 'static,
) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let (mut part, bounds, mask) = part()?;
            window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
                part.layout_as_root(bounds.size.into(), window, cx);
                part.prepaint_at(bounds.origin, window, cx);
            });
            Some((part, mask))
        },
        |_, part, window, cx| {
            if let Some((mut part, mask)) = part {
                window.with_content_mask(Some(ContentMask { bounds: mask }), |window| part.paint(window, cx));
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The window's view: [`Root`], drawn from gpui's cache until it is notified, and the parts drawn where it lays them
/// out. It takes the window's keys, focus and mouse for [`Root`], as the parts are not drawn in [`Root`].
pub struct Shell {
    root: Entity<Root>,
    /// The field typed in on a device used by touch, as it was last looked at whether to bring it into view.
    typed: Option<Looked>,
}

/// The field typed in, how high it was, how high what is seen of the window, and how many times more it is brought into
/// view if it is not yet: what it is in may move no further.
struct Looked {
    field: WeakFocusHandle,
    tall: Pixels,
    seen: Pixels,
    left: usize,
}

impl Shell {
    /// The window's view, opened after the update `back`, if one did not go through.
    pub fn new(back: Option<Back>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root = cx.new(|cx| Root::new(back, window, cx));
        Self::over(root, window, cx)
    }

    /// The view of `window` over `root`, from the side that the language in use is read from.
    fn over(root: Entity<Root>, window: &mut Window, cx: &mut App) -> Self {
        reading::turn(window, cx);
        Self { root, typed: None }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        touch::measure(window);
        if touch::on() {
            // Once it is laid out in what is seen of the window now.
            cx.defer_in(window, Self::reveal_typed);
        }
        let undo = self.root.update(cx, |root, cx| root.undo_offered(cx));
        let root = self.root.read(cx);
        let shell = focus_ring::watch_input(div())
            .key_context("Gasho")
            .track_focus(&root.focus)
            .map(|shell| super::trial::lock_keys(shell, &self.root, window))
            .map(|shell| super::trial::watch_keys(shell, &self.root, window))
            .map(|shell| super::key_actions::take_copy(shell, &self.root, window))
            .map(|shell| super::trial::take_keys(shell, &self.root, window))
            .map(|shell| super::trial::take_plugin_keys(shell, &self.root, window))
            .map(|shell| super::key_actions::take_keys(shell, &self.root, window))
            .on_mouse_move(window.listener_for(&self.root, |this, event: &MouseMoveEvent, _, cx| {
                this.drag_edges(event, cx);
                this.dock.update(cx, |dock, cx| dock.drag_panel_image(event, cx));
                this.drag_attached_image(event, cx);
                this.drag_tab(event.position, cx);
                this.drag_home_tile(event.position, cx);
                this.drag_sidebar_item(event.position, cx);
            }))
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                window.listener_for(&self.root, |this, _: &MouseDownEvent, _, cx| {
                    this.travel_shortcut(Way::Back, cx)
                }),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                window.listener_for(&self.root, |this, _: &MouseDownEvent, _, cx| {
                    this.travel_shortcut(Way::Forward, cx)
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                window.listener_for(&self.root, |this, _: &MouseUpEvent, _, cx| {
                    this.release_edges(cx);
                    this.dock.update(cx, DockView::stop_panel_image_drag);
                    this.stop_attached_image_drag(cx);
                    this.release_tab(cx);
                    this.release_home_tile(cx);
                    this.release_sidebar_item(cx);
                }),
            )
            .relative()
            .size_full()
            .bg(BACKGROUND())
            .map(window_text);
        if touch::on() {
            // In what is seen of the window, whose ground goes on to its edges.
            let seen = touch::visible(window);
            shell.child(touch::unlight()).child(
                self.layers(
                    div()
                        .absolute()
                        .left(seen.left())
                        .top(seen.top())
                        .w(seen.size.width)
                        .h(seen.size.height),
                    root,
                    undo,
                    window,
                    cx,
                ),
            )
        } else {
            self.layers(shell, root, undo, window, cx)
        }
    }
}

impl Shell {
    /// Brings the field typed in into view, as a browser does, as the keyboard comes over it, as another is touched while
    /// the keyboard is up, and as it grows with its text. Scrolled away by the finger, it stays there.
    fn reveal_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        const TIMES: usize = 3;
        /// What stays clear over and under a card's field, in the row of its answer.
        const AROUND: Pixels = px(10.);

        let Some(typed) = touch::typed_in(window, cx) else {
            self.typed = None;
            return;
        };
        let (tall, seen) = (typed.bounds.size.height, touch::room(window).height);
        let left = match &self.typed {
            Some(was) if was.field == typed.focus && tall <= was.tall && seen >= was.seen => was.left,
            _ => TIMES,
        };
        let left = if left == 0 {
            0
        } else if let Some(scrolls) = self.root.read(cx).card_typed_in(window, cx) {
            tab_stops::reveal(typed.bounds.dilate(AROUND), scrolls);
            window.refresh();
            0
        } else if typed.reveal(window, cx) {
            left - 1
        } else {
            0
        };
        self.typed = Some(Looked {
            field: typed.focus,
            tall,
            seen,
            left,
        });
    }

    /// All the window shows, in `el`, which is as large as what is seen of it, `undo` among it.
    fn layers(&self, el: Div, root: &Root, undo: Option<Entity<UndoToast>>, window: &Window, cx: &App) -> Div {
        let parts = &root.parts;
        // On macOS: where the window's three buttons lie over it, and where it is dragged by.
        let lights = traffic_lights::lay(root, window);
        let controls = window_controls::shown() && !super::trial::takes_full_screen(root, cx);
        el
            // Before all the rest, for a click to know the drag it ends: gpui tells the last drawn of the mouse first.
            .child(follow_sorted(&self.root))
            .children(super::trial::watch_buttons(&self.root))
            // Before the dialogs, deferred at the same priority: they are drawn over it.
            .children(undo)
            .child(Beneath {
                over: div()
                    .absolute()
                    .inset_0()
                    .child(AnyView::from(self.root.clone()).cached(StyleRefinement::default().size_full()))
                    .child(parts.tabs_over_root(root.tabs_view.clone()))
                    .into_any_element(),
                under: Beneath {
                    over: parts.composer_under_root(root.composer.clone()).into_any_element(),
                    under: div()
                        .absolute()
                        .inset_0()
                        .child(parts.sidebar_under_root(root.sidebar_view.clone()))
                        .child(parts.under_root(root.conversation_view()))
                        .into_any_element(),
                }
                .into_any_element(),
            })
            .child(AnyView::from(parts.turn_sheet.clone()).cached(StyleRefinement::default().absolute().inset_0()))
            .child(parts.over_turn_sheet.clone())
            .when(root.overlay_shown(cx), |b| {
                let overlay = AnyView::from(root.overlay.clone());
                b.child(overlay.cached(StyleRefinement::default().absolute().inset_0()))
            })
            .child(parts.over_root.clone())
            .child(parts.moving_in_sidebar())
            .child(parts.moving_in_tabs(&parts.over_tabs))
            .children(root.screen_view().map(|view| parts.screen_over_root(view)))
            // Not from gpui's cache, as the others are: its dialog is deferred, and the view of the plugin's settings in it
            // is drawn from the cache. gpui 0.3.0 would not draw that view again with the detail, but from where it was in
            // the scene as it was last drawn itself, and not in the last frame: what is there now may open a layer and not
            // close it, which ends a debug build (4rtofl/Gasho.GPUI#1181).
            .child(div().absolute().inset_0().child(parts.plugin_detail.clone()))
            .children(super::trial::header_layer(root))
            .child(parts.dock_over_root(root.dock.clone()))
            .children(super::trial::plugin_layer(root))
            .child(AnyView::from(parts.overlays.clone()).cached(StyleRefinement::default().absolute().inset_0()))
            // The settings, where they are a dialog.
            .when(super::trial::settings_modal_open(root), |b| {
                let settings = AnyView::from(root.settings.clone());
                b.child(settings.cached(StyleRefinement::default().absolute().inset_0()))
            })
            .children(super::trial::monitor_layer(root, cx))
            .children(super::trial::logs_layer(root, cx))
            // What 「端末」 asks over them, deferred after them.
            .children(super::trial::setup_over_view(root).map(|view| div().absolute().inset_0().child(view)))
            .child(parts.over_overlays.clone())
            // Deferred after the tabs' popover, of the same priority: gpui draws them in the order they were deferred.
            .child(deferred(parts.over_tabs_popover.clone()).with_priority(1))
            // Of the same priority, it is drawn after the dialogs, which were deferred before it.
            .when(root.overlay_shown(cx), |b| {
                b.child(deferred(parts.over_modals.clone()).with_priority(dialogs::MODAL_PRIORITY))
                    .child(deferred(parts.over_palette.clone()).with_priority(palette::PRIORITY))
            })
            .when(root.launch_dialog(), |b| {
                b.child(deferred(parts.over_launch.clone()).with_priority(dialogs::MODAL_PRIORITY))
            })
            .when(super::trial::update_lock_shown(root), |b| {
                b.child(deferred(parts.over_update_lock.clone()).with_priority(UPDATE_LOCK_PRIORITY))
            })
            .when(lights.is_some(), |b| {
                // With no sidebar, the window is dragged by its top, as high as the row the buttons are on.
                b.when(lights == Some(traffic_lights::Place::Top), |b| {
                    b.child(
                        traffic_lights::row("window-drag-top", traffic_lights::ROW)
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0(),
                    )
                })
                .when(!window_controls::shown(), |b| b.child(window_controls::tell()))
            })
            .when(controls, |b| {
                // The top bar over a narrow window's page is as high as the buttons at its right.
                let connected = matches!(root.screen, Screen::Connected(_));
                let narrow = connected && sidebar::is_narrow(f32::from(touch::room(window).width));
                let height = if narrow {
                    sidebar::TOP_BAR
                } else {
                    window_controls::HEIGHT
                };
                // An image or a file is open over the window on black, in every theme.
                let over_dark = root.viewer_shown(cx);
                // With no sidebar, the window is dragged by its top, left of the buttons.
                b.when(!connected, |b| {
                    b.child(window_controls::drags(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right(px(window_controls::WIDTH))
                            .h(px(window_controls::HEIGHT)),
                        "window-drag-top",
                    ))
                })
                .child(window_controls::tell())
                // Over all the rest, the dialogs and the palette too, as the system's titlebar is.
                .child(
                    deferred(div().absolute().top_0().right_0().child(window_controls::render(
                        window.is_maximized(),
                        height,
                        over_dark,
                    )))
                    .with_priority(window_controls::PRIORITY),
                )
            })
    }
}

/// Follows the row of the sidebar held wherever the mouse goes in the window, as gasho-web's listeners on `window`: the
/// drawer of a narrow window and its backdrop keep the mouse from what they are drawn over, the window's view too.
fn follow_sorted(root: &Entity<Root>) -> impl IntoElement {
    let (moved, released) = (root.clone(), root.clone());
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase.bubble() {
                    moved.update(cx, |this, cx| this.drag_sorted(event.position, cx));
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase.bubble() && event.button == MouseButton::Left {
                    released.update(cx, |this, cx| this.release_sorted(cx));
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// `child`, which [`Root`] draws under the tabs: Tab comes to it after them, though they are painted after it, and
/// before the conversation, a group ([`Parts::under_root`]). Laid out as `child` is.
pub(super) fn under_tabs(child: impl IntoElement) -> UnderTabs {
    UnderTabs(child.into_any_element())
}

pub(super) struct UnderTabs(AnyElement);

impl Element for UnderTabs {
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
        (self.0.request_layout(window, cx), ())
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
        self.0.prepaint(window, cx);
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
        // gpui goes to what is in no group first, then by the numbers of the groups: the conversation's controls are in
        // the group 0, at 0.
        window.with_tab_group(Some(0), |window| {
            window.with_tab_group(Some(-1), |window| self.0.paint(window, cx))
        });
    }
}

/// `over` laid out and prepainted first, and `under` after it, once `over` has laid out where it goes; `under` painted
/// first, under `over`. The mouse finds `under` before `over`, as gpui finds hitboxes in the order they are prepainted:
/// what [`Root`] draws over the conversation does not hold the mouse from it, and stops a press on its way there itself
/// ([`Root::press_over_conversation`]).
struct Beneath {
    over: AnyElement,
    under: AnyElement,
}

impl Element for Beneath {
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
        let children = [
            self.over.request_layout(window, cx),
            self.under.request_layout(window, cx),
        ];
        let style = Style {
            size: Size::full(),
            ..Style::default()
        };
        (window.request_layout(style, children, cx), ())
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
        self.over.prepaint(window, cx);
        self.under.prepaint(window, cx);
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
        self.under.paint(window, cx);
        self.over.paint(window, cx);
    }
}

impl Root {
    /// Tells the parts whose state changed to be drawn again. Run each time [`Root`] is notified.
    pub(super) fn parts_changed(&mut self, cx: &mut Context<Self>) {
        super::trial::follow_plugin_places(self, cx);
        super::trial::follow_subtasks(self, cx);
        super::trial::follow_header(self, cx);
        // Before the conversation is looked at: its page is the one of the instruction just sent.
        self.sync_sent_page();
        self.conversation_changed(cx);
        // Drawn from much of the window's state, these are drawn again each time [`Root`] is told to be.
        for part in [&self.parts.overlays, &self.parts.plugin_detail, &self.parts.turn_sheet] {
            part.update(cx, |_, cx| cx.notify());
        }
        App::notify(cx, self.composer.entity_id());
        App::notify(cx, self.dock.entity_id());
        App::notify(cx, self.sidebar_view.entity_id());
        App::notify(cx, self.tabs_view.entity_id());
        if let Some(view) = self.screen_view() {
            App::notify(cx, view.entity_id());
        }
        if self.overlay_shown(cx) {
            App::notify(cx, self.overlay.entity_id());
        }
        if super::trial::settings_modal_open(self) {
            App::notify(cx, self.settings.entity_id());
        }
        super::trial::monitor_changed(self, cx);
        super::trial::logs_changed(self, cx);
    }

    /// The view of the conversation shown: of its turns a page at a time where it has them, or of the whole of it.
    fn conversation_view(&self) -> AnyView {
        if self.in_pages() {
            self.pages_view.clone().into()
        } else {
            self.transcript_view.clone().into()
        }
    }

    pub(super) fn in_pages(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.shown_turns().is_some())
    }

    /// The id of the view of the conversation shown.
    pub(super) fn conversation_shown(&self) -> EntityId {
        self.conversation_view().entity_id()
    }

    /// Draws the conversation again, whether what it is drawn from changed or not, and not [`Root`].
    pub(super) fn redraw_conversation(&self, cx: &mut App) {
        App::notify(cx, self.conversation_shown());
    }

    /// Whether a palette or a dialog that [`OverlayHost`] draws is open.
    fn overlay_shown(&self, cx: &App) -> bool {
        self.launch_dialog() || matches!(self.screen, Screen::Connected(_)) && self.overlay.read(cx).open()
    }

    /// Whether the launch form is open as a dialog.
    fn launch_dialog(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.launch_open.dialog)
    }

    /// The screen shown, of those that are views of their own.
    pub(super) fn screen_view(&self) -> Option<AnyView> {
        match &self.screen {
            Screen::Connected(live) => match live.route {
                Route::Devices => Some(self.devices.clone().into()),
                Route::Automations => Some(self.automations.clone().into()),
                Route::Plugins => Some(self.plugins.clone().into()),
                Route::Accounts => Some(self.accounts.clone().into()),
                Route::Settings => Some(self.settings.clone().into()),
                Route::JustChat => Some(self.just_chat.clone().into()),
                _ if super::home::home_shown(live) => Some(self.home.clone().into()),
                _ => None,
            },
            _ => None,
        }
    }
}

fn draw_working(root: &mut Root, _: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    match &root.transcript_view.read(cx).working {
        Some(work) => {
            let scale = detail::chat_scale(root.chat_text_size);
            // gasho-web's star and light stand still where the OS asks for less motion (`prefers-reduced-motion`).
            let shown = if anim::motion_reduced(cx) {
                detail::Shown::Still
            } else {
                detail::Shown::Moving
            };
            detail::render_working(work, now_ms(), scale, shown).into_any_element()
        }
        None => Empty.into_any_element(),
    }
}

fn draw_turn_sheet(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    root.parts.turn_sheet_motion.clear();
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    let layer = &root.parts.turn_sheet_motion;
    let sheet = session_pages::turn_sheet(live, &root.pages_view.read(cx).query, layer, window, cx);
    div().size_full().children(sheet).into_any_element()
}

fn draw_plugin_detail(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    let Some(dialog) = live.dialog(cx) else {
        return Empty.into_any_element();
    };
    let id = match dialog {
        dialogs::Dialog::PluginDetail(id) => id,
        dialog => match dialog.over_detail() {
            Some(id) => id,
            None => return Empty.into_any_element(),
        },
    };
    let desktop = touch::room(window).width >= px(plugins_grid::DESKTOP);
    plugins_grid::detail(live, root.plugins_page(cx), id, desktop, cx)
}

fn draw_overlays(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    root.parts.overlays_motion.clear();
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    let viewer_online = live.open_session().is_some_and(|(m, _)| m.connected);
    let window_size = super::touch::room(window);
    let mut file_viewer_drawn = false;
    let viewer = live
        .detail
        .as_ref()
        .filter(|_| !root.modal_open(cx))
        .and_then(|d| match (&d.viewer, &d.attached) {
            (Some(v), _) => Some(detail::render_viewer(d, v, viewer_online, cx).into_any_element()),
            (None, Some(a)) => {
                file_viewer_drawn = a.in_file;
                let (entry, stops) = (d.media.get(&a.path), &d.viewer_stops);
                Some(attached_image::render(entry, a, viewer_online, window_size, stops, cx).into_any_element())
            }
            (None, None) => {
                let file = super::trial::file_viewer(root, viewer_online, window_size, cx);
                file_viewer_drawn = file.is_some();
                file
            }
        });
    // The palette and the dialog of a plugin's view come over the Viewer, and what is in them says its tooltips.
    let under_none = !root.palette_open(cx) && !super::trial::plugin_dialog_open(root);
    super::tooltip::cover(file_viewer_drawn && under_none, cx);
    let accounts = root.accounts_page(cx);
    div()
        .relative()
        .size_full()
        .children(viewer)
        .when(accounts.open, |b| {
            b.child(accounts::render(root, live, accounts, window, cx))
        })
        .into_any_element()
}

impl Root {
    /// Draws again what is open over the window, and nothing else of it.
    #[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
    pub(super) fn redraw_overlays(&self, cx: &mut Context<Self>) {
        self.parts.overlays.update(cx, |_, cx| cx.notify());
    }

    /// A second of the work going on has passed: what it says is drawn again, and the transcript is not. The next
    /// second is waited for here, as [`Root`] is not drawn again for it.
    pub(super) fn tick_working(&mut self, cx: &mut Context<Self>) {
        let timed = self.transcript_view.update(cx, |view, _| {
            view.working_tick = None;
            super::timed(view.working.as_ref())
        });
        self.tick_each_second(timed, cx);
        self.parts.working.update(cx, |_, cx| cx.notify());
    }
}

/// The text of the whole window where nothing sets its own: 14px, on gasho-web's `html`'s lines (1.5 times the size)
/// rather than gpui's own (1.618 times it).
fn window_text<E: Styled>(el: E) -> E {
    el.font_family(fonts::sans())
        .text_color(FOREGROUND())
        .text_size(rems(0.875))
        .leading_normal()
}

/// A window drawing the [`Root`] that `root` makes, as the app draws it.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn window_for_test(
    app: &mut gpui::TestAppContext,
    root: impl FnOnce(&mut Context<Root>) -> Root,
) -> (Entity<Root>, &mut gpui::VisualTestContext) {
    // A screen may ask the server (none is there), and the thread of the request (`http::on_worker`) wakes the app's: gpui
    // fails a test for that, unless parking was allowed once. Whether it is allowed now stays as the test says.
    if !app.dispatcher.scheduler().parking_allowed() {
        app.executor().allow_parking();
        app.executor().forbid_parking();
    }
    let (shell, cx) = app.add_window_view(|window, cx| {
        let root = cx.new(root);
        Shell::over(root, window, cx)
    });
    let root = shell.read_with(cx, |shell, _| shell.root.clone());
    // What `Root::new` listens to of its window.
    cx.update(|window, cx| {
        root.update(cx, |_, cx| {
            cx.on_focus_lost(window, Root::focus_lost).detach();
            #[cfg(feature = "canary")]
            cx.observe_window_visibility(window, Root::window_visibility_changed)
                .detach();
        })
    });
    (root, cx)
}

/// Runs the app until `done`, which waits for another thread: the app's executor alone does not know of it.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn run_until(cx: &mut gpui::VisualTestContext, mut done: impl FnMut(&mut gpui::VisualTestContext) -> bool) {
    let start = std::time::Instant::now();
    loop {
        cx.run_until_parked();
        if done(cx) {
            return;
        }
        assert!(start.elapsed() < std::time::Duration::from_secs(10), "still waiting");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// The pointer the window shows once the mouse is moved to `at`: the arrow where nothing asks for another.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn cursor_at(cx: &mut gpui::VisualTestContext, at: gpui::Point<Pixels>) -> gpui::CursorStyle {
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    cx.run_until_parked();
    let id = cx.update(|window, _| window.window_handle().window_id().as_u64());
    // Read away from the window: the one being updated tells nothing of itself.
    let state = cx.cx.update(|cx| cx.debug_state());
    let window = state["windows"]
        .as_array()
        .and_then(|windows| windows.iter().find(|w| w["id"] == id))
        .unwrap_or_else(|| panic!("window {id} in {state}"));
    serde_json::from_value::<Option<gpui::CursorStyle>>(window["cursor_style"].clone())
        .unwrap_or_else(|e| panic!("the pointer over {at:?}: {e}, in {window}"))
        .unwrap_or_default()
}

/// A box the window painted: its ground and the color of its border as 0xRRGGBBAA, 0 without one, and the sides its
/// border is on (the top, the right, the bottom and the left).
#[cfg(all(test, target_os = "linux"))]
#[derive(Debug, PartialEq)]
pub(super) struct PaintedBox {
    pub(super) bounds: gpui::Bounds<Pixels>,
    pub(super) ground: u32,
    pub(super) border: u32,
    pub(super) sides: [bool; 4],
}

/// `color` as 0xRRGGBBAA.
#[cfg(all(test, target_os = "linux"))]
fn painted_hex(color: gpui::Hsla) -> u32 {
    let color = gpui::Rgba::from(color);
    (super::theme::to_hex(color) << 8) | (color.a * 255.).round() as u32
}

/// The boxes the window painted last, each once: gpui paints one with round corners in pieces, each masked to its part
/// of the whole.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn painted_boxes(cx: &mut gpui::VisualTestContext) -> Vec<PaintedBox> {
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let mut boxes = Vec::new();
    for quad in quads {
        let widths = quad.border_widths;
        let sides = [widths.top, widths.right, widths.bottom, widths.left].map(|width| width.0 > 0.);
        let painted = PaintedBox {
            bounds: quad.bounds.map(|at| px(at.0 / scale)),
            ground: quad.background.as_solid().map_or(0, painted_hex),
            border: if sides.contains(&true) {
                painted_hex(quad.border_color)
            } else {
                0
            },
            sides,
        };
        if !boxes.contains(&painted) {
            boxes.push(painted);
        }
    }
    boxes
}

/// The lines 1 wide the window painted last, with their colors as 0xRRGGBBAA: a box as thin as that, and a side of the
/// border of a box without round corners, which gpui paints as the box in the border's color, masked to that side.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn painted_lines(cx: &mut gpui::VisualTestContext) -> Vec<(gpui::Bounds<Pixels>, u32)> {
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    quads
        .into_iter()
        .filter(|quad| quad.corner_radii == gpui::Corners::default() && quad.border_widths == gpui::Edges::default())
        .filter_map(|quad| {
            let seen = quad.bounds.intersect(&quad.content_mask.bounds);
            let seen = seen.map(|at| px(at.0 / scale));
            let thin = seen.size.width == px(1.) || seen.size.height == px(1.);
            thin.then(|| (seen, quad.background.as_solid().map_or(0, painted_hex)))
        })
        .collect()
}

/// How many times each view was drawn: a layer of gasho-gpui-ui-kit counts itself among them.
#[cfg(all(test, target_os = "linux"))]
pub(super) use super::anim::drawn;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::Duration;

    use gpui::App;

    use gasho_gpui::launch::Launch;
    use gasho_gpui::state::{MachineMemory, PastConversation};
    use gpui::{
        Focusable, Point, ScrollDelta, ScrollEvent, SharedString, TestAppContext, VisualTestContext, point, px, size,
    };
    use serde_json::{Value, json};

    use gasho_gpui::plugin::PluginCatalog;
    use gasho_gpui::selectable_list::Key;

    use super::super::dialogs::{Dialog, EndOutside, Repos};
    use super::super::tests::{hub_event, root_for_test};
    use super::super::{INPUT, PAGE_QUERY, PALETTE, Pending, PendingState, Popover, SidePanel};
    use super::*;
    use crate::ui::theme::rgb;
    use gasho_gpui::hub::ProtocolMismatch;
    use gasho_gpui::media_controller::Outcome;

    /// Changes `root` as `change` does, then notifies it, as each change made from an event does: whether the
    /// conversation was told to be drawn again.
    fn drawn_again(
        root: &Entity<Root>,
        drawn: &Cell<usize>,
        cx: &mut App,
        change: impl FnOnce(&mut Root, &mut Context<Root>),
    ) -> bool {
        let before = drawn.get();
        root.update(cx, |root, cx| {
            change(root, cx);
            cx.notify();
        });
        drawn.get() > before
    }

    #[test]
    fn the_conversation_is_drawn_again_only_once_what_it_is_drawn_from_changes() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let drawn = Rc::new(Cell::new(0));
            let _counted = cx.observe(&root.read(cx).transcript_view.clone(), {
                let drawn = drawn.clone();
                move |_, _| drawn.set(drawn.get() + 1)
            });
            // Its turns not read yet, the pages say so.
            let _pages_counted = cx.observe(&root.read(cx).pages_view.clone(), {
                let drawn = drawn.clone();
                move |_, _| drawn.set(drawn.get() + 1)
            });
            let snapshot = hub_event(serde_json::json!({
                "type": "snapshot",
                "machines": [{
                    "id": "m1", "name": "box", "connected": true, "sessionsSeq": 1,
                    "sessions": [
                        {"sessionId": "s1", "cwd": "/repo", "status": "idle"},
                        {"sessionId": "s2", "cwd": "/repo", "status": "idle"}
                    ]
                }]
            }));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.ws_event(snapshot, cx)));

            // A hover outside the conversation, a key typed in the message box, another session working.
            assert!(!drawn_again(&root, &drawn, cx, |_, _| {}));
            assert!(!drawn_again(&root, &drawn, cx, |root, cx| root.set_value(
                super::super::INPUT,
                "途中",
                cx
            )));
            let other = hub_event(serde_json::json!({
                "type": "machine.sessions", "machine": "m1", "seq": 2, "ids": ["s1", "s2"],
                "sessions": [{"sessionId": "s2", "cwd": "/repo", "status": "busy"}]
            }));
            assert!(!drawn_again(&root, &drawn, cx, |root, cx| root.ws_event(other, cx)));
            assert!(!drawn_again(&root, &drawn, cx, |root, cx| root.toggle_popover(Popover::Model, cx)));

            let said = hub_event(serde_json::json!({
                "type": "transcript.append", "machine": "m1", "sessionId": "s1",
                "entries": [{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": "はい"}]}]
            }));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.ws_event(said, cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.toggle_fold("0-0", cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, _| {
                let media = &mut root.detail_mut().unwrap().media;
                media.put("/a.png", Outcome::Failed);
            }));
            // An image opens over the window with nothing read for it: the pill over the conversation goes, and comes back.
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.open_viewer(
                vec!["/a.png".into()],
                0,
                cx
            )));
            assert!(!drawn_again(&root, &drawn, cx, |root, cx| root.toggle_viewer_size(cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.close_viewer(cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root
                .toggle_popover(Popover::SentPrompts, cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.scroll_to_latest(cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, _| {
                root.detail_mut()
                    .unwrap()
                    .set_not_read(super::super::Page::Latest, "見つかりません");
            }));
            // The message box grew: the conversation makes room for it under its end.
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.composer_resized(
                px(140.),
                true,
                cx
            )));
            assert!(!drawn_again(&root, &drawn, cx, |root, cx| root.composer_resized(
                px(140.),
                true,
                cx
            )));
            assert!(drawn_again(&root, &drawn, cx, |root, _| root.chat_text_size += 1));
            assert!(drawn_again(&root, &drawn, cx, |root, _| {
                root.pending_inputs
                    .entry(("m1".into(), "s1".into()))
                    .or_default()
                    .push(Pending {
                        text: "次へ".into(),
                        files: vec![],
                        state: PendingState::Sending,
                        request_id: "r1".into(),
                        after: 1,
                        while_working: false,
                        sent_at: None,
                        page: false,
                        at: 0.,
                    });
            }));
            let busy = hub_event(serde_json::json!({
                "type": "machine.sessions", "machine": "m1", "seq": 3, "ids": ["s1", "s2"],
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "busy"}]
            }));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.ws_event(busy, cx)));
            assert!(drawn_again(&root, &drawn, cx, |root, cx| root.open_session("m1", "s2", cx)));
            // Its conversation read, the pages wait no more.
            assert!(drawn_again(&root, &drawn, cx, |root, _| {
                let mut transcript = root.detail_mut().unwrap().transcript_mut();
                transcript.loaded = true;
                transcript.asked_turns = true;
            }));
            assert!(!drawn_again(&root, &drawn, cx, |_, _| {}));
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// How many times `entity` is notified from now on, for as long as the subscription is kept.
    fn counter<T: 'static>(entity: &Entity<T>, cx: &mut App) -> (Rc<Cell<usize>>, gpui::Subscription) {
        let count = Rc::new(Cell::new(0));
        let counting = cx.observe(entity, {
            let count = count.clone();
            move |_, _| count.set(count.get() + 1)
        });
        (count, counting)
    }

    #[test]
    fn a_frame_of_what_moves_over_the_conversation_draws_it_and_not_the_conversation() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let over = root.read(cx).parts.over_conversation.clone();
            let (conversation, _counting) = counter(&root.read(cx).transcript_view.clone(), cx);
            let (drawn, _counting) = counter(&over, cx);
            let (parts_changed, _counting) = counter(&root, cx);

            // An animation asks for its next frame for the view it is drawn in: what moves over the conversation is
            // drawn in the layer.
            over.update(cx, |_, cx| cx.notify());
            assert_eq!(drawn.get(), 1);
            assert_eq!(conversation.get(), 0);
            assert_eq!(parts_changed.get(), 0, "the window's state is not looked over");
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_second_of_the_work_going_on_draws_what_it_says_and_not_the_conversation() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            let (conversation, _counting) = counter(&root.read(cx).transcript_view.clone(), cx);
            let (working, _counting) = counter(&root.read(cx).parts.working.clone(), cx);
            let (parts_changed, _counting) = counter(&root, cx);

            root.update(cx, |root, cx| root.tick_working(cx));
            assert_eq!(working.get(), 1);
            assert_eq!(conversation.get(), 0);
            assert_eq!(parts_changed.get(), 0, "the window's state is not looked over");
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// The working server m1 serving `session`.
    fn serving(root: &mut Root, session: Value) {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!()
        };
        live.machines.list = vec![
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "sessions": [session]
            }))
            .unwrap(),
        ]
        .into();
    }

    fn idle() -> Value {
        json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"})
    }

    /// Working for 5 seconds: what it says changes each second.
    fn working() -> Value {
        json!({
            "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy",
            "work": {"startedAt": now_ms() - 5000.}
        })
    }

    /// A window `width` wide drawing the conversation of s1 on m1 as the app does, with what `setup` puts in it, told
    /// as each change is.
    fn window(
        app: &mut TestAppContext,
        width: f32,
        setup: impl FnOnce(&mut Root),
    ) -> (Entity<Root>, &mut VisualTestContext) {
        window_with(app, width, |root, _| setup(root))
    }

    fn window_with(
        app: &mut TestAppContext,
        width: f32,
        setup: impl FnOnce(&mut Root, &mut App),
    ) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            setup(&mut root, cx);
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        (root, cx)
    }

    /// Where the conversation is drawn now. gpui keeps a part's `debug_bounds` from where it last drew it, and not from
    /// a frame that took it from the cache, which may be one of two frames before: it is drawn again first.
    fn drawn_bounds(root: &Entity<Root>, cx: &mut VisualTestContext) -> Bounds<Pixels> {
        root.update(cx, |root, cx| root.redraw_conversation(cx));
        cx.run_until_parked();
        cx.debug_bounds("conversation").expect("drawn")
    }

    /// How many times the window's state and the conversation were drawn.
    fn drawn_times(root: &Entity<Root>, cx: &mut VisualTestContext) -> (usize, usize) {
        let conversation = root.read_with(cx, |root, _| root.conversation_shown());
        (drawn::times(root.entity_id()), drawn::times(conversation))
    }

    #[test]
    fn frames_of_what_goes_on_moving_draw_neither_the_window_s_state_nor_the_conversation() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, working());
            live(root).show_dialog(Dialog::Repos(Repos::default()), cx);
            root.overlay.as_mut(cx).open_palette();
        });
        let moving = root.read_with(cx, |root, _| {
            let parts = &root.parts;
            [
                ("the work going on", parts.working.entity_id()),
                ("the conversation's layer", parts.over_conversation.entity_id()),
                ("the window's layer", parts.over_root.entity_id()),
                ("the message box's layer", parts.over_composer.entity_id()),
                ("the layer under the message box", parts.beneath_composer.entity_id()),
                ("the layer of the tabs' popover", parts.over_tabs_popover.entity_id()),
                ("the dialogs' layer", parts.over_modals.entity_id()),
                ("the palette's layer", parts.over_palette.entity_id()),
                ("the layer over the window", parts.over_overlays.entity_id()),
            ]
        });
        assert!(drawn::times(moving[0].1) > 0, "the work going on is shown");
        let still = drawn_times(&root, cx);

        for (name, view) in moving {
            let before = drawn::times(view);
            // An animation asks for its next frame for the view it is drawn in.
            cx.update(|_, cx| cx.notify(view));
            assert_eq!(drawn::times(view), before + 1, "{name}");
            assert_eq!(drawn_times(&root, cx), still, "{name}");
        }
    }

    #[test]
    fn where_the_os_asks_for_less_motion_the_work_going_on_stands_still() {
        for (reduce, moving) in [(true, 0), (false, 2)] {
            let mut app = TestAppContext::single();
            app.update(|cx| anim::set_motion_reduced(cx, reduce));
            let (root, cx) = window(&mut app, 1400., |root| serving(root, working()));
            let working = root.read_with(cx, |root, _| root.parts.working.entity_id());
            let before = anim::moving::times(working);
            cx.update(|_, cx| cx.notify(working));
            // The star twinkling and the light running over the word, or neither: ✻ and the word in its ink.
            assert_eq!(anim::moving::times(working) - before, moving, "reduced: {reduce}");
        }
    }

    #[test]
    fn a_button_of_a_dialog_under_the_pointer_draws_it_for_its_colors_frames_and_not_the_conversation() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, working());
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.show_dialog(
                Dialog::EndOutside(EndOutside {
                    machine: "m1".into(),
                    machine_name: "box".into(),
                    worktree_path: "/repo".into(),
                    worktree_key: "m1:/repo".into(),
                    sessions: vec![],
                    busy: None,
                    pending: vec![],
                    ended_so_far: vec![],
                    warnings: vec![],
                }),
                cx,
            );
        });
        root.update(cx, |_, cx| cx.notify());
        let cancel = cx.debug_bounds("confirm-cancel").expect("the dialog's button is drawn");
        let view = root.read_with(cx, |root, cx| root.confirming_view(cx).expect("the dialog"));
        let still = drawn_times(&root, cx);
        let asked = anim::hover_frames::times(view);

        cx.simulate_mouse_move(cancel.center(), None, gpui::Modifiers::none());
        cx.update(|_, _| {});
        // The frames asked for, drawn 60 a second until the colors are where they go and on.
        for _ in 0..12 {
            cx.executor().advance_clock(std::time::Duration::from_secs(1) / 60);
            cx.update(|_, cx| cx.notify(view));
        }
        let frames = anim::hover_frames::times(view) - asked;
        assert!((1..=10).contains(&frames), "{frames} frames");
        assert_eq!(
            drawn_times(&root, cx),
            still,
            "neither the window's state nor the conversation is drawn again"
        );
    }

    /// The ids of the parts the window's state and the tabs laid out to move over them, and those of the tabs' popover.
    fn moving(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Vec<String>, Vec<String>) {
        root.read_with(cx, |root, cx| {
            let ids = |layer: &Entity<Layer>| layer.read(cx).laid_out_ids();
            let parts = &root.parts;
            (
                [ids(&parts.over_root), ids(&parts.over_tabs)].concat(),
                ids(&parts.over_tabs_popover),
            )
        })
    }

    /// The ids of the parts the sidebar laid out to move over its layer.
    fn moving_over_the_sidebar(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
        root.read_with(cx, |root, cx| root.parts.over_sidebar.read(cx).laid_out_ids())
    }

    /// The ids of the parts the message box laid out to move over it, and under it.
    fn moving_in_the_box(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Vec<String>, Vec<String>) {
        root.read_with(cx, |root, cx| {
            (
                root.parts.over_composer.read(cx).laid_out_ids(),
                root.parts.beneath_composer.read(cx).laid_out_ids(),
            )
        })
    }

    fn set_session(root: &Entity<Root>, cx: &mut VisualTestContext, session: Value) {
        root.update(cx, |root, cx| {
            serving(root, session);
            cx.notify();
        });
    }

    #[test]
    fn a_row_dragged_pings_where_it_is_drawn_as_it_is_drawn_after_the_layer_of_the_window_s_state() {
        use gasho_gpui::worktree::{self, grouping::Grouping};
        use gpui::{Modifiers, MouseButton};

        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, working());
            root.sidebar_view.as_mut(cx).grouping = Grouping::Flat;
        });
        let key = worktree::key("m1", "/repo");
        let ping = format!("sidebar-ping-{key}");
        let laid_over = |cx: &mut VisualTestContext| moving_over_the_sidebar(&root, cx).contains(&ping);
        assert!(laid_over(cx));
        let row = cx
            .debug_bounds(format!("sortable-{key}").leak())
            .expect("the row is drawn")
            .center();
        let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
        cx.simulate_mouse_down(row, MouseButton::Left, none);
        cx.simulate_mouse_move(row + point(px(0.), px(8.)), held, none);
        cx.simulate_mouse_move(row + point(px(0.), px(8.)), held, none);
        assert!(root.read_with(cx, |root, cx| root.sidebar_view.read(cx).sort.dragging()));
        assert!(
            !laid_over(cx),
            "the layer, drawn before the row lifted, would not draw its ping"
        );
        cx.simulate_mouse_up(row, MouseButton::Left, none);
        // Settled into its place, it lays it out over the layer again.
        for _ in 0..20 {
            if laid_over(cx) {
                break;
            }
            cx.executor().advance_clock(Duration::from_millis(50));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        assert!(laid_over(cx));
    }

    #[test]
    fn the_message_box_turns_its_ring_over_it_and_pulses_its_glow_under_it_while_its_session_works() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        assert_eq!(moving(&root, cx), (vec![], vec![]));
        assert_eq!(moving_in_the_box(&root, cx), (vec![], vec![]));

        set_session(&root, cx, working());
        let (over, beneath) = moving_in_the_box(&root, cx);
        assert!(over.iter().any(|laid| laid == "send-ring"), "{over:?}");
        assert_eq!(beneath, ["composer-glow-pulse"]);

        set_session(&root, cx, idle());
        assert_eq!(moving_in_the_box(&root, cx), (vec![], vec![]));
    }

    #[test]
    fn a_session_shown_first_at_work_turns_the_ring_and_holds_the_glow_still_as_gasho_web_does() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, working()));
        let (over, beneath) = moving_in_the_box(&root, cx);
        assert!(over.iter().any(|laid| laid == "send-ring"), "{over:?}");
        assert_eq!(beneath, Vec::<String>::new());
    }

    #[test]
    fn the_message_box_of_a_session_gasho_did_not_start_turns_no_ring_and_has_no_glow_as_it_works() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let mut unmanaged = working();
        unmanaged["managed"] = json!(false);
        set_session(&root, cx, unmanaged);
        let (over, beneath) = moving_in_the_box(&root, cx);
        assert!(!over.iter().any(|laid| laid == "send-ring"), "{over:?}");
        assert_eq!(beneath, Vec::<String>::new());
    }

    #[test]
    fn the_work_in_the_background_turns_a_loader_on_its_button_and_pings_over_its_list() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(
                root,
                json!({
                    "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle",
                    "background": [{"id": "b1", "kind": "shell", "title": "npm run dev"}]
                }),
            )
        });
        let (over, _) = moving_in_the_box(&root, cx);
        for id in ["background-spinner", "background-ping"] {
            assert!(over.iter().any(|laid| laid == id), "{id} in {over:?}");
        }
    }

    #[test]
    fn a_session_at_work_pings_over_the_window_s_layer_and_one_at_rest_is_still() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, working()));
        let (over_root, over_popovers) = moving(&root, cx);
        // Its tab and, in Gasho, the header over the conversation, and its row in the sidebar.
        for (id, pings) in [("tab-ping-s1", true), ("header-ping", !cfg!(feature = "canary"))] {
            assert_eq!(over_root.iter().any(|laid| laid == id), pings, "{id} in {over_root:?}");
        }
        let row = format!("sidebar-ping-{}", gasho_gpui::worktree::key("m1", "/repo"));
        let over_sidebar = moving_over_the_sidebar(&root, cx);
        assert!(over_sidebar.contains(&row), "{row} in {over_sidebar:?}");
        assert_eq!(over_popovers, Vec::<String>::new());

        root.update(cx, |root, cx| {
            serving(root, idle());
            cx.notify();
        });
        assert_eq!(moving(&root, cx), (vec![], vec![]));
        assert_eq!(moving_over_the_sidebar(&root, cx), Vec::<String>::new());
    }

    #[test]
    fn the_header_pings_a_session_that_works_or_comes_back_and_not_one_that_waits_is_at_rest_or_unknown() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let session = |status: &str, hibernation: Option<&str>| {
            json!({
                "sessionId": "s1", "cwd": "/repo", "managed": true, "status": status, "hibernation": hibernation
            })
        };
        for (status, hibernation, pings) in [
            // Gasho Canary's header leaves its dot to its tab (4rtofl/Gasho.GPUI#1070).
            ("busy", None, !cfg!(feature = "canary")),
            // Its tab and its row in the sidebar say so (4rtofl/Gasho.Epic#1751).
            ("waiting", None, false),
            ("idle", Some("resuming"), true),
            ("idle", None, false),
            ("unknown", None, false),
        ] {
            root.update(cx, |root, cx| {
                serving(root, session(status, hibernation));
                cx.notify();
            });
            let (over_root, _) = moving(&root, cx);
            assert_eq!(
                over_root.iter().any(|laid| laid == "header-ping"),
                pings,
                "{status} {hibernation:?}: {over_root:?}"
            );
        }
    }

    #[test]
    fn the_tabs_turn_a_loader_for_the_work_in_the_background_the_tab_closing_and_the_tab_opening() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(
                root,
                json!({
                    "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle",
                    "background": [{"id": "b1", "kind": "shell"}]
                }),
            );
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.removing.push(super::super::dialogs::Removal {
                request_id: "r1".into(),
                machine: "m1".into(),
                session_id: "s1".into(),
                label: "s1".into(),
                after: Route::Home,
                asked: false,
            });
            live.tab_launch = Some(super::super::TabLaunch {
                request_id: "r2".into(),
                launch: Launch::at("m1", "/repo"),
                page: live.route.clone(),
                title: "repo".into(),
                handed: false,
            });
        });
        let (over_root, _) = moving(&root, cx);
        for id in ["tab-background-s1", "tab-removing-s1", "tabs-launching"] {
            assert!(over_root.iter().any(|laid| laid == id), "{id} in {over_root:?}");
        }
    }

    #[test]
    fn a_spinner_in_a_popover_turns_over_the_popovers_layer() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            root.popover = Some(Popover::History);
            root.detail_mut().expect("the session is open").history.reading = Some("r1".into());
        });
        assert_eq!(moving(&root, cx), (vec![], vec!["history-reading".to_owned()]));
        let over_popovers = root.read_with(cx, |root, _| root.parts.over_tabs_popover.clone());
        assert_eq!(
            drew(&over_popovers, cx),
            1,
            "drawn in the frame the popover is drawn in"
        );
    }

    #[test]
    fn the_past_conversation_being_resumed_turns_a_loader_on_its_row_over_the_popovers_layer() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            root.popover = Some(Popover::History);
            let history = &mut root.detail_mut().expect("the session is open").history;
            history.list = Some(
                ["c1", "c2", "c3"]
                    .map(|id| PastConversation {
                        session_id: id.into(),
                        agent: None,
                        title: Some(format!("{id} の会話")),
                        cwd: "/repo".into(),
                        last_activity_at: 0.,
                    })
                    .into(),
            );
            history.resuming = Some(("r1".into(), "c2".into()));
        });
        assert_eq!(moving(&root, cx), (vec![], vec!["history-resuming-c2".to_owned()]));
        let over_popovers = root.read_with(cx, |root, _| root.parts.over_tabs_popover.clone());
        assert_eq!(
            drew(&over_popovers, cx),
            1,
            "drawn in the frame the popover is drawn in"
        );

        change(&root, cx, |root| {
            root.detail_mut().expect("the session is open").history.resuming = None;
        });
        assert_eq!(moving(&root, cx), (vec![], vec![]), "resumed, nothing moves");
    }

    // gasho-web's list of past conversations (`max-h-96 overflow-y-auto`), with its scrollbar: its rows give up the
    // bar's 6px while they overflow it, and only then.
    #[test]
    fn the_past_conversations_give_up_the_scrollbar_s_room_only_while_they_overflow() {
        let listing = |count: usize| {
            move |root: &mut Root| {
                root.detail_mut().expect("the session is open").history.list = Some(
                    (0..count)
                        .map(|i| PastConversation {
                            session_id: format!("c{i}"),
                            agent: None,
                            title: Some(format!("c{i} の会話")),
                            cwd: "/repo".into(),
                            last_activity_at: 0.,
                        })
                        .collect(),
                );
            }
        };
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            root.popover = Some(Popover::History);
            listing(30)(root);
        });
        // Drawn once more, as it settles once it finds whether it overflows.
        let room = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            for _ in 0..2 {
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            let list = cx.debug_bounds("history-list").expect("the list is drawn");
            let row = cx.debug_bounds("history-c0").expect("its first row is drawn");
            (list.size.height, list.size.width - row.size.width)
        };
        assert_eq!(room(&root, cx), (px(384.), px(6.)));

        change(&root, cx, listing(3));
        let (height, given_up) = room(&root, cx);
        assert!(height < px(384.), "{height:?}");
        assert_eq!(given_up, px(0.));
    }

    /// The home of a window serving `session`, with m1's memory `used` of 100.
    fn home(app: &mut TestAppContext, session: Value, used: f64) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window(app, 1400., |root| {
            serving(root, session);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines
                .memory
                .insert("m1".into(), MachineMemory { total: 100., used });
            live.route = Route::Home;
            live.detail = None;
        });
        cx.simulate_resize(size(px(1400.), px(3000.)));
        (root, cx)
    }

    #[test]
    fn the_home_pings_a_session_at_work_over_the_screen_s_layer() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, working(), 20.);
        let over_screen = root.read_with(cx, |root, cx| root.parts.over_screen.read(cx).laid_out_ids());
        assert!(
            over_screen.iter().any(|laid| laid == "home-ping-m1-s1"),
            "{over_screen:?}"
        );

        root.update(cx, |root, cx| {
            serving(root, idle());
            cx.notify();
        });
        let over_screen = root.read_with(cx, |root, cx| root.parts.over_screen.read(cx).laid_out_ids());
        assert!(
            !over_screen.iter().any(|laid| laid == "home-ping-m1-s1"),
            "{over_screen:?}"
        );
    }

    #[test]
    fn a_memory_meter_moves_to_its_new_share_over_500ms() {
        let mut app = TestAppContext::single();
        let (root, cx) = home(&mut app, idle(), 20.);
        let fill = |cx: &mut VisualTestContext| cx.debug_bounds("memory-m1").expect("the meter is drawn").size.width;
        let at_20 = fill(cx);

        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines
                .memory
                .insert("m1".into(), MachineMemory { total: 100., used: 80. });
            cx.notify();
        });
        // Drawn at once, it sets off from where it was.
        let set_off = fill(cx);
        assert_eq!(set_off, at_20, "it sets off from where it was");

        cx.executor().advance_clock(Duration::from_millis(100));
        root.update(cx, |_, cx| cx.notify());
        let on_its_way = fill(cx);
        assert!(
            on_its_way > set_off && on_its_way < at_20 * 4. - px(1.),
            "{on_its_way:?} after 100ms"
        );

        cx.executor().advance_clock(Duration::from_millis(400));
        root.update(cx, |_, cx| cx.notify());
        // Four times as wide, but for the half pixels the widths are rounded to.
        let at_80 = fill(cx);
        assert!(
            (at_80 - at_20 * 4.).abs() <= px(1.),
            "at 80%: {at_80:?} against {at_20:?} at 20%"
        );
    }

    #[test]
    #[ignore = "run in release mode with --nocapture for timings"]
    fn profile_sidebar() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            let sessions = &mut live(root).machines.list[0].sessions;
            for i in 2..=500 {
                let mut s = sessions[0].clone();
                s.session_id = format!("s{i}");
                s.cwd = format!("/worktrees/{i}");
                sessions.push(s);
            }
        });
        let mut times = Vec::new();
        for _ in 0..15 {
            let start = std::time::Instant::now();
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            times.push(start.elapsed().as_micros());
        }
        times.sort();
        eprintln!("sidebar median {} µs, draws {:?}", times[7], drawn_times(&root, cx));
    }

    #[test]
    #[ignore = "run in release mode with --nocapture for timings"]
    fn profile_palette_navigation() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, idle());
            let sessions = &mut live(root).machines.list[0].sessions;
            for i in 2..=1000 {
                let mut s = sessions[0].clone();
                s.session_id = format!("s{i}");
                s.name = Some(format!("作業 {i}"));
                sessions.push(s);
            }
            live(root).route = super::super::Route::Home;
            root.overlay.as_mut(cx).open_palette();
        });
        root.update(cx, |root, cx| root.set_value(PALETTE, "セッション", cx));
        let mut times = Vec::new();
        for _ in 0..15 {
            let start = std::time::Instant::now();
            root.update(cx, |root, cx| root.step_palette(Key::Down, cx));
            cx.run_until_parked();
            times.push(start.elapsed().as_micros());
        }
        times.sort();
        eprintln!(
            "palette step median {} µs, draws {:?}",
            times[7],
            drawn_times(&root, cx)
        );
    }

    #[test]
    fn the_palette_measures_only_nearby_rows_and_follows_the_selection_across_both_ends() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, working());
            let sessions = &mut live(root).machines.list[0].sessions;
            for i in 2..=200 {
                let mut s = sessions[0].clone();
                s.session_id = format!("s{i}");
                sessions.push(s);
            }
            root.overlay.as_mut(cx).open_palette();
        });
        root.update(cx, |root, cx| root.set_value(PALETTE, "セッション", cx));
        let scroll = root.read_with(cx, |root, cx| root.overlay.read(cx).palette_scroll.clone());
        let last = scroll.item_count() - 1;
        assert!(last >= 199);
        assert!(scroll.bounds_for_item(0).is_some());
        assert!(scroll.bounds_for_item(last).is_none());
        root.update(cx, |root, cx| root.step_palette(Key::Up, cx));
        assert!(
            scroll.bounds_for_item(last).is_some(),
            "active={:?} top={:?} bounds={:?}",
            root.read_with(cx, |r, cx| r.overlay.read(cx).palette.clone()),
            scroll.logical_scroll_top(),
            scroll.viewport_bounds()
        );
        assert!(scroll.bounds_for_item(0).is_none());
        root.update(cx, |root, cx| root.step_palette(Key::Down, cx));
        assert!(scroll.bounds_for_item(0).is_some());
        root.update(cx, |root, cx| root.set_value(PALETTE, "no-match", cx));
        assert_eq!(
            root.read_with(cx, |root, cx| root.overlay.read(cx).palette_scroll.item_count()),
            0
        );
    }

    // gasho-web's `title` of a row's second line, which is cut at the palette's width.
    #[test]
    fn a_row_of_the_palette_tells_its_second_line_in_full_under_the_pointer() {
        let folder = format!("/home/me/{}", "とても長い名前のフォルダー".repeat(6));
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            let mut session = idle();
            session["cwd"] = json!(folder);
            session["name"] = json!("会話の名前");
            serving(root, session);
            root.overlay.as_mut(cx).open_palette();
        });
        root.update(cx, |root, cx| root.set_value(PALETTE, "会話の名前", cx));
        cx.run_until_parked();
        let shown = cx.debug_bounds("palette-row-0").expect("the session's row");
        let (said, _) = super::super::tooltip::said_over(cx, "palette-note-0").expect("its second line in full");
        assert!(said.contains(gasho_gpui::worktree::basename(&folder)), "{said}");
        let note = cx.debug_bounds("palette-note-0").expect("drawn");
        assert!(note.right() <= shown.right(), "cut in the row: {note:?} in {shown:?}");
    }

    #[test]
    fn the_palette_s_rows_fill_its_width_inside_the_padding() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, idle());
            root.overlay.as_mut(cx).open_palette();
        });
        let view = root.read_with(cx, |root, cx| root.overlay.read(cx).palette_scroll.viewport_bounds());
        // The first is under its group's heading, the second is not.
        for row in ["palette-row-0", "palette-row-1"] {
            let row = cx.debug_bounds(row).expect("drawn");
            assert_eq!(row.left(), view.left() + px(6.));
            assert_eq!(row.right(), view.right() - px(6.));
        }
    }

    /// The palette's row `row` and its highlight, as the window is drawn again now.
    fn palette_now(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        row: &'static str,
    ) -> (Bounds<Pixels>, Bounds<Pixels>) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let row = cx.debug_bounds(row).expect("drawn");
        (row, cx.debug_bounds("spotlight-search-highlight").expect("painted"))
    }

    // gasho-web's palette: `w-[min(36rem,calc(100vw-2rem))]`, `top-[3rem] sm:top-24`.
    #[test]
    fn the_palette_is_36rem_wide_or_the_window_but_2rem_and_6rem_down_or_3rem_in_a_window_narrower_than_sm() {
        for (width, palette, top) in [(1400., 576., 96.), (600., 568., 48.)] {
            let mut app = TestAppContext::single();
            let (_, cx) = window_with(&mut app, width, |root, cx| {
                serving(root, idle());
                root.overlay.as_mut(cx).open_palette();
            });
            cx.run_until_parked();
            let frame = cx.debug_bounds("palette-frame").expect("drawn");
            assert_eq!(
                (frame.size.width, frame.top()),
                (px(palette), px(top)),
                "{width}px wide"
            );
        }
    }

    // gasho-web's palette: 「esc」 by the search box is Radix's `Dialog.Close`.
    #[test]
    fn the_palette_closes_as_its_esc_is_pressed() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, idle());
            root.overlay.as_mut(cx).open_palette();
        });
        cx.run_until_parked();
        let esc = cx.debug_bounds("spotlight-search-close").expect("drawn");
        cx.simulate_click(esc.center(), gpui::Modifiers::none());
        assert!(!root.read_with(cx, |root, cx| root.palette_open(cx)));
    }

    // gasho-web's palette: one highlight, `inset-x-1.5` in the list, under the row picked; it glides to the next by
    // framer-motion's spring 520/40/0.6, there at once where the OS asks for less motion.
    #[test]
    fn the_palette_s_highlight_glides_to_the_row_picked_or_is_there_at_once_with_less_motion() {
        for reduce in [false, true] {
            let mut app = TestAppContext::single();
            app.update(|cx| anim::set_motion_reduced(cx, reduce));
            let (root, cx) = window_with(&mut app, 1400., |root, cx| {
                serving(root, idle());
                root.overlay.as_mut(cx).open_palette();
            });
            let (first, highlight) = palette_now(&root, cx, "palette-row-0");
            assert_eq!(highlight, first, "under the row picked as it opens");

            root.update(cx, |root, cx| root.step_palette(Key::Down, cx));
            let (second, highlight) = palette_now(&root, cx, "palette-row-1");
            assert_ne!(
                first.size.height, second.size.height,
                "the second says why it cannot be used now"
            );
            if reduce {
                assert_eq!(highlight, second, "there at once");
                continue;
            }
            assert_eq!(highlight, first, "setting off");
            cx.executor().advance_clock(Duration::from_millis(40));
            let (_, highlight) = palette_now(&root, cx, "palette-row-1");
            assert!(
                first.top() < highlight.top() && highlight.top() < second.top(),
                "{highlight:?}"
            );
            assert!(first.size.height < highlight.size.height && highlight.size.height < second.size.height);
            cx.executor()
                .advance_clock(gasho_gpui::motion::Spring::GLIDE.set_off(0., 1., 0.).duration());
            assert_eq!(palette_now(&root, cx, "palette-row-1").1, second);
        }
    }

    // gasho-web's palette list scrolls with `::-webkit-scrollbar`'s 6px thumb, and gives up its room only while it
    // overflows: its rows and their highlight are 6px narrower then.
    #[test]
    fn the_palette_s_list_gives_up_the_bar_s_6px_to_its_thumb_only_while_it_overflows() {
        // All that can be done, the pages, s1's worktree and s1 go past the list's 26rem; those "repo" finds do not.
        for (query, overflows) in [("", true), ("repo", false)] {
            let mut app = TestAppContext::single();
            let (root, cx) = window_with(&mut app, 1400., |root, cx| {
                serving(root, idle());
                root.overlay.as_mut(cx).open_palette();
            });
            root.update(cx, |root, cx| root.set_value(PALETTE, query, cx));
            // Drawn once more, as it finds whether it overflows.
            palette_now(&root, cx, "palette-row-0");
            let (row, highlight) = palette_now(&root, cx, "palette-row-0");
            let frame = cx.debug_bounds("palette-frame").expect("drawn");
            // Inside the border, `p-1.5` on each side, and the bar's room.
            let gutter = if overflows { 6. } else { 0. };
            assert_eq!(row.size.width, frame.size.width - px(2. + 12. + gutter), "{query:?}");
            assert_eq!(highlight.size.width, row.size.width);
            let thumbs = super::super::scrollbar::painted_thumbs();
            if overflows {
                let [thumb] = thumbs[..] else {
                    panic!("one thumb, not {thumbs:?}")
                };
                assert_eq!((thumb.right(), thumb.size.width), (frame.right() - px(1.), px(6.)));
            } else {
                assert_eq!(thumbs, []);
            }
        }
    }

    // gasho-web's palette scrolls as little as brings the row ↑↓ go to into view, 4px from the list's edge.
    #[test]
    fn the_palette_scrolls_the_row_picked_into_view_4px_from_the_list_s_edge() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, idle());
            let sessions = &mut live(root).machines.list[0].sessions;
            for i in 2..=40 {
                let mut s = sessions[0].clone();
                s.session_id = format!("s{i}");
                sessions.push(s);
            }
            root.overlay.as_mut(cx).open_palette();
        });
        let view = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| root.overlay.read(cx).palette_scroll.viewport_bounds())
        };
        for _ in 0..20 {
            root.update(cx, |root, cx| root.step_palette(Key::Down, cx));
        }
        let (row, _) = palette_now(&root, cx, "palette-row-20");
        assert_eq!(row.bottom(), view(&root, cx).bottom() - px(4.));
        for _ in 0..20 {
            root.update(cx, |root, cx| root.step_palette(Key::Up, cx));
        }
        let (row, _) = palette_now(&root, cx, "palette-row-0");
        assert_eq!(row.top(), view(&root, cx).top() + px(4.));
    }

    /// The ids of the parts the palette, open on what "repo" finds (s1's worktree, then s1), laid out over its layer.
    fn palette_found(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Entity<Layer>, Vec<String>) {
        // Their rows first, where the list shows them without being scrolled to.
        root.update(cx, |root, cx| root.set_value(PALETTE, "repo", cx));
        let over_palette = root.read_with(cx, |root, _| root.parts.over_palette.clone());
        let laid_out = over_palette.read_with(cx, |layer, _| layer.laid_out_ids());
        (over_palette, laid_out)
    }

    /// The ids the palette names the dots of s1's worktree and of s1 by.
    fn palette_dots() -> [String; 2] {
        [
            format!("palette-ping-worktree-{}", gasho_gpui::worktree::key("m1", "/repo")),
            "palette-ping-session-m1-s1".to_owned(),
        ]
    }

    #[test]
    fn a_worktree_and_a_session_at_work_ping_in_the_palette_over_its_layer_deferred_after_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, working());
            root.overlay.as_mut(cx).open_palette();
        });
        let (over_palette, laid_out) = palette_found(&root, cx);
        assert_eq!(laid_out, palette_dots());
        // The palette is deferred: its layer is deferred after it, to read where it laid it out.
        assert_eq!(drew(&over_palette, cx), 2, "drawn in the frame the palette is drawn in");
        a_frame_draws_only(&over_palette, root.entity_id(), &root, cx);

        change(&root, cx, |root| serving(root, idle()));
        let laid_out = over_palette.read_with(cx, |layer, _| layer.laid_out_ids());
        assert_eq!(laid_out, Vec::<String>::new(), "at rest, they are still");
    }

    /// A notification of s1 on m1, not read yet.
    fn not_read() -> gasho_gpui::state::GashoNotification {
        serde_json::from_value(json!({"id": "n1", "machine": "m1", "sessionId": "s1", "kind": "done", "title": "n1"}))
            .unwrap()
    }

    #[test]
    fn a_bell_shakes_in_the_palette_over_its_layer_in_place_of_the_dots_of_what_has_a_notification_not_read() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, working());
            live(root).machines.notifications = vec![not_read()];
            root.overlay.as_mut(cx).open_palette();
        });
        let (over_palette, laid_out) = palette_found(&root, cx);
        assert_eq!(laid_out, palette_dots().map(|dot| format!("{dot}-bell")));
        assert_eq!(drew(&over_palette, cx), 2, "drawn in the frame the palette is drawn in");
        a_frame_draws_only(&over_palette, root.entity_id(), &root, cx);
    }

    #[test]
    fn the_palette_left_open_shows_a_bell_as_a_notification_comes_and_a_dot_again_once_it_is_read() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, 1400., |root, cx| {
            serving(root, working());
            live(root).machines.notifications = vec![not_read()];
            root.overlay.as_mut(cx).open_palette();
        });
        let (over_palette, laid_out) = palette_found(&root, cx);
        let bells = palette_dots().map(|dot| format!("{dot}-bell"));
        assert_eq!(laid_out, bells);
        let laid_out = |cx: &mut VisualTestContext| over_palette.read_with(cx, |layer, _| layer.laid_out_ids());

        // The sessions stay as they are: only the notifications change.
        change(&root, cx, |root| live(root).machines.notifications[0].read = true);
        assert_eq!(laid_out(cx), palette_dots(), "read");
        change(&root, cx, |root| {
            let come = gasho_gpui::state::GashoNotification {
                id: "n2".into(),
                ..not_read()
            };
            live(root).machines.notifications.push(come);
        });
        assert_eq!(laid_out(cx), bells, "another come");
    }

    #[test]
    fn a_bell_shakes_over_the_window_s_layer_in_place_of_the_dot_of_a_tab_and_a_row_with_a_notification_not_read() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, working());
            live(root).machines.notifications = vec![not_read()];
        });
        let dots = [
            format!("sidebar-ping-{}", gasho_gpui::worktree::key("m1", "/repo")),
            "tab-ping-s1".to_owned(),
        ];
        let laid = [moving(&root, cx).0, moving_over_the_sidebar(&root, cx)].concat();
        for dot in &dots {
            let bell = format!("{dot}-bell");
            assert!(laid.contains(&bell), "{bell} in {laid:?}");
            assert!(!laid.contains(dot), "{dot} in {laid:?}: the bell is in its place");
        }
        let id = root.entity_id();
        let (header, tab, row) = root.read_with(cx, |root, _| {
            let parts = &root.parts;
            (
                (parts.over_root.clone(), id),
                (parts.over_tabs.clone(), root.tabs_view.entity_id()),
                (parts.over_sidebar.clone(), root.sidebar_view.entity_id()),
            )
        });
        for (layer, under) in [header, tab, row] {
            a_frame_draws_only(&layer, under, &root, cx);
        }

        change(&root, cx, |root| live(root).machines.notifications[0].read = true);
        let laid = [moving(&root, cx).0, moving_over_the_sidebar(&root, cx)].concat();
        for dot in &dots {
            assert!(laid.contains(dot), "{dot} in {laid:?}");
        }
        assert!(!laid.iter().any(|id| id.ends_with("-bell")), "{laid:?}");
    }

    #[test]
    fn the_sessions_a_dialog_ends_ping_over_the_dialogs_layer_while_they_work() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let session = |id: &str, status: &str, managed: bool| {
            json!({
                "sessionId": id, "cwd": "/repo-wt", "managed": managed, "status": status, "pid": 100,
                "worktree": {"path": "/repo-wt", "repo": "/repo", "branch": "feat"}
            })
        };
        change(&root, cx, |root| {
            live(root).machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "canRemoveWorktree": true, "canEnd": true,
                    "sessions": [
                        session("w1", "busy", true),
                        session("w2", "idle", true),
                        session("o1", "waiting", false),
                        session("o2", "idle", false),
                    ]
                }))
                .unwrap(),
            ]
            .into();
        });
        let over_modals = root.read_with(cx, |root, _| root.parts.over_modals.clone());
        let laid_out = |cx: &mut VisualTestContext| over_modals.read_with(cx, |layer, _| layer.laid_out_ids());

        root.update(cx, |root, cx| {
            root.open_worktree_remove(&gasho_gpui::worktree::key("m1", "/repo-wt"), cx);
        });
        assert_eq!(laid_out(cx), ["worktree-remove-ping-w1", "worktree-remove-ping-o1"]);
        assert_eq!(drew(&over_modals, cx), 2, "drawn in the frame the dialog is drawn in");

        root.update(cx, |root, cx| live(root).drop_dialog(cx));
        root.update(cx, |root, cx| root.ask_end_outside("m1", "/repo-wt", cx));
        assert_eq!(laid_out(cx), ["end-outside-ping-o1"]);
        assert_eq!(drew(&over_modals, cx), 1, "drawn in the frame the dialog is drawn in");
    }

    #[test]
    fn an_input_being_taken_back_turns_a_loader_in_its_button_over_the_message_box() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            let live = live(root);
            // The inputs sent show over the message box with the pages of the conversation.
            live.detail
                .as_mut()
                .expect("the session is open")
                .transcript_mut()
                .turns = Some(vec![
                serde_json::from_value(json!({"index": 0, "uuid": "e0", "prompt": "最初"})).unwrap(),
            ]);
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "canCancelInput": true,
                    "sessions": [{
                        "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle",
                        "queuedInputs": [
                            {"id": "q1", "text": "テストも足して", "next": true},
                            {"id": "q2", "text": "/model opus", "next": true}
                        ]
                    }]
                }))
                .unwrap(),
            ]
            .into();
        });
        assert_eq!(moving_in_the_box(&root, cx), (vec![], vec![]));
        let cancelling = |root: &mut Root, input: Option<&str>| {
            root.detail_mut().expect("the session is open").cancelling = input.map(|id| ("r1".into(), id.into()));
        };

        change(&root, cx, |root| cancelling(root, Some("q2")));
        assert_eq!(
            moving_in_the_box(&root, cx),
            (vec!["cancel-input-spinner".to_owned()], vec![])
        );

        change(&root, cx, |root| cancelling(root, None));
        assert_eq!(
            moving_in_the_box(&root, cx),
            (vec![], vec![]),
            "taken back, nothing moves"
        );
    }

    #[test]
    fn each_second_of_the_work_going_on_draws_what_it_says_and_not_the_window_s_state() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, working()));
        let working = root.read_with(cx, |root, _| root.parts.working.entity_id());
        let still = drawn_times(&root, cx);

        for second in 1..=3 {
            let before = drawn::times(working);
            cx.executor().advance_clock(Duration::from_secs(1));
            cx.run_until_parked();
            assert_eq!(drawn::times(working), before + 1, "second {second}");
            assert_eq!(drawn_times(&root, cx), still, "second {second}");
        }
    }

    #[test]
    fn the_window_s_state_drawn_again_leaves_the_conversation_as_it_was_drawn() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let (window_state, conversation) = drawn_times(&root, cx);

        root.update(cx, |_, cx| cx.notify());
        assert_eq!(drawn_times(&root, cx), (window_state + 1, conversation));

        cx.update(|window, cx| window.focus(&root.read(cx).focus(INPUT, cx), cx));
        // GPUI refreshes the window once when switching from mouse to keyboard input.
        cx.simulate_keystrokes("left");
        let (_, conversation) = drawn_times(&root, cx);
        cx.simulate_input("abc");
        assert_eq!(
            root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned()),
            "abc"
        );
        assert_eq!(drawn_times(&root, cx).1, conversation, "typed in the message box");

        let said = hub_event(json!({
            "type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": "はい"}]}]
        }));
        root.update(cx, |root, cx| root.ws_event(said, cx));
        assert_eq!(drawn_times(&root, cx).1, conversation + 1, "said in the conversation");
    }

    /// A reply of a paragraph, a heading, a list, a table, a code block and a paragraph.
    const BLOCKS: &str = "前の段落。\n\n## 見出し\n\n- 一つめ\n- 二つめ\n\n| 名前 | 値 |\n| --- | --- |\n| a | `b` |\n\n```rust\nfn main() {}\n```\n\n後の段落。";

    #[test]
    fn a_drag_picks_a_reply_across_its_blocks_drawing_it_over_the_conversation_and_ctrl_c_copies_it_as_chromium_does() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let said = hub_event(json!({
            "type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": BLOCKS}]}]
        }));
        root.update(cx, |root, cx| root.ws_event(said, cx));
        cx.run_until_parked();
        let picks = root.read_with(cx, |root, _| root.detail_ref().unwrap().text_picks.clone());
        let picked = root.read_with(cx, |root, _| root.parts.picked.entity_id());
        let place = |text: &str, at: usize| picks.place_in(text, at).expect("the paragraph is drawn");
        // Over the reply first, which may show what it shows under the pointer.
        cx.simulate_mouse_move(place("前の段落。", 0), None, gpui::Modifiers::none());
        let (from, to) = (place("前の段落。", 0), place("後の段落。", "後の段落。".len()));

        cx.simulate_mouse_down(from, MouseButton::Left, gpui::Modifiers::none());
        cx.simulate_mouse_move(to, Some(MouseButton::Left), gpui::Modifiers::none());
        // On along the last paragraph, over which what is shown under the pointer stays (GPUI draws the window again
        // as the button goes down or up over what can be clicked).
        let along = place("後の段落。", "後の".len());
        for at in [along, to] {
            let (_, conversation) = drawn_times(&root, cx);
            let layer = drawn::times(picked);
            cx.simulate_mouse_move(at, Some(MouseButton::Left), gpui::Modifiers::none());
            assert_eq!(
                drawn_times(&root, cx).1,
                conversation,
                "the conversation is not drawn again"
            );
            assert!(drawn::times(picked) > layer, "what is picked is drawn over it");
        }
        cx.simulate_mouse_up(to, MouseButton::Left, gpui::Modifiers::none());
        let grounds = conversation_pick::PAINTED.take();
        assert!(grounds.len() >= 11, "a ground for each piece picked: {grounds:?}");
        assert!(grounds.iter().all(|ground| ground.size.height > px(0.)));

        let copied = "前の段落。\n\n見出し\n一つめ\n二つめ\n名前\t値\na\tb\nrust\n\nコピー\nfn main() {}\n後の段落。";
        assert_eq!(picks.text().as_deref(), Some(copied));
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some(copied)
        );

        // A click picks nothing; a press out of the conversation lets go of what was picked.
        cx.simulate_mouse_down(to, MouseButton::Left, gpui::Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, gpui::Modifiers::none());
        assert_eq!(picks.text(), None);
        cx.simulate_mouse_down(from, MouseButton::Left, gpui::Modifiers::none());
        cx.simulate_mouse_move(to, Some(MouseButton::Left), gpui::Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, gpui::Modifiers::none());
        assert!(picks.text().is_some());
        cx.simulate_mouse_down(point(px(4.), px(4.)), MouseButton::Left, gpui::Modifiers::none());
        assert_eq!(picks.text(), None);
    }

    /// A press of `clicks` clicks at `at`.
    fn click(cx: &mut VisualTestContext, at: Point<Pixels>, clicks: usize) {
        cx.simulate_event(gpui::MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: gpui::Modifiers::none(),
            click_count: clicks,
            first_mouse: false,
        });
    }

    #[test]
    fn a_double_click_picks_a_word_a_triple_click_a_paragraph_and_a_drag_from_it_goes_on_by_paragraphs() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let said = hub_event(json!({
            "type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": BLOCKS}]}]
        }));
        root.update(cx, |root, cx| root.ws_event(said, cx));
        cx.run_until_parked();
        let picks = root.read_with(cx, |root, _| root.detail_ref().unwrap().text_picks.clone());
        let place = |text: &str, at: usize| picks.place_in(text, at).expect("the paragraph is drawn");
        let at = place("前の段落。", "前の".len());

        click(cx, at, 1);
        cx.simulate_mouse_up(at, MouseButton::Left, gpui::Modifiers::none());
        click(cx, at, 2);
        cx.simulate_mouse_up(at, MouseButton::Left, gpui::Modifiers::none());
        assert_eq!(picks.text().as_deref(), Some("段落"));

        click(cx, at, 3);
        assert_eq!(picks.text().as_deref(), Some("前の段落。\n\n"));
        let heading = place("見出し", 0);
        cx.simulate_mouse_move(heading, Some(MouseButton::Left), gpui::Modifiers::none());
        cx.simulate_mouse_up(heading, MouseButton::Left, gpui::Modifiers::none());
        let copied = "前の段落。\n\n見出し\n";
        assert_eq!(picks.text().as_deref(), Some(copied));
        cx.simulate_keystrokes("ctrl-c");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some(copied)
        );
    }

    #[test]
    fn a_drag_above_the_conversation_scrolls_it_up_at_each_frame_until_the_button_is_let_go() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let reply: Vec<String> = (0..80).map(|i| format!("段落 {i}。")).collect();
        let said = hub_event(json!({
            "type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [{"uuid": "a", "role": "assistant", "blocks": [{"type": "text", "text": reply.join("\n\n")}]}]
        }));
        root.update(cx, |root, cx| root.ws_event(said, cx));
        cx.run_until_parked();
        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").scroll_to_bottom();
            root.redraw_conversation(cx);
        });
        cx.run_until_parked();
        let (picks, scroll) = root.read_with(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            (detail.text_picks.clone(), detail.scroll.clone())
        });
        let conversation = root.read_with(cx, |root, _| root.conversation_shown());
        let from = picks.place_in("段落 79。", 0).expect("the last paragraph is drawn");

        cx.simulate_mouse_down(from, MouseButton::Left, gpui::Modifiers::none());
        let (top, bottom) = (scroll.bounds().top(), scroll.bounds().bottom());
        let above = point(from.x, top - px(30.));
        let step = conversation_pick::autoscroll_step(top, bottom, above.y);
        assert!(step < px(0.), "up");
        let (at, frames) = (scroll.offset().y, conversation_pick::AUTOSCROLLED.get());
        cx.simulate_mouse_move(above, Some(MouseButton::Left), gpui::Modifiers::none());
        assert_eq!(scroll.offset().y, at - step);
        assert_eq!(
            conversation_pick::AUTOSCROLLED.get(),
            frames + 1,
            "asks for the next frame"
        );
        let picked = picks.text().expect("picked up to the top").len();

        // The next frame it asked for, as it tells the view it is drawn in: on up, and the pick on to what is shown.
        cx.update(|_, cx| cx.notify(conversation));
        assert_eq!(scroll.offset().y, at - step - step);
        assert!(picks.text().expect("picked").len() > picked);

        cx.simulate_mouse_up(above, MouseButton::Left, gpui::Modifiers::none());
        let frames = conversation_pick::AUTOSCROLLED.get();
        cx.update(|_, cx| cx.notify(conversation));
        assert_eq!(scroll.offset().y, at - step - step);
        assert_eq!(conversation_pick::AUTOSCROLLED.get(), frames, "no frame asked for");
    }

    #[test]
    fn the_conversation_is_drawn_where_the_window_lays_it_out() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let sidebar = root.read_with(cx, |root, _| root.sidebar.width);
        let conversation = |cx: &mut VisualTestContext| drawn_bounds(&root, cx);

        let beside_sidebar = conversation(cx);
        assert_eq!(beside_sidebar.left(), px(sidebar));
        assert_eq!(beside_sidebar.right(), px(1400.));

        // Beside the panel, it ends where the panel begins.
        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx)
        });
        let dock = cx.debug_bounds("dock").expect("the panel is drawn");
        assert_eq!(dock.right(), px(1400.));
        assert_eq!(conversation(cx).right(), dock.left());

        // Too narrow for both, the panel lies over it.
        cx.simulate_resize(size(px(900.), px(900.)));
        let dock = cx.debug_bounds("dock").expect("the panel is drawn");
        assert_eq!(dock.right(), px(900.));
        assert_eq!(conversation(cx).right(), px(900.));

        // Narrow, across the window.
        root.update(cx, |root, cx| root.close_panel(cx));
        cx.simulate_resize(size(px(700.), px(900.)));
        let across = conversation(cx);
        assert_eq!((across.left(), across.right()), (px(0.), px(700.)));
    }

    #[test]
    fn keys_reach_the_page_search_in_the_conversation_and_go_on_to_the_window() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            let detail = live.detail.as_mut().unwrap();
            detail.transcript_mut().turns = Some(vec![
                serde_json::from_value(json!({"index": 0, "uuid": "e0", "prompt": "最初"})).unwrap(),
            ]);
            detail.paging.list_open = true;
        });
        cx.update(|window, cx| window.focus(&root.read(cx).focus(PAGE_QUERY, cx), cx));

        cx.simulate_input("abc");
        assert_eq!(
            root.read_with(cx, |root, cx| root.field(PAGE_QUERY, cx).read(cx).text().to_owned()),
            "abc"
        );
        cx.simulate_keystrokes("ctrl-k");
        assert!(
            root.read_with(cx, |root, cx| root.palette_open(cx)),
            "the palette opened"
        );
    }

    #[test]
    fn keys_reach_the_question_form() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(
                root,
                json!({
                    "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "waiting",
                    "permissionRequests": [{"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
                        {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}
                    ]}]
                }),
            )
        });
        root.update(cx, |root, cx| root.sync_forms(cx));
        let field = root.read_with(cx, |root, _| root.form("p1").unwrap().fields[0].clone());
        cx.update(|window, cx| window.focus(&field.read(cx).focus_handle(cx), cx));

        cx.simulate_input("xyz");
        assert_eq!(field.read_with(cx, |field, _| field.text().to_owned()), "xyz");
    }

    /// Whether a turn of the wheel `at` scrolls the conversation.
    fn scrolls(root: &Entity<Root>, at: Point<Pixels>, cx: &mut VisualTestContext) -> bool {
        let offset =
            |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.offset());
        let before = offset(cx);
        cx.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(0.), px(40.))),
            ..Default::default()
        });
        offset(cx) != before
    }

    #[test]
    fn what_lies_over_the_conversation_takes_the_wheel_from_it() {
        type Change = fn(&mut Root, &mut Window, &mut Context<Root>);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let said = hub_event(json!({
            "type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": (0..120)
                .map(|i| json!({"uuid": format!("a{i}"), "role": "assistant", "blocks": [{"type": "text", "text": "はい"}]}))
                .collect::<Vec<_>>()
        }));
        root.update(cx, |root, cx| {
            root.ws_event(said, cx);
            root.detail_mut().unwrap().scroll_to_bottom();
            cx.notify();
        });
        let middle = drawn_bounds(&root, cx).center();
        assert!(scrolls(&root, middle, cx), "nothing lies over it");

        let over: [(&str, Change, Change); 5] = [
            (
                "the accounts",
                |root, _, cx| root.toggle_accounts(cx),
                |root, _, cx| root.close_accounts(cx),
            ),
            (
                "an image",
                |root, _, cx| root.open_viewer(vec!["/repo/a.png".into()], 0, cx),
                |root, _, cx| root.close_viewer(cx),
            ),
            (
                "an attached image",
                |root, _, cx| root.open_attached_image("/repo/b.png".into(), "b.png".into(), cx),
                |root, _, cx| root.close_viewer(cx),
            ),
            (
                "a dialog",
                |root, _, cx| root.open_dialog(Dialog::Repos(Repos::default()), cx),
                |root, _, cx| root.close_modal(cx),
            ),
            (
                "the palette",
                |root, window, cx| root.toggle_palette(window, cx),
                |root, _, cx| root.close_palette(cx),
            ),
        ];
        for (name, open, close) in over {
            cx.update(|window, cx| root.update(cx, |root, cx| open(root, window, cx)));
            assert!(!scrolls(&root, middle, cx), "under {name}");
            cx.update(|window, cx| root.update(cx, |root, cx| close(root, window, cx)));
            assert!(scrolls(&root, middle, cx), "{name} closed");
        }

        // Too narrow for both, the panel lies over its right.
        cx.simulate_resize(size(px(900.), px(900.)));
        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx)
        });
        let dock = cx.debug_bounds("dock").expect("the panel is drawn");
        assert!(
            !scrolls(&root, point(dock.left() + px(20.), dock.center().y), cx),
            "under the panel"
        );
        assert!(
            scrolls(&root, point(dock.left() - px(20.), dock.center().y), cx),
            "beside the panel"
        );

        // Narrow, the sidebar's drawer lies over it.
        root.update(cx, |root, cx| root.close_panel(cx));
        cx.simulate_resize(size(px(700.), px(900.)));
        let middle = drawn_bounds(&root, cx).center();
        root.update(cx, |root, cx| root.open_drawer(cx));
        assert!(!scrolls(&root, middle, cx), "under the drawer");
    }

    /// How many moving parts `layer` drew in the window's last frame.
    fn drew(layer: &Entity<Layer>, cx: &mut VisualTestContext) -> usize {
        layer.read_with(cx, |layer, _| layer.drew())
    }

    /// A frame of `layer`, as the animation of what it draws asks for: it draws them again, and neither the window's
    /// state, nor the conversation, nor `under`, the view they were laid out in.
    fn a_frame_draws_only(
        layer: &Entity<Layer>,
        under: gpui::EntityId,
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
    ) {
        let (shown, still, under_drawn) = (drew(layer, cx), drawn_times(root, cx), drawn::times(under));
        let before = drawn::times(layer.entity_id());
        cx.update(|_, cx| cx.notify(layer.entity_id()));
        assert_eq!(drawn::times(layer.entity_id()), before + 1);
        assert_eq!(drew(layer, cx), shown, "it draws them again where they were laid out");
        assert_eq!(drawn_times(root, cx), still);
        assert_eq!(drawn::times(under), under_drawn);
    }

    fn live(root: &mut Root) -> &mut super::super::Live {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live
    }

    /// Changes `root` as `change` does, and tells it to be drawn again.
    fn change(root: &Entity<Root>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Root)) {
        root.update(cx, |root, cx| {
            change(root);
            cx.notify();
        });
    }

    #[test]
    fn the_arrows_of_a_panel_being_read_turn_over_the_panel() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let (over_dock, over_root, dock) = root.read_with(cx, |root, _| {
            (
                root.parts.over_dock.clone(),
                root.parts.over_root.clone(),
                root.dock.entity_id(),
            )
        });

        type SetLoading = fn(&mut DockView, bool);
        let panels: [(&str, SidePanel, SetLoading); 2] = [
            ("the Git graph", SidePanel::Graph { repo: None }, |dock, loading| {
                dock.graph.loading = loading
            }),
            (
                "the files",
                SidePanel::Folder { path: "/repo".into() },
                |dock, loading| dock.files.loading = loading,
            ),
        ];
        for (name, panel, loading) in panels {
            root.update(cx, |root, cx| {
                root.panel = panel;
                root.dock.update(cx, |dock, _| loading(dock, true));
                cx.notify();
            });
            assert!(cx.debug_bounds("dock").is_some(), "{name}: beside the conversation");
            assert_eq!(drew(&over_dock, cx), 1, "{name}");
            a_frame_draws_only(&over_dock, dock, &root, cx);

            // Narrow, `Root` draws the panel's heading in the top bar: it turns over `Root`, and nothing does over the
            // panel, in the conversation's place.
            cx.simulate_resize(size(px(700.), px(900.)));
            assert_eq!(drew(&over_root, cx), 1, "{name} alone");
            assert_eq!(drew(&over_dock, cx), 0, "{name} alone");
            a_frame_draws_only(&over_root, root.entity_id(), &root, cx);

            root.update(cx, |root, cx| {
                root.dock.update(cx, |dock, _| loading(dock, false));
                cx.notify();
            });
            assert_eq!(drew(&over_root, cx), 0, "{name} read: nothing moves");
            cx.simulate_resize(size(px(1400.), px(900.)));
            assert_eq!(drew(&over_dock, cx), 0, "{name} read: nothing moves");
        }
    }

    // The accounts by agent, Gasho's (Gasho Canary lists them by working server: the trial feature unified-accounts).
    #[cfg(not(feature = "canary"))]
    #[test]
    fn an_account_waiting_for_its_login_turns_over_what_lies_over_the_window() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let (over_overlays, overlays) = root.read_with(cx, |root, _| {
            (root.parts.over_overlays.clone(), root.parts.overlays.entity_id())
        });
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "canManageAccounts": true,
                    "sessions": [idle()],
                    "accounts": {"codex": {
                        "accounts": [{"id": "home", "status": "available", "default": true}],
                        "login": {"loginId": "dev", "url": "https://example.com/device", "needsCode": false}
                    }}
                }))
                .unwrap(),
            ]
            .into();
            let list = live.machines.list.clone();
            root.change_accounts(cx, |accounts| {
                accounts.sync(&list, false);
                accounts.open = true;
            });
            cx.notify();
        });
        assert_eq!(drew(&over_overlays, cx), 1, "「ログインが終わるのを待っています…」");
        a_frame_draws_only(&over_overlays, overlays, &root, cx);

        root.update(cx, |root, cx| root.close_accounts(cx));
        assert_eq!(drew(&over_overlays, cx), 0, "closed, nothing moves");
    }

    #[test]
    fn the_plugins_being_read_turn_their_arrows_over_their_screen() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let (over_screen, screen) =
            root.read_with(cx, |root, _| (root.parts.over_screen.clone(), root.plugins.entity_id()));
        let catalog = |loading| {
            Some(PluginCatalog {
                loading,
                ..PluginCatalog::default()
            })
        };
        change(&root, cx, |root| {
            let live = live(root);
            live.route = Route::Plugins;
            live.machines.catalog = catalog(true);
        });
        assert_eq!(drew(&over_screen, cx), 1, "「再読み込み」");
        a_frame_draws_only(&over_screen, screen, &root, cx);

        change(&root, cx, |root| live(root).machines.catalog = catalog(false));
        assert_eq!(drew(&over_screen, cx), 0, "read, nothing moves");
    }

    #[test]
    fn notification_cards_move_at_each_frame_the_home_asks_for() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.notifications = vec![
                serde_json::from_value(
                    json!({"id": "n1", "machine": "m1", "sessionId": "s1", "at": 0, "kind": "done", "title": "n1"}),
                )
                .unwrap(),
            ];
            live.route = Route::Home;
            live.detail = None;
        });
        let card = |cx: &mut VisualTestContext| cx.debug_bounds("notification-n1").expect("the card is drawn");
        // Come in anew: they move from now on.
        root.update(cx, |_, cx| cx.notify());
        let came = card(cx);
        let drawn = drawn::times(root.entity_id());

        cx.executor().advance_clock(Duration::from_millis(50));
        // The next frame the home asked for, as it tells the view it is drawn in.
        root.update(cx, |_, cx| cx.notify());
        assert_eq!(drawn::times(root.entity_id()), drawn + 1);
        assert_ne!(card(cx), came, "the card moved");
    }

    /// m1 serving s1 in /repo and s2 in /other: two worktrees, s1's open.
    fn two_worktrees(root: &mut Root) {
        live(root).machines.list = vec![
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "sessions": [
                    idle(),
                    {"sessionId": "s2", "cwd": "/other", "managed": true, "status": "idle"}
                ]
            }))
            .unwrap(),
        ]
        .into();
    }

    fn route(root: &Entity<Root>, cx: &mut VisualTestContext) -> Route {
        root.read_with(cx, |root, _| match &root.screen {
            Screen::Connected(live) => live.route.clone(),
            _ => unreachable!("the tests' window is connected"),
        })
    }

    // As gasho-web's `useShortcuts`: the keys pressed in the palette, a dialog or a menu are theirs, not the screen's.
    #[test]
    fn the_keys_pressed_with_the_palette_or_a_dialog_open_are_theirs() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., two_worktrees);
        let palette = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.palette_open(cx));
        let open = route(&root, cx);

        cx.simulate_keystrokes("ctrl-k");
        assert!(palette(cx));
        // One at a time: down then up would come back to the worktree open.
        for key in ["ctrl-alt-down", "ctrl-alt-up"] {
            cx.simulate_keystrokes(key);
            assert_eq!(route(&root, cx), open, "the worktree behind the palette stays ({key})");
        }
        cx.simulate_keystrokes("ctrl-k");
        assert!(!palette(cx), "it closes as it opened");

        root.update(cx, |root, cx| {
            live(root).show_dialog(Dialog::Repos(Repos::default()), cx)
        });
        cx.simulate_keystrokes("ctrl-k");
        assert!(!palette(cx), "not over a dialog");
        for key in ["ctrl-alt-down", "ctrl-alt-up"] {
            cx.simulate_keystrokes(key);
            assert_eq!(route(&root, cx), open, "the worktree behind the dialog stays ({key})");
        }

        // Closed, the keys are the screen's again: one of them goes to the other worktree.
        root.update(cx, |root, cx| live(root).drop_dialog(cx));
        cx.simulate_keystrokes("ctrl-alt-down");
        if route(&root, cx) == open {
            cx.simulate_keystrokes("ctrl-alt-up");
        }
        assert_ne!(route(&root, cx), open);
        cx.simulate_keystrokes("ctrl-k");
        assert!(palette(cx));
    }

    /// Text that sets no line of its own is on lines 1.5 times its size, as under gasho-web's `html`, whatever size it
    /// is: the window's 14px, or a size of its own.
    #[test]
    fn text_that_sets_no_line_is_on_gasho_web_s_html_s_lines() {
        let line = |inner: Option<gpui::Div>| {
            let mut style = gpui::TextStyle::default().refined(window_text(gpui::div()).text_style().clone());
            if let Some(mut inner) = inner {
                style.refine(inner.text_style());
            }
            let rem = px(16.);
            (style.font_size.to_pixels(rem), style.line_height_in_pixels(rem))
        };
        assert_eq!(line(None), (px(14.), px(21.)));
        assert_eq!(line(Some(gpui::div().text_size(px(12.)))), (px(12.), px(18.)));
        assert_eq!(line(Some(gpui::div().text_size(px(20.)))), (px(20.), px(30.)));
    }

    // gasho-web's notices above the page: `px-3 md:px-4`, closed with their ×. A gasho-hub of another protocol is
    // told the same way, with the button to the 端末 screen, where it is updated.
    #[test]
    fn the_bands_above_the_page_stand_16_from_the_sides_or_12_in_a_narrow_window() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            root.notice = Some("知らせ".into());
            live(root).protocol = Some(ProtocolMismatch::HubTooOld(0));
        });
        // The band begins with its icon.
        let inset = |cx: &mut VisualTestContext, band: &'static str, icon: &'static str| {
            let band = cx.debug_bounds(band).expect("the band is drawn");
            let icon = cx.debug_bounds(icon).expect("its icon is drawn");
            icon.left() - band.left()
        };
        assert_eq!(inset(cx, "protocol", "protocol-icon"), px(16.));
        assert_eq!(inset(cx, "notice", "notice-icon"), px(16.));
        let protocol = cx.debug_bounds("protocol").unwrap();
        let notice = cx.debug_bounds("notice").unwrap();
        assert!(
            protocol.bottom() <= notice.top(),
            "the protocol's band comes first, as on gasho-web"
        );

        cx.simulate_resize(size(px(700.), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(inset(cx, "protocol", "protocol-icon"), px(12.));
        assert_eq!(inset(cx, "notice", "notice-icon"), px(12.));

        let close = cx.debug_bounds("notice-close").expect("the notice has its ×");
        cx.simulate_click(close.center(), gpui::Modifiers::none());
        assert_eq!(root.read_with(cx, |root, _| root.notice.clone()), None);
        let action = cx.debug_bounds("protocol-action").expect("the band has its button");
        cx.simulate_click(action.center(), gpui::Modifiers::none());
        // In Gasho Canary it is in the settings, over the page.
        assert!(root.read_with(cx, |root, cx| root.devices_open(cx)));
        assert!(
            root.read_with(
                cx,
                |root, _| matches!(&root.screen, Screen::Connected(live) if live.protocol.is_some())
            ),
            "told until a connection says otherwise"
        );
    }

    // Each of the two apps is got from its own releases (docs/canary.md): the one marked latest is Gasho Canary's.
    #[test]
    fn the_band_of_an_app_that_is_too_old_opens_its_own_releases() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            live(root).protocol = Some(ProtocolMismatch::HubTooNew(2));
        });
        let action = cx.debug_bounds("protocol-action").expect("the band has its button");
        cx.simulate_click(action.center(), gpui::Modifiers::none());
        let releases = "https://github.com/4rtofl/Gasho.GPUI/releases";
        let own = if cfg!(feature = "canary") {
            format!("{releases}/latest")
        } else {
            // GitHub finds a tag by its start only up to a whole number: "gpui-stable-v" alone finds none.
            let major = env!("CARGO_PKG_VERSION").split('.').next().unwrap();
            format!("{releases}?q=tag%3Agpui-stable-v{major}")
        };
        assert_eq!(cx.opened_url(), Some(own));
        assert!(
            root.read_with(
                cx,
                |root, _| matches!(&root.screen, Screen::Connected(live) if live.protocol.is_some())
            ),
            "told until a connection says otherwise"
        );
    }

    // gasho-web's `go({ name: "devices", section: "updates" })`, which the band's button does.
    // Gasho Canary's 「端末」 begins with them.
    #[cfg(not(feature = "canary"))]
    #[test]
    fn the_band_s_button_opens_the_devices_at_their_updates() {
        let mut app = TestAppContext::single();
        // Low, so that the screen has more than it shows.
        let (root, cx) = window(&mut app, 1400., |root| {
            serving(root, idle());
            live(root).protocol = Some(ProtocolMismatch::HubTooOld(0));
        });
        cx.simulate_resize(size(px(1400.), px(400.)));
        root.update(cx, |root, cx| root.go(Route::Devices, cx));
        cx.run_until_parked();
        let top = cx.debug_bounds("devices-summary").expect("the updates are drawn").top();

        root.update(cx, |root, cx| root.go(Route::Home, cx));
        cx.run_until_parked();
        let action = cx.debug_bounds("protocol-action").expect("the band has its button");
        cx.simulate_click(action.center(), gpui::Modifiers::none());
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(route(&root, cx), Route::Devices);
        let updates = cx.debug_bounds("devices-summary").expect("the updates are drawn").top();
        assert!(
            updates < top,
            "{updates:?}, and {top:?} where the screen opens at its top"
        );
    }

    // gasho-web's `useWorktreeLaunch`: why the tabs' "+" could not start a session is told among the tabs, not over
    // every screen, until another page opens.
    #[test]
    fn a_session_the_tabs_could_not_start_is_told_among_them_until_another_page_opens() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        root.update(cx, |root, cx| {
            let live = live(root);
            live.tab_launch = Some(super::super::TabLaunch {
                request_id: "r1".into(),
                launch: Launch::at("m1", "/repo"),
                page: live.route.clone(),
                title: "repo".into(),
                handed: false,
            });
            root.ws_event(
                hub_event(json!({
                    "type": "command.result", "requestId": "r1", "machine": "m1",
                    "result": {"ok": false, "error": "起動できない理由"}
                })),
                cx,
            );
        });
        let told = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => live.tab_launch_error.clone(),
                _ => unreachable!(),
            })
        };
        assert_eq!(told(cx).as_ref().map(SharedString::as_str), Some("起動できない理由"));
        assert_eq!(root.read_with(cx, |root, _| root.notice.clone()), None);
        let error = cx.debug_bounds("tabs-launch-error").expect("told among the tabs");
        let plus = cx.debug_bounds("tabs-launch").expect("the tabs' +");
        assert!(error.left() >= plus.right(), "after the +");

        root.update(cx, |root, cx| root.go(Route::Home, cx));
        assert_eq!(told(cx), None);
    }

    /// A `gpui.json` with gasho-hub's URL alone, for a test to read what is written into it.
    fn config_path() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "gasho-gpui-parts-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("gpui.json");
        std::fs::write(&path, r#"{"server":"http://127.0.0.1:7742"}"#).unwrap();
        path
    }

    fn kept(path: &std::path::Path) -> gasho_gpui::config::Config {
        gasho_gpui::config::load(path).unwrap().expect("written")
    }

    /// The panel as it is drawn now, opened if it is not.
    fn dock_now(root: &Entity<Root>, cx: &mut VisualTestContext) -> Bounds<Pixels> {
        root.update(cx, |root, cx| {
            if root.panel == SidePanel::None {
                root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx);
            }
            cx.notify();
        });
        cx.run_until_parked();
        cx.debug_bounds("dock").expect("the panel is drawn")
    }

    // gasho-web's `DockedPanel`: 40% of the window within 380 and 620 (`defaultPanelWidth`), until its edge is let go at
    // another width, which every panel opens at after (`gasho.panelWidth`); pressed twice, the edge forgets it.
    #[test]
    fn the_panel_opens_at_40_percent_of_the_window_within_380_and_620_or_at_the_width_its_edge_was_let_go_at() {
        let path = config_path();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1600., |root| {
            serving(root, idle());
            root.path = Ok(path.clone());
        });
        let none = gpui::Modifiers::none();
        assert_eq!(dock_now(&root, cx).size.width, px(620.), "not 640");
        cx.simulate_resize(size(px(1100.), px(900.)));
        assert_eq!(dock_now(&root, cx).size.width, px(440.));

        let edge = cx.debug_bounds("dock-resize").expect("drawn").center();
        cx.simulate_mouse_down(edge, MouseButton::Left, none);
        cx.simulate_mouse_move(edge - point(px(30.), px(0.)), MouseButton::Left, none);
        assert_eq!(dock_now(&root, cx).size.width, px(470.));
        assert_eq!(kept(&path).panel_width, None, "not while dragged");
        cx.simulate_mouse_up(edge - point(px(30.), px(0.)), MouseButton::Left, none);
        assert_eq!(kept(&path).panel_width, Some(470));

        root.update(cx, |root, cx| root.close_panel(cx));
        cx.simulate_resize(size(px(1600.), px(900.)));
        assert_eq!(dock_now(&root, cx).size.width, px(470.), "opened again");

        let edge = cx.debug_bounds("dock-resize").expect("drawn").center();
        cx.simulate_event(gpui::MouseDownEvent {
            position: edge,
            button: MouseButton::Left,
            modifiers: none,
            click_count: 2,
            first_mouse: false,
        });
        cx.simulate_mouse_up(edge, MouseButton::Left, none);
        assert_eq!(dock_now(&root, cx).size.width, px(620.), "pressed twice");
        assert_eq!(kept(&path).panel_width, None);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `ResizeHandle`: ←/→ move a focused edge by 8, out of its pane or into it, and keep the width; at
    // the end of the pane's widths, nothing is kept.
    #[test]
    fn an_edge_with_the_focus_moves_8_with_the_arrows() {
        let path = config_path();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1600., |root| {
            serving(root, idle());
            root.path = Ok(path.clone());
        });
        dock_now(&root, cx);
        let none = gpui::Modifiers::none();
        let sidebar = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.sidebar.width);

        let edge = cx.debug_bounds("sidebar-resize").expect("drawn").center();
        cx.simulate_click(edge, none);
        cx.simulate_keystrokes("right");
        assert_eq!(sidebar(cx), 256.);
        assert_eq!(kept(&path).sidebar.width, Some(256));
        cx.simulate_keystrokes("left left");
        assert_eq!(sidebar(cx), 240.);
        assert_eq!(kept(&path).sidebar.width, Some(240));

        // The panel's edge is at its left: ← widens it, here past its widest.
        let edge = cx.debug_bounds("dock-resize").expect("drawn").center();
        cx.simulate_click(edge, none);
        cx.simulate_keystrokes("left");
        assert_eq!(dock_now(&root, cx).size.width, px(620.));
        assert_eq!(kept(&path).panel_width, None);
        cx.simulate_keystrokes("right");
        assert_eq!(dock_now(&root, cx).size.width, px(612.));
        assert_eq!(kept(&path).panel_width, Some(612));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // 4rtofl/Gasho.Epic#1310: the sidebar on the right, the panel on the left, and the edge between each and the
    // conversation dragged as the mouse goes.
    #[test]
    fn the_sidebar_is_on_the_right_where_the_language_is_read_from_the_right() {
        use gasho_gpui::i18n::{ARABIC, use_language_on_this_thread};
        use_language_on_this_thread(&ARABIC);
        let path = config_path();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1600., |root| {
            serving(root, idle());
            root.path = Ok(path.clone());
        });
        let none = gpui::Modifiers::none();
        let dock = dock_now(&root, cx);
        let (logo, conversation) = (
            cx.debug_bounds("sidebar-logo").expect("drawn"),
            cx.debug_bounds("conversation").expect("drawn"),
        );
        assert!(logo.left() > conversation.right(), "{logo:?} {conversation:?}");
        assert_eq!(dock.left(), px(0.));
        assert!(dock.right() <= conversation.left(), "{dock:?} {conversation:?}");

        let sidebar = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.sidebar.width);
        let edge = cx.debug_bounds("sidebar-resize").expect("drawn").center();
        assert!(
            edge.x > conversation.right() - px(8.) && edge.x < logo.left(),
            "{edge:?}"
        );
        let was = sidebar(cx);
        cx.simulate_mouse_down(edge, MouseButton::Left, none);
        cx.simulate_mouse_move(edge - point(px(40.), px(0.)), MouseButton::Left, none);
        cx.simulate_mouse_up(edge - point(px(40.), px(0.)), MouseButton::Left, none);
        assert_eq!(sidebar(cx), was + 40.);
        dock_now(&root, cx);
        let edge = cx.debug_bounds("sidebar-resize").expect("drawn").center();
        cx.simulate_click(edge, none);
        cx.simulate_keystrokes("right");
        assert_eq!(sidebar(cx), was + 32.);

        let edge = cx.debug_bounds("dock-resize").expect("drawn").center();
        cx.simulate_mouse_down(edge, MouseButton::Left, none);
        cx.simulate_mouse_move(edge - point(px(30.), px(0.)), MouseButton::Left, none);
        cx.simulate_mouse_up(edge - point(px(30.), px(0.)), MouseButton::Left, none);
        assert_eq!(dock_now(&root, cx).size.width, dock.size.width - px(30.));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    // gasho-web's `ResizeHandle`: a 2px line along the edge, neutral-700 under the pointer, as it stays while dragged,
    // and neutral-600 with the focus the keyboard brought, each over `transition-colors`.
    #[test]
    fn an_edge_s_line_lights_under_the_pointer_and_stays_lit_while_dragged() {
        use super::super::resize_edge::{Pane, tests::LINES};
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1600., |root| serving(root, idle()));
        let none = gpui::Modifiers::none();
        let line = |cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            LINES.with_borrow(|lines| lines[&Pane::Sidebar])
        };
        let after = |ms: u64, cx: &mut VisualTestContext| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            line(cx)
        };
        line(cx);
        let edge = cx.debug_bounds("sidebar-resize").expect("drawn");
        let drawn = cx.debug_bounds("sidebar-resize-line").expect("drawn");
        assert_eq!((drawn.right(), drawn.size.width), (edge.right(), px(2.)));
        assert_eq!(line(cx).a, 0., "at rest");

        cx.simulate_mouse_move(edge.center(), None, none);
        let halfway = after(75, cx).a;
        assert!(0. < halfway && halfway < 1., "{halfway}");
        assert_eq!(
            after(75, cx),
            crate::ui::theme::NEUTRAL_700().into(),
            "under the pointer"
        );

        // Dragged past the sidebar's widest, off the edge.
        cx.simulate_mouse_down(edge.center(), MouseButton::Left, none);
        cx.simulate_mouse_move(edge.center() + point(px(300.), px(0.)), MouseButton::Left, none);
        assert_eq!(after(150, cx), crate::ui::theme::NEUTRAL_700().into(), "dragged");
        cx.simulate_mouse_up(edge.center() + point(px(300.), px(0.)), MouseButton::Left, none);
        assert_eq!(after(150, cx).a, 0., "let go off it");

        cx.simulate_keystrokes("left");
        assert_eq!(after(150, cx), rgb(0x525252).into(), "the keyboard's");
    }

    // gasho-web's top bar on a phone: the session's name (`text-sm font-semibold`) and its state beside the button that
    // opens the sidebar, and the header's toggle at the right (`-mr-1 ml-auto`), which the tabs and the header leave
    // out then; a session started outside Gasho, the logo.
    #[test]
    fn a_narrow_window_s_top_bar_has_the_session_s_name_and_state_and_the_header_s_toggle() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 700., |root| serving(root, idle()));
        cx.run_until_parked();
        let at = |cx: &mut VisualTestContext, selector| cx.debug_bounds(selector);
        let bar = at(cx, "top-bar").expect("narrow, the top bar");
        let open = at(cx, "sidebar-open").expect("drawn");
        let name = at(cx, "top-bar-name").expect("the session's name");
        let state = at(cx, "top-bar-state").expect("its state");
        let toggle = at(cx, "top-bar-header").expect("the header's toggle");
        assert_eq!(name.left(), open.right() + px(8.));
        assert_eq!(state.left(), name.right() + px(8.));
        assert_eq!(state.size.height, px(24.), "idle: its dot in `h-6`");
        assert_eq!(
            (toggle.right(), toggle.size.width),
            (bar.right() - px(12. - 4.), px(32.))
        );
        assert!(at(cx, "top-bar-logo").is_none());
        assert!(at(cx, "tabs-header").is_none(), "not in the tabs");

        // Narrow, the header starts closed (gasho-web's `closeSmallSessionHeader`).
        assert!(!root.read_with(cx, |root, _| root.header_open()));
        cx.simulate_click(toggle.center(), gpui::Modifiers::none());
        assert!(root.read_with(cx, |root, _| root.header_open()));

        cx.simulate_resize(size(px(1400.), px(900.)));
        cx.run_until_parked();
        assert!(at(cx, "top-bar").is_none());
        assert!(at(cx, "tabs-header").is_some(), "wide, in the tabs");

        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, 700., |root| {
            serving(root, json!({"sessionId": "s1", "cwd": "/repo", "status": "idle"}));
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("top-bar-logo").is_some(), "started outside Gasho");
        assert!(cx.debug_bounds("top-bar-name").is_none());
    }

    // gasho-web's `SidePanel` on a phone: its heading goes into the top bar (`PanelBarContext`), the button back
    // (`-ml-1 size-8`) first, then the title at least 4rem wide, and the panel keeps none of its own.
    #[test]
    fn a_panel_in_the_conversation_s_place_has_its_heading_in_the_top_bar() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 700., |root| serving(root, idle()));
        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx)
        });
        cx.run_until_parked();
        let at = |cx: &mut VisualTestContext, selector| cx.debug_bounds(selector);
        let open = at(cx, "sidebar-open").expect("drawn");
        let back = at(cx, "top-bar-back").expect("the button back");
        let title = at(cx, "top-bar-title").expect("the title");
        assert_eq!((back.left(), back.size.width), (open.right() + px(8. - 4.), px(32.)));
        assert_eq!(title.left(), back.right() + px(8.));
        assert!(title.size.width >= px(64.));
        assert!(at(cx, "top-bar-name").is_none(), "not the session's name");
        assert!(at(cx, "top-bar-header").is_none());

        cx.simulate_click(back.center(), gpui::Modifiers::none());
        cx.run_until_parked();
        assert!(root.read_with(cx, |root, _| root.panel == SidePanel::None));
        assert!(at(cx, "top-bar-name").is_some(), "back at the session");
    }

    // gasho-web's top bar on a phone (`h-12`) is as high over a panel as over the session it takes the place of.
    #[test]
    fn a_panel_in_the_conversation_s_place_leaves_the_top_bar_as_high_as_it_was() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 700., |root| serving(root, idle()));
        let high = |cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            drawn("top-bar", cx).size.height
        };
        assert_eq!(high(cx), px(super::super::sidebar::TOP_BAR));
        let panels = [
            SidePanel::Folder { path: "/repo".into() },
            SidePanel::File {
                path: "/repo/a.txt".into(),
            },
            SidePanel::Graph { repo: None },
            SidePanel::Terminal,
        ];
        for panel in panels {
            root.update_in(cx, |root, window, cx| match panel.clone() {
                SidePanel::Terminal => root.open_terminal(super::super::builtin_plugins::TERMINAL_TEST, window, cx),
                panel => root.open_panel(panel, cx),
            });
            assert_eq!(high(cx), px(super::super::sidebar::TOP_BAR), "{panel:?}");
            assert!(cx.debug_bounds("top-bar-title").is_some(), "{panel:?}");
        }
    }

    /// A browser's keys for its history, as gasho-web leaves them to it: Alt+←/→, or ⌘[ / ⌘] on macOS.
    const BACK: &str = if cfg!(target_os = "macos") { "cmd-[" } else { "alt-left" };
    const FORWARD: &str = if cfg!(target_os = "macos") {
        "cmd-]"
    } else {
        "alt-right"
    };

    /// Where the screen is: its route, and the panel beside the conversation.
    fn place(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Route, SidePanel) {
        cx.run_until_parked();
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            (live.route.clone(), root.panel.clone())
        })
    }

    // gasho-web's moves go on the history of its hash, which a browser's keys and the mouse's buttons go back and
    // forth over: the message box leaves Alt+←/→ to them (its CodeMirror's `standardKeymap` takes none), a move made
    // after going back lets go of the places gone back from, and one that replaces the place adds none. What is open
    // over the screen keeps the keys, as for gasho-web's other shortcuts.
    #[test]
    fn back_and_forward_go_over_the_places_left_by_the_keys_and_the_mouse_s_buttons() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let s1 = Route::Session {
            machine: "m1".into(),
            session_id: "s1".into(),
        };
        let none = SidePanel::None;
        cx.run_until_parked();
        root.update(cx, |root, cx| root.go(Route::Home, cx));
        cx.simulate_keystrokes(BACK);
        assert_eq!(place(&root, cx), (s1.clone(), none.clone()));
        let typing = cx.update(|window, cx| root.read(cx).focus(INPUT, cx).is_focused(window));
        assert!(typing, "the message box has the keys");
        cx.simulate_keystrokes(FORWARD);
        assert_eq!(place(&root, cx), (Route::Home, none.clone()));

        cx.simulate_mouse_down(
            point(px(900.), px(450.)),
            MouseButton::Navigate(NavigationDirection::Back),
            gpui::Modifiers::none(),
        );
        assert_eq!(place(&root, cx), (s1.clone(), none.clone()));
        cx.simulate_mouse_down(
            point(px(900.), px(450.)),
            MouseButton::Navigate(NavigationDirection::Forward),
            gpui::Modifiers::none(),
        );
        assert_eq!(place(&root, cx), (Route::Home, none.clone()));

        cx.simulate_keystrokes(BACK);
        root.update(cx, |root, cx| root.go(Route::Devices, cx));
        cx.simulate_keystrokes(FORWARD);
        assert_eq!(
            place(&root, cx),
            (Route::Devices, none.clone()),
            "the home gone back from is let go"
        );
        root.update(cx, |root, cx| {
            root.replacing(cx, |root, cx| root.go(Route::Plugins, cx))
        });
        cx.simulate_keystrokes(BACK);
        assert_eq!(
            place(&root, cx),
            (s1.clone(), none.clone()),
            "the devices were replaced"
        );

        root.update(cx, |root, cx| {
            root.go(Route::Home, cx);
            root.open_session("m1", "s1", cx);
        });
        root.update_in(cx, |root, window, cx| root.toggle_palette(window, cx));
        cx.simulate_keystrokes(BACK);
        assert_eq!(place(&root, cx), (s1.clone(), none.clone()), "the palette has the keys");
        root.update(cx, |root, cx| root.close_palette(cx));
        cx.simulate_keystrokes(BACK);
        assert_eq!(place(&root, cx), (Route::Home, none.clone()));

        root.update(cx, |root, cx| {
            root.go(Route::Devices, cx);
            root.go(s1, cx);
        });
        cx.simulate_keystrokes(BACK);
        assert_eq!(place(&root, cx), (Route::Devices, none.clone()));
        cx.simulate_keystrokes(BACK);
        assert_eq!(place(&root, cx), (Route::Home, none), "a session gone to is one place");
    }

    // gasho-web's panels are places of their own (…/files, …/file/<path>): back from a file goes to its folder. Closing
    // one replaces its place (`go(…, { replace: true })`), so back after it does not open it again.
    #[test]
    fn back_goes_to_a_panel_left_but_not_to_one_closed() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let s1 = Route::Session {
            machine: "m1".into(),
            session_id: "s1".into(),
        };
        let folder = SidePanel::Folder { path: "/repo".into() };
        let file = SidePanel::File {
            path: "/repo/a.txt".into(),
        };
        root.update(cx, |root, cx| {
            root.open_panel(folder.clone(), cx);
            root.open_panel(file.clone(), cx);
        });
        cx.simulate_keystrokes(BACK);
        assert_eq!(place(&root, cx), (s1.clone(), folder));

        root.update(cx, |root, cx| root.close_panel(cx));
        cx.simulate_keystrokes(BACK);
        assert_eq!(place(&root, cx), (s1.clone(), SidePanel::None), "not the folder closed");
        cx.simulate_keystrokes(FORWARD);
        assert_eq!(
            place(&root, cx),
            (s1.clone(), SidePanel::None),
            "where the folder was closed"
        );
        cx.simulate_keystrokes(FORWARD);
        assert_eq!(place(&root, cx), (s1, file));
    }

    /// The panel beside the conversation, and the terminal in it, as drawn now: their parts told to be drawn again.
    fn dock_drawn(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.dock.update(cx, |_, cx| cx.notify());
        });
        cx.run_until_parked();
    }

    fn drawn(name: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
        cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
    }

    // gasho-web's `SidePanel` heads every panel beside the conversation alike (`border-b px-4 py-3`): the title on
    // text-base's lines, with no icon before it, then the buttons, and × (`-mr-1 size-7`).
    #[test]
    fn every_panel_beside_the_conversation_is_headed_as_gasho_web_s() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let panels = [
            SidePanel::Folder { path: "/repo".into() },
            SidePanel::File {
                path: "/repo/a.txt".into(),
            },
            SidePanel::Graph { repo: None },
            SidePanel::Terminal,
        ];
        for panel in panels {
            root.update_in(cx, |root, window, cx| match panel.clone() {
                SidePanel::Terminal => root.open_terminal(super::super::builtin_plugins::TERMINAL_TEST, window, cx),
                panel => root.open_panel(panel, cx),
            });
            dock_drawn(&root, cx);
            let (dock, heading) = (drawn("dock-body", cx), drawn("panel-heading", cx));
            let (title, close) = (drawn("panel-title", cx), drawn("panel-close", cx));
            assert_eq!(heading.origin, dock.origin, "{panel:?}");
            assert_eq!(heading.size.width, dock.size.width, "{panel:?}");
            assert_eq!(title.origin - heading.origin, point(px(16.), px(12.)), "{panel:?}");
            assert_eq!(title.size.height, px(24.), "{panel:?}");
            assert_eq!(close.size, size(px(28.), px(28.)), "{panel:?}");
            assert_eq!(heading.right() - close.right(), px(12.), "{panel:?}");
            assert_eq!(close.top() - heading.top(), px(12.), "{panel:?}");
        }
        // What the files hold starts under the heading.
        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx)
        });
        dock_drawn(&root, cx);
        let (heading, content) = (drawn("panel-heading", cx), drawn("panel-content", cx));
        assert_eq!(content.top(), heading.bottom());
    }

    /// The graph of s1's folder read, 60 commits long, with its page on GitHub.
    fn graph_read(root: &Entity<Root>, cx: &mut VisualTestContext) {
        use gasho_gpui::state::{GitCommit, GitGraph, GitHubRepo};

        let commits = (0..60)
            .map(|i| GitCommit {
                hash: format!("c{i}"),
                parents: if i < 59 {
                    vec![format!("c{}", i + 1)]
                } else {
                    Vec::new()
                },
                subject: format!("件名 {i}"),
                author: "author".into(),
                at: 0.,
                refs: Vec::new(),
            })
            .collect();
        root.update(cx, |root, cx| {
            root.dock.update(cx, |dock, _| {
                dock.graph.loading = false;
                dock.graph.error = None;
                dock.graph.show(GitGraph {
                    root: "/repo".into(),
                    head: Some("main".into()),
                    head_hash: None,
                    branches: Vec::new(),
                    commits,
                    truncated: false,
                    changes: None,
                    github: Some(GitHubRepo {
                        owner: "o".into(),
                        name: "r".into(),
                        url: "https://github.com/o/r".into(),
                    }),
                });
            });
            cx.notify();
        });
        dock_drawn(root, cx);
    }

    // gasho-web's `PANEL_BUTTON` heads the graph and the files alike: 26px high with its words (a line of `text-xs` and
    // `py-1` in its border), 10px at its sides (`px-2.5`), 6px apart (`gap-1.5`). Reloading shows its arrows
    // (`size-3.5`) alone, with no line of text: 24px high, as gasho-web's `inline-flex` is, and centered beside the rest.
    #[test]
    fn the_panels_buttons_are_gasho_web_s_panel_button() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        root.update(cx, |root, cx| root.open_panel(SidePanel::Graph { repo: None }, cx));
        graph_read(&root, cx);
        let (github, reload) = (drawn("graph-github", cx), drawn("graph-reload", cx));
        let arrows_alone = size(px(1. + 10. + 14. + 10. + 1.), px(1. + 4. + 14. + 4. + 1.));
        assert_eq!(reload.size, arrows_alone);
        assert_eq!(github.size.height, px(26.));
        assert_eq!(reload.left() - github.right(), px(6.));
        assert_eq!(reload.center().y, github.center().y);

        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx)
        });
        dock_drawn(&root, cx);
        assert_eq!(drawn("reload-files-panel", cx).size, arrows_alone);
    }

    // gasho-web's `RepoTabs` lead what the graph shows (`-mx-4 mb-4`): under the body's padding, their line out to the
    // panel's edges, and scrolled with what follows them, under the heading, which stays.
    #[test]
    fn the_repositories_tabs_lead_the_graph_and_scroll_with_it() {
        let mut app = TestAppContext::single();
        let session = json!({
            "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle",
            "repos": [{"path": "a"}, {"path": "b"}]
        });
        let (root, cx) = window(&mut app, 1400., |root| serving(root, session));
        root.update(cx, |root, cx| root.open_graph(None, cx));
        graph_read(&root, cx);
        // Drawn once more, as the body finds it overflows.
        dock_drawn(&root, cx);
        let (dock, heading) = (drawn("dock-body", cx), drawn("panel-heading", cx));
        let (tabs, content) = (drawn("graph-repos", cx), drawn("graph-content", cx));
        // Up to the body's scrollbar, which takes 6px at its right while it overflows (`::-webkit-scrollbar`).
        assert_eq!((tabs.left(), tabs.size.width), (dock.left(), dock.size.width - px(6.)));
        assert_eq!(tabs.top() - heading.bottom(), px(16.));
        // A tab's line of text-sm and `py-2`, and its underline lying on the tabs' line (`-mb-px border-b-2`).
        assert_eq!(tabs.size.height, px(20. + 16. + 2.));
        assert_eq!(content.top() - tabs.bottom(), px(16.));

        // The wheel turned over the tabs scrolls the panel.
        cx.simulate_event(ScrollEvent {
            position: tabs.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-200.))),
            ..Default::default()
        });
        dock_drawn(&root, cx);
        assert_eq!(drawn("panel-heading", cx), heading);
        assert_eq!(drawn("graph-repos", cx).top(), tabs.top() - px(200.));
        assert_eq!(drawn("graph-content", cx).top(), content.top() - px(200.));
    }

    // gasho-web's `SidePanel` closes on the Esc pressed in it while it sits beside the conversation (`docked`): not on
    // one pressed in the message box or elsewhere in the window, nor once it takes the conversation's place.
    #[test]
    fn esc_closes_the_panel_beside_the_conversation_only_when_pressed_in_it() {
        use super::super::resize_edge::Pane;

        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., |root| serving(root, idle()));
        let folder = SidePanel::Folder { path: "/repo".into() };
        let panel = |root: &Entity<Root>, cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.panel.clone());
        root.update(cx, |root, cx| root.open_panel(folder.clone(), cx));
        dock_drawn(&root, cx);

        cx.simulate_keystrokes("escape");
        assert_eq!(panel(&root, cx), folder, "in the message box");
        // The edges are beside the panel, as gasho-web's `ResizeHandle` is beside its `SidePanel`.
        for pane in [Pane::Sidebar, Pane::Panel] {
            root.update_in(cx, |root, window, cx| window.focus(root.edge_focus.of(pane), cx));
            cx.simulate_keystrokes("escape");
            assert_eq!(panel(&root, cx), folder, "on the edge of {pane:?}");
        }

        let heading = drawn("panel-heading", cx);
        cx.simulate_click(heading.center(), gpui::Modifiers::none());
        cx.simulate_resize(size(px(700.), px(900.)));
        cx.run_until_parked();
        let kept = cx.update(|window, cx| root.read(cx).dock.read(cx).focus.is_focused(window));
        assert!(!kept, "the keys leave the panel no longer beside the conversation");
        cx.simulate_keystrokes("escape");
        assert_eq!(panel(&root, cx), folder, "in the conversation's place");
        cx.simulate_resize(size(px(1400.), px(900.)));
        dock_drawn(&root, cx);

        let heading = drawn("panel-heading", cx);
        cx.simulate_click(heading.center(), gpui::Modifiers::none());
        cx.run_until_parked();
        cx.simulate_keystrokes("escape");
        assert_eq!(panel(&root, cx), SidePanel::None);
    }
}
