// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialogs as the window's [`ModalHost`] shows them, which keeps Tab in them, closes them by Esc and by a press
//! beside them, and gives the focus back: all of them but the clone palette, which looks as the command palette does, and
//! a plugin's detail, drawn elsewhere among what is deferred.
//!
//! [`OverlayHost`](super::super::overlay_host::OverlayHost)'s `dialog`, and `launch_open` for the launch form, alone tell
//! which dialog is open: [`Root::sync_hosted`] has the [`ModalHost`] follow them, so that two are never open together.

use gasho_gpui_ui_kit::confirm::AsyncConfirmDialog;
use gasho_gpui_ui_kit::modal::{DEFAULT_WIDTH, Modal, ModalHost, ModalStop};
use gpui::{DismissEvent, EventEmitter, Render, Subscription, WeakEntity};

use super::*;
use crate::ui::info_tip;

/// Which of the dialogs opened one is.
#[derive(Clone, Copy, PartialEq)]
enum Opened {
    /// The one [`OverlayHost`](super::super::overlay_host::OverlayHost) has opened as its `opened`th.
    Dialog(usize),
    Launcher,
}

enum Shown {
    Confirm(Entity<AsyncConfirmDialog>),
    Plain(Entity<PlainDialog>),
}

/// What [`OverlayHost`](super::super::overlay_host::OverlayHost) draws the dialog open with, once there has been one.
pub(in crate::ui) struct Hosted {
    pub(in crate::ui) host: Entity<ModalHost>,
    /// The one `host` shows.
    shown: Option<(Opened, Shown)>,
    /// It closes by itself: Esc, a press beside it, its cancel.
    _closes: Subscription,
}

/// A dialog that does not ask to confirm: drawn from the window's state, by [`super::body`] or the launch form's view.
pub(super) struct PlainDialog {
    root: WeakEntity<Root>,
    opened: Opened,
    name: &'static str,
    width: Pixels,
    /// What has the focus as it opens.
    first: FocusHandle,
    /// Its own focus, while nothing in it can have it.
    rest: FocusHandle,
}

impl EventEmitter<DismissEvent> for PlainDialog {}

impl Modal for PlainDialog {
    fn stops(&self, cx: &App) -> Vec<ModalStop> {
        let root = self.root.upgrade();
        root.map(|root| root.read(cx).hosted_stops(cx)).unwrap_or_default()
    }

    fn opens_on(&self, _: &App) -> FocusHandle {
        self.first.clone()
    }

    fn busy(&self, cx: &App) -> bool {
        let Some(root) = self.root.upgrade() else {
            return false;
        };
        matches!(&root.read(cx).screen, Screen::Connected(live) if live.modal_busy(cx))
    }

    fn width(&self) -> Pixels {
        self.width
    }

    fn named(&self) -> Option<SharedString> {
        Some(self.name.into())
    }

    /// The bubble of a 「i」, which a press beside it closes by itself.
    fn close_inner(&mut self, cx: &mut Context<Self>) -> bool {
        info_tip::close(cx) || info_tip::pressed_away(cx)
    }
}

impl Render for PlainDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let opened = self.opened;
        let body = self.root.update(cx, |root, cx| root.hosted_body(opened, cx));
        div()
            .flex()
            .flex_col()
            .child(div().absolute().size_0().track_focus(&self.rest))
            .children(body.ok().flatten())
    }
}

impl Dialog {
    /// The name and the width of the dialog, of those a [`ModalHost`] shows.
    fn frame(&self) -> Option<(&'static str, Pixels)> {
        let normal = |name| Some((name, DEFAULT_WIDTH));
        match self {
            Self::Repos(_) => Some(("repos", px(576.))),
            Self::WorktreeName(_) => normal("worktree-name"),
            Self::WorktreeNames(_) => Some(("worktree-names", px(512.))),
            Self::AccountAdd(..) => normal("account-add"),
            Self::DeviceRename(..) => normal("device-rename"),
            Self::DeviceRegister(_) => normal("device-register"),
            Self::SessionFork(_) => normal("session-fork"),
            Self::SessionRename(_) => normal("session-rename"),
            Self::ScreenGrant(_) => normal("screen-grant"),
            Self::Reaction(_) => normal("reaction"),
            #[cfg(feature = "canary")]
            Self::Schedule(_) => Some(("schedule", px(352.))),
            #[cfg(feature = "canary")]
            Self::SwitchAccount(_) => normal("switch-account"),
            Self::WorktreeRemove(_) => normal("worktree-remove"),
            Self::BulkRemove(_) => Some(("worktrees-remove", px(512.))),
            Self::EndOutside(_) => normal("end-outside"),
            Self::DeviceRevoke(_) => normal("device-revoke"),
            Self::DeviceUpdate(_) => normal("device-update"),
            Self::RepoUnregister(_) => normal("repo-unregister"),
            Self::SessionRemove(_) => normal("session-remove"),
            Self::Plugin(_) => normal("plugin-confirm"),
            #[cfg(feature = "canary")]
            Self::PluginButton(_) => normal("plugin-button"),
            Self::ClonePalette(_) | Self::PluginDetail(_) => None,
        }
    }
}

impl Root {
    /// The dialog open that a [`ModalHost`] is to show, with its name and its width.
    fn to_host(&self, cx: &App) -> Option<(Opened, (&'static str, Pixels))> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let overlay = self.overlay.read(cx);
        match &overlay.dialog {
            Some(dialog) => Some((Opened::Dialog(overlay.opened), dialog.frame()?)),
            None if live.launch_open.dialog => Some((Opened::Launcher, ("launcher", px(576.)))),
            None => None,
        }
    }

    /// What shows the dialog open, where that is a [`ModalHost`].
    pub(super) fn shown_host<'a>(&self, cx: &'a App) -> Option<&'a Entity<ModalHost>> {
        let hosted = self.overlay.read(cx).hosted.as_ref()?;
        hosted.shown.as_ref().map(|_| &hosted.host)
    }

    /// Whether the dialog that asks to confirm has the focus.
    pub(in crate::ui) fn confirming_focused(&self, window: &Window, cx: &App) -> bool {
        self.shown_confirming(cx).is_some()
            && (self.overlay.read(cx).hosted.as_ref()).is_some_and(|hosted| hosted.host.read(cx).has_focus(window, cx))
    }

    pub(super) fn shown_confirming<'a>(&self, cx: &'a App) -> Option<&'a Entity<AsyncConfirmDialog>> {
        match &self.overlay.read(cx).hosted.as_ref()?.shown {
            Some((_, Shown::Confirm(dialog))) => Some(dialog),
            _ => None,
        }
    }

    /// What has the focus of the dialog open while nothing in it can: its keys still come to it.
    pub(in crate::ui) fn dialog_rest(&self, cx: &App) -> Option<FocusHandle> {
        match &self.overlay.read(cx).hosted.as_ref()?.shown {
            Some((_, Shown::Plain(dialog))) => Some(dialog.read(cx).rest.clone()),
            _ => None,
        }
    }

    /// Has the [`ModalHost`] show the dialog open, and nothing where none is.
    pub(in crate::ui) fn sync_hosted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = self.to_host(cx);
        let shown = (self.overlay.read(cx).hosted.as_ref())
            .and_then(|hosted| hosted.shown.as_ref())
            .map(|(opened, _)| *opened);
        if wanted.map(|(opened, _)| opened) == shown {
            return;
        }
        let host = self.modal_host(cx);
        let confirms = self.overlay.read(cx).dialog.as_ref().is_some_and(Dialog::confirms);
        // One opened from a menu keeps the menu's opener, which [`Self::sync_menu_focus`] gave it before. The launch form
        // has its own, from [`Self::focus_opened_dialog`].
        let dialog = matches!(wanted, Some((Opened::Dialog(_), _)));
        if dialog && self.dialog_opener.is_none() {
            self.dialog_opener = window.focused(cx);
        }
        let opener = self.dialog_opener.clone();
        let next = wanted.and_then(|(opened, (name, width))| {
            if confirms {
                let dialog = self.confirm_dialog(name, width, cx)?;
                host.update(cx, |host, cx| host.open_from(dialog.clone(), opener, window, cx));
                return Some((opened, Shown::Confirm(dialog)));
            }
            let rest = cx.focus_handle();
            // What of it was given the focus as it was opened, or by [`Self::focus_opened_dialog`].
            let stops = self.dialog_stops(cx).unwrap_or_default();
            let first = (self.stop_at(&stops, window, cx))
                .and_then(|at| self.dialog_stop_focus(&stops[at].0, cx))
                .unwrap_or_else(|| rest.clone());
            let root = cx.weak_entity();
            let dialog = cx.new(|_| PlainDialog {
                root,
                opened,
                name,
                width,
                first,
                rest,
            });
            host.update(cx, |host, cx| host.open_from(dialog.clone(), opener, window, cx));
            Some((opened, Shown::Plain(dialog)))
        });
        if next.is_none() {
            // Though it waits: what it asked of is over (answered, signed out) or gave way to a dialog drawn elsewhere,
            // and no answer comes to it. The person cannot close it so, which [`Self::close_modal`] sees to. Nothing
            // else is to call this. [`Self::closed_opener`] gives the focus back.
            host.update(cx, ModalHost::close_though_busy);
        }
        if let Some(scroll) = host.read(cx).scroll() {
            self.dialog_focus.panel = scroll.clone();
        }
        if let Some(hosted) = &mut self.overlay.as_mut(cx).hosted {
            hosted.shown = next;
        }
    }

    fn modal_host(&mut self, cx: &mut Context<Self>) -> Entity<ModalHost> {
        if let Some(hosted) = &self.overlay.read(cx).hosted {
            return hosted.host.clone();
        }
        let host = cx.new(|cx| ModalHost::new(self.focus.clone(), cx));
        let closes = cx.observe(&host, |this, host, cx| {
            if host.read(cx).is_open() {
                return;
            }
            let closed = (this.overlay.as_mut(cx).hosted.as_mut()).and_then(|hosted| hosted.shown.take());
            // Not one that has been closed already, nor one opened since.
            if let Some((closed, _)) = closed
                && this.to_host(cx).is_some_and(|(opened, _)| opened == closed)
            {
                this.close_modal(cx);
            }
        });
        self.overlay.as_mut(cx).hosted = Some(Hosted {
            host: host.clone(),
            shown: None,
            _closes: closes,
        });
        host
    }

    /// What Tab goes through in the dialog open, as [`Self::dialog_stops`].
    fn hosted_stops(&self, cx: &App) -> Vec<ModalStop> {
        let stops = self.dialog_stops(cx).into_iter().flatten();
        stops
            .filter_map(|(stop, usable)| {
                let stop = match stop {
                    Stop::Control(control) => {
                        let focus = self.dialog_focus.get(&control)?;
                        ModalStop::control_at(&focus.handle, &focus.layout)
                    }
                    Stop::Field(field) => ModalStop::field(self.field(field, cx)),
                    Stop::RepoField(machine) => ModalStop::field(self.dialog_focus.repo_fields.get(&machine)?),
                    Stop::DeviceName => ModalStop::field(&self.devices.read(cx).name),
                    Stop::AccountAdd(field) => ModalStop::field(&self.accounts.read(cx).add[field]),
                    Stop::Search(machine) => {
                        let list = self.dialog_focus.lists.get(&machine)?.combobox.read(cx);
                        let search = list.search_input().read(cx);
                        ModalStop::other_field(search.focus_handle(cx), search.is_composing())
                    }
                };
                Some(stop.usable_if(usable))
            })
            .collect()
    }

    /// What the dialog `opened` says, while it is open.
    fn hosted_body(&self, opened: Opened, cx: &Context<Self>) -> Option<AnyElement> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        if opened == Opened::Launcher {
            return Some(live.launch.dialog.clone().into_any_element());
        }
        let overlay = self.overlay.read(cx);
        Some(body(
            live,
            &self.connection.connected()?.server,
            overlay.dialog.as_ref()?,
            &overlay.fields,
            &self.dialog_focus,
            &self.parts.modal_motion,
            cx,
        ))
    }
}

#[cfg(all(test, target_os = "linux"))]
impl Root {
    /// The name of the dialog the [`ModalHost`] shows, of those that do not ask to confirm.
    pub(super) fn shown_plain(&self, cx: &App) -> Option<&'static str> {
        match &self.overlay.read(cx).hosted.as_ref()?.shown {
            Some((_, Shown::Plain(dialog))) => Some(dialog.read(cx).name),
            _ => None,
        }
    }
}
