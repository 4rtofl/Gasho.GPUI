// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialogs that ask to confirm, as gasho-web's `AlertDialog`s, shown by the parts every screen has
//! ([`ModalHost`], [`AsyncConfirmDialog`]). [`OverlayHost`](super::super::overlay_host::OverlayHost)'s `dialog` alone
//! tells which dialog is open, whoever draws it: [`Root::sync_confirming`] has the [`ModalHost`] follow it, so that a
//! dialog drawn here and one drawn by [`super::render`] are never open together.
//!
//! What a dialog asks of gasho-hub is answered later, to [`Root::dialog_result`]: the dialog keeps the request with an
//! [`Answer`], which tells the part how it went, once.

use std::cell::RefCell;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::{Poll, Waker};

use gasho_gpui_ui_kit::confirm::{AsyncConfirmDialog, ConfirmNow, ConfirmText, Confirmed, Failure};
use gasho_gpui_ui_kit::modal::{DEFAULT_WIDTH, ModalHost};
use gasho_gpui_ui_kit::tab_stops;
use gpui::Subscription;

use super::*;

#[derive(Default)]
struct Slot {
    result: Option<Result<(), Failure>>,
    waker: Option<Waker>,
}

/// Tells a dialog that waits how what it asked for went. Dropped with nothing told, it tells that the answer was lost:
/// the dialog does not wait for ever.
pub struct Answer(Rc<RefCell<Slot>>);

/// The other end of an [`Answer`].
pub(in crate::ui) struct Awaited(Rc<RefCell<Slot>>);

impl Answer {
    pub(in crate::ui) fn new() -> (Self, Awaited) {
        let slot = Rc::new(RefCell::new(Slot::default()));
        (Self(slot.clone()), Awaited(slot))
    }

    pub(in crate::ui) fn done(self) {
        self.0.borrow_mut().result = Some(Ok(()));
    }

    pub(in crate::ui) fn failed(self, why: impl Into<Failure>) {
        let why = why.into();
        #[cfg(all(test, target_os = "linux"))]
        told::tell(&why);
        self.0.borrow_mut().result = Some(Err(why));
    }
}

impl Drop for Answer {
    fn drop(&mut self) {
        let slot = &mut *self.0.borrow_mut();
        slot.result.get_or_insert_with(|| Err(lost().into()));
        if let Some(waker) = slot.waker.take() {
            waker.wake();
        }
    }
}

impl Awaited {
    /// What the dialog waits for, over already where the answer was told meanwhile.
    pub(in crate::ui) fn confirmed(self, cx: &App) -> Confirmed {
        if let Some(result) = self.0.borrow_mut().result.take() {
            return Confirmed::Started(Task::ready(result));
        }
        Confirmed::Started(cx.spawn(async move |_| {
            poll_fn(|cx| {
                let slot = &mut *self.0.borrow_mut();
                match slot.result.take() {
                    Some(result) => Poll::Ready(result),
                    None => {
                        slot.waker = Some(cx.waker().clone());
                        Poll::Pending
                    }
                }
            })
            .await
        }))
    }
}

/// A command sent to gasho-hub, and who waits for its answer.
pub struct Asked {
    pub request_id: String,
    pub answer: Answer,
}

impl Asked {
    /// Takes `waiting` once `request_id` is answered.
    pub(in crate::ui) fn take(waiting: &mut Option<Self>, request_id: &str) -> Option<Self> {
        waiting.take_if(|asked| asked.request_id == request_id)
    }

    /// The connection it was sent on was lost, and its answer with it.
    pub(super) fn lose(waiting: &mut Option<Self>) {
        if let Some(asked) = waiting.take() {
            asked.answer.failed(lost());
        }
    }
}

/// What was confirmed failed at once: `why` is said in the dialog.
pub(in crate::ui) fn refused(why: impl Into<SharedString>) -> Confirmed {
    let why = Failure::Said(why.into());
    #[cfg(all(test, target_os = "linux"))]
    told::tell(&why);
    Confirmed::Started(Task::ready(Err(why)))
}

/// What the dialogs were last told of a failure, for the tests with no window.
#[cfg(all(test, target_os = "linux"))]
pub(in crate::ui) mod told {
    use super::*;

    thread_local! {
        static LAST: RefCell<Option<Failure>> = const { RefCell::new(None) };
    }

    pub(super) fn tell(why: &Failure) {
        LAST.set(Some(why.clone()));
    }

    /// Why the last to fail did, once.
    pub(in crate::ui) fn last() -> Option<SharedString> {
        match LAST.take()? {
            Failure::Said(why) => Some(why),
            Failure::InBody => None,
        }
    }
}

/// The dialog that asks to confirm, while there is one: what [`OverlayHost`](super::super::overlay_host::OverlayHost)
/// draws it with.
pub(in crate::ui) struct Confirming {
    pub(in crate::ui) host: Entity<ModalHost>,
    /// The one `host` shows, and which of the dialogs opened it is.
    shown: Option<(usize, Entity<AsyncConfirmDialog>)>,
    /// It closes by itself: Esc, a press beside it, its cancel.
    _closes: Subscription,
}

/// The texts of a dialog whose button says `confirm`, or `working` while it is being done.
fn text(title: impl Into<SharedString>, confirm: &str, working: &str) -> ConfirmText {
    ConfirmText {
        title: title.into(),
        confirm: i18n::text(confirm).into(),
        working: i18n::text(working).into(),
    }
}

impl WorktreeRemove {
    fn now(&self) -> ConfirmNow {
        let confirm = if self.changes.is_some() {
            "dialogs-worktree-remove-forced"
        } else {
            "common-delete-now"
        };
        ConfirmNow {
            text: text(i18n::text("dialogs-worktree-remove-title"), confirm, "common-deleting"),
            ready: true,
        }
    }
}

impl EndOutside {
    fn now(&self) -> ConfirmNow {
        ConfirmNow {
            text: text(
                i18n::text("dialogs-end-outside-title"),
                "dialogs-end-outside-run",
                "dialogs-end-outside-running",
            ),
            ready: !self.sessions.is_empty(),
        }
    }
}

impl Dialog {
    /// The name and the width of the dialog, of those that ask to confirm (gasho-web's `AlertDialog`).
    fn frame(&self) -> Option<(&'static str, f32)> {
        let name = match self {
            Self::WorktreeRemove(_) => "worktree-remove",
            Self::BulkRemove(_) => return Some(("worktrees-remove", 512.)),
            Self::EndOutside(_) => "end-outside",
            Self::DeviceRevoke(_) => "device-revoke",
            Self::DeviceUpdate(_) => "device-update",
            Self::RepoUnregister(_) => "repo-unregister",
            Self::SessionRemove(_) => "session-remove",
            Self::Plugin(_) => "plugin-confirm",
            #[cfg(feature = "canary")]
            Self::PluginButton(_) => "plugin-button",
            _ => return None,
        };
        Some((name, f32::from(DEFAULT_WIDTH)))
    }

    /// Whether it asks to confirm what was picked (gasho-web's `AlertDialog`).
    pub(in crate::ui) fn confirms(&self) -> bool {
        self.frame().is_some()
    }

    /// What it says, as it is now.
    fn now(&self, live: &Live) -> Option<ConfirmNow> {
        let text = match self {
            Self::WorktreeRemove(_) | Self::BulkRemove(_) | Self::EndOutside(_) => return self.changing(),
            Self::DeviceRevoke(d) => text(devices::revoke_title(d), "devices-unregister", "devices-unregistering"),
            Self::DeviceUpdate(d) => devices::update_text(live, d),
            Self::RepoUnregister(_) => text(
                i18n::text("dialogs-repo-unregister-title"),
                "dialogs-repo-unregister-run",
                "dialogs-repo-unregister-running",
            ),
            Self::SessionRemove(_) => text(
                i18n::text("dialogs-session-remove-title"),
                "common-delete-now",
                "common-deleting",
            ),
            Self::Plugin(d) => plugin_confirm::text(d),
            #[cfg(feature = "canary")]
            Self::PluginButton(d) => plugin_button::text(d),
            _ => return None,
        };
        Some(ConfirmNow { text, ready: true })
    }

    /// What it says, of those that say something else as they go on.
    fn changing(&self) -> Option<ConfirmNow> {
        match self {
            Self::WorktreeRemove(d) => Some(d.now()),
            Self::BulkRemove(d) => Some(d.now()),
            Self::EndOutside(d) => Some(d.now()),
            _ => None,
        }
    }

    /// Whether its button is the red one, of what removes something.
    fn removes(&self) -> bool {
        #[cfg(feature = "canary")]
        if let Self::PluginButton(d) = self {
            return d.danger;
        }
        !matches!(self, Self::DeviceUpdate(_) | Self::Plugin(_))
    }

    /// What its cancel says, where that is not 「キャンセル」.
    fn cancel_label(&self) -> Option<SharedString> {
        #[cfg(feature = "canary")]
        if matches!(self, Self::PluginButton(_)) {
            return Some(i18n::text("common-stop-doing").into());
        }
        matches!(self, Self::Plugin(d) if matches!(d.ask, PluginAsk::InstallFromGrid(_)))
            .then(|| i18n::text("common-stop-doing").into())
    }

    /// Until when it takes no yes.
    fn shut_until(&self) -> Option<web_time::Instant> {
        #[cfg(feature = "canary")]
        if let Self::PluginButton(d) = self {
            return Some(d.shut_until());
        }
        None
    }

    /// Where the command it waits for is kept.
    fn waiting(&mut self) -> Option<&mut Option<Asked>> {
        match self {
            Self::WorktreeRemove(d) => Some(&mut d.busy),
            Self::EndOutside(d) => Some(&mut d.busy),
            Self::DeviceUpdate(d) => Some(&mut d.busy),
            Self::RepoUnregister(d) => Some(&mut d.busy),
            Self::SessionRemove(d) => Some(&mut d.busy),
            _ => None,
        }
    }
}

impl Root {
    /// The dialog open waits for the answer to what was `sent`, or says why it was not.
    pub(in crate::ui) fn awaits(&self, sent: Result<String, SharedString>, cx: &mut App) -> Confirmed {
        let request_id = match sent {
            Ok(request_id) => request_id,
            Err(why) => return refused(why),
        };
        let (answer, awaited) = Answer::new();
        if let Some(waiting) = (self.overlay.as_mut(cx).dialog.as_mut()).and_then(Dialog::waiting) {
            *waiting = Some(Asked { request_id, answer });
        }
        awaited.confirmed(cx)
    }

    /// Whether a dialog that asks to confirm is open.
    pub(in crate::ui) fn confirming(&self, cx: &App) -> bool {
        self.overlay.read(cx).dialog.as_ref().is_some_and(Dialog::confirms)
    }

    /// Whether the dialog that asks to confirm has the focus.
    pub(in crate::ui) fn confirming_focused(&self, window: &Window, cx: &App) -> bool {
        let confirming = self.overlay.read(cx).confirming.as_ref();
        confirming.is_some_and(|confirming| confirming.host.read(cx).has_focus(window, cx))
    }

    /// Has the [`ModalHost`] show the dialog open where it asks to confirm, and nothing where none does.
    pub(in crate::ui) fn sync_confirming(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (wanted, shown) = {
            let overlay = self.overlay.read(cx);
            let wanted = overlay.dialog.as_ref().filter(|dialog| dialog.confirms());
            let shown = (overlay.confirming.as_ref()).and_then(|confirming| confirming.shown.as_ref());
            (wanted.map(|_| overlay.opened), shown.map(|(opened, _)| *opened))
        };
        if wanted == shown {
            return;
        }
        let host = self.confirm_host(cx);
        let dialog = wanted.and_then(|opened| Some((opened, self.confirm_dialog(cx)?)));
        match &dialog {
            Some((_, dialog)) => {
                // One opened from a menu keeps the menu's opener, which [`Self::sync_menu_focus`] gave it before.
                if self.dialog_opener.is_none() {
                    self.dialog_opener = window.focused(cx);
                }
                let opener = self.dialog_opener.clone();
                host.update(cx, |host, cx| host.open_from(dialog.clone(), opener, window, cx));
            }
            // Though it waits: what it asked of is over (answered, signed out) or gave way to a dialog drawn elsewhere,
            // and no answer comes to it. The person cannot close it so, which [`Self::close_modal`] sees to. Nothing
            // else is to call this. [`Self::closed_opener`] gives the focus back.
            None => {
                host.update(cx, ModalHost::close_though_busy);
            }
        }
        if let Some(confirming) = &mut self.overlay.as_mut(cx).confirming {
            confirming.shown = dialog;
        }
    }

    fn confirm_host(&mut self, cx: &mut Context<Self>) -> Entity<ModalHost> {
        if let Some(confirming) = &self.overlay.read(cx).confirming {
            return confirming.host.clone();
        }
        let host = cx.new(|cx| ModalHost::new(self.focus.clone(), cx));
        let closes = cx.observe(&host, |this, host, cx| {
            if host.read(cx).is_open() {
                return;
            }
            let closed = (this.overlay.as_mut(cx).confirming.as_mut()).and_then(|confirming| confirming.shown.take());
            let overlay = this.overlay.read(cx);
            // Not one that has been closed already, nor one opened since.
            if closed.is_some_and(|(opened, _)| opened == overlay.opened)
                && overlay.dialog.as_ref().is_some_and(Dialog::confirms)
            {
                this.close_modal(cx);
            }
        });
        self.overlay.as_mut(cx).confirming = Some(Confirming {
            host: host.clone(),
            shown: None,
            _closes: closes,
        });
        host
    }

    /// The dialog that shows what is open.
    fn confirm_dialog(&self, cx: &mut Context<Self>) -> Option<Entity<AsyncConfirmDialog>> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let dialog = live.dialog(cx)?;
        let (name, width) = dialog.frame()?;
        let ConfirmNow { text, .. } = dialog.now(live)?;
        let changes = dialog.changing().is_some();
        let (danger, cancel, shut_until) = (dialog.removes(), dialog.cancel_label(), dialog.shut_until());
        let has_branch = match dialog {
            Dialog::WorktreeRemove(d) => d.branch.is_some(),
            Dialog::BulkRemove(d) => d.has_branch(),
            _ => false,
        };
        let failed = match dialog {
            Dialog::WorktreeRemove(d) => d.left.clone(),
            _ => None,
        };
        let branch = tab_stops::Stops::default().stop("delete-branch", cx);
        let (drawn, body) = (branch.clone(), cx.weak_entity());
        let run = cx.weak_entity();
        let overlay = self.overlay.downgrade();
        Some(cx.new(|cx| {
            let fixed = text.clone();
            let mut dialog = AsyncConfirmDialog::new(
                text,
                move |window, cx| {
                    run.update(cx, |root, cx| root.confirmed(window, cx))
                        .unwrap_or(Confirmed::NotStarted)
                },
                cx,
            )
            .frame(name, px(width))
            .body(move |_, cx| {
                body.update(cx, |root, cx| root.confirm_body(&drawn, cx))
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| gpui::Empty.into_any_element())
            })
            .controls(has_branch.then_some(branch));
            if changes {
                dialog = dialog.now(move |cx| {
                    let now = overlay
                        .upgrade()
                        .and_then(|overlay| overlay.read(cx).dialog.as_ref()?.changing());
                    // Closed, and not drawn again.
                    now.unwrap_or_else(|| ConfirmNow {
                        text: fixed.clone(),
                        ready: false,
                    })
                });
            }
            if danger {
                dialog = dialog.danger();
            }
            if let Some(label) = cancel {
                dialog = dialog.cancel_label(label);
            }
            if let Some(then) = shut_until {
                dialog = dialog.shut_until(then);
            }
            if let Some(why) = failed {
                dialog = dialog.failed(why);
            }
            dialog
        }))
    }

    /// What the dialog says under its title, with the checkbox that has the focus of `branch`.
    fn confirm_body(&self, branch: &tab_stops::Stop, cx: &Context<Self>) -> Option<AnyElement> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let layer = &self.parts.modal_motion;
        Some(match live.dialog(cx)? {
            Dialog::WorktreeRemove(d) => worktree_remove_body(d, branch, layer, cx).into_any_element(),
            Dialog::BulkRemove(d) => bulk_remove::body(d, branch, cx).into_any_element(),
            Dialog::EndOutside(d) => end_outside_body(d, layer).into_any_element(),
            Dialog::DeviceRevoke(d) => devices::revoke_description(d).into_any_element(),
            Dialog::DeviceUpdate(d) => devices::update_body(live, d, cx).into_any_element(),
            Dialog::RepoUnregister(d) => repo_unregister::body(d).into_any_element(),
            Dialog::SessionRemove(d) => session_remove::body(live, d).into_any_element(),
            Dialog::Plugin(d) => plugin_confirm::body(live, d).into_any_element(),
            #[cfg(feature = "canary")]
            Dialog::PluginButton(d) => plugin_button::body(d).into_any_element(),
            _ => return None,
        })
    }

    /// Does what the dialog open asks to confirm.
    fn confirmed(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Confirmed {
        let Some(dialog) = self.overlay.read(cx).dialog.as_ref() else {
            return Confirmed::NotStarted;
        };
        match dialog {
            Dialog::WorktreeRemove(_) => self.remove_worktree(cx),
            Dialog::BulkRemove(_) => self.confirm_bulk_remove(cx),
            Dialog::EndOutside(_) => self.confirm_end_outside(cx),
            Dialog::DeviceRevoke(_) => self.confirm_device_revoke(window, cx),
            Dialog::DeviceUpdate(_) => self.run_device_update(cx),
            Dialog::RepoUnregister(_) => self.unregister_from_heading(cx),
            Dialog::SessionRemove(_) => self.remove_asked(cx),
            Dialog::Plugin(_) => {
                self.confirm_plugin_dialog(cx);
                Confirmed::NotStarted
            }
            #[cfg(feature = "canary")]
            Dialog::PluginButton(_) => {
                self.plugin_button_yes(cx);
                Confirmed::NotStarted
            }
            _ => Confirmed::NotStarted,
        }
    }

    /// Confirms the dialog open once more, where what it does had to be asked about first.
    pub(in crate::ui) fn confirm_again(&self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = (self.overlay.read(cx).confirming.as_ref()).and_then(|confirming| confirming.shown.as_ref());
        if let Some((_, dialog)) = shown {
            let dialog = dialog.clone();
            // It does it by the window's state, which is being changed now.
            window.defer(cx, move |window, cx| {
                dialog.update(cx, |dialog, cx| dialog.confirm(window, cx))
            });
        }
    }
}

/// An answer nobody waits for, for a dialog made as if it had asked for `request_id`.
#[cfg(all(test, target_os = "linux"))]
impl Asked {
    pub(in crate::ui) fn for_test(request_id: &str) -> Self {
        Self {
            request_id: request_id.to_owned(),
            answer: Answer::new().0,
        }
    }
}

/// What the tests see of the dialog that asks to confirm.
#[cfg(all(test, target_os = "linux"))]
impl Root {
    fn shown_confirming<'a>(&self, cx: &'a App) -> Option<&'a Entity<AsyncConfirmDialog>> {
        let confirming = self.overlay.read(cx).confirming.as_ref()?;
        confirming.shown.as_ref().map(|(_, dialog)| dialog)
    }

    /// The view that draws it.
    pub(in crate::ui) fn confirming_view(&self, cx: &App) -> Option<gpui::EntityId> {
        self.shown_confirming(cx).map(Entity::entity_id)
    }

    /// Why what it asked failed, as it says it.
    pub(in crate::ui) fn confirming_error(&self, cx: &App) -> Option<SharedString> {
        self.shown_confirming(cx)?.read(cx).error().cloned()
    }

    /// Its controls in the order Tab goes through them (`body` of its body, then `cancel` and `confirm`), each with
    /// whether it can be used now.
    pub(in crate::ui) fn confirming_stops(&self, cx: &App) -> Vec<(&'static str, bool)> {
        let stops = self.shown_confirming(cx).map(|dialog| dialog.read(cx).named_stops(cx));
        (stops.into_iter().flatten())
            .map(|(name, _, usable)| (name, usable))
            .collect()
    }

    /// Which of them has the focus.
    pub(in crate::ui) fn confirming_at(&self, window: &Window, cx: &App) -> Option<&'static str> {
        let mut stops = self.shown_confirming(cx)?.read(cx).named_stops(cx).into_iter();
        stops
            .find(|(_, focus, _)| focus.is_focused(window))
            .map(|(name, ..)| name)
    }
}
