// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialog that makes a Reaction (`automation.create`) and changes its name and emoji (`automation.edit`), as the
//! Reactions' prototype draws it (4rtofl/Gasho.Epic#823): the glyph it will have, its name, the working server it is
//! made on (only while two or more keep Reactions), and the emoji, 「絵文字なし」 (its name's initials) first. What it
//! does is decided in its conversation, after it is made.

use std::rc::Rc;

use gasho_gpui::automation::{Automation, initials};
use gasho_gpui::state::{ClientToHub, CommandResult};
use gpui::{App, Context, Entity, FocusHandle, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::input::TextInput;
use super::super::reactions::{self, EMOJIS};
use super::super::select::{OnPick, SelectOption, select};
use super::super::theme::*;
use super::{
    Control, Dialog, DialogFocus, LOST, Live, Root, Screen, error_text, field_label, pressable_button, primary,
    secondary,
};
use crate::ui::REACTION_NAME;

pub struct ReactionDialog {
    /// The Reaction whose name and emoji change; none while one is made.
    pub editing: Option<String>,
    /// The working server it is made on, or is of.
    pub machine: String,
    /// The emoji picked; none for the name's initials.
    pub emoji: Option<String>,
    /// Its name and emoji as they were, while they change: only what changed is sent.
    pub was: Option<(String, Option<String>)>,
    /// The `requestId` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
    /// The working server's select.
    pub server: FocusHandle,
}

impl ReactionDialog {
    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(LOST.into());
        }
    }

    /// The automations of its working server, whose names it cannot take.
    pub(super) fn automations<'a>(&self, live: &'a Live) -> &'a [Automation] {
        (live.machines.list.iter())
            .find(|m| m.id == self.machine)
            .and_then(|m| m.automations.as_deref())
            .unwrap_or(&[])
    }

    /// Why what is written cannot be its name among `automations`; none also while nothing is written.
    fn problem(&self, typed: &str, automations: &[Automation]) -> Option<String> {
        reactions::name_problem(typed, automations, self.editing.as_deref()).filter(|_| !typed.trim().is_empty())
    }

    /// Whether what is written can be sent: a name it can have among `automations`, and, while it changes, something
    /// changed.
    pub(in crate::ui) fn ready(&self, typed: &str, automations: &[Automation]) -> bool {
        let name = typed.trim();
        self.busy.is_none()
            && !name.is_empty()
            && self.problem(typed, automations).is_none()
            && self
                .was
                .as_ref()
                .is_none_or(|(was, emoji)| was != name || *emoji != self.emoji)
    }

    /// The answer to `request_id`, if it is its: the Reaction made (and its conversation's session), or none for one
    /// changed; `Err` where it failed, said in the dialog.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<Result<Made, ()>> {
        self.busy.take_if(|r| r == request_id)?;
        if !result.ok {
            let error = result.error.as_deref().unwrap_or(if self.editing.is_some() {
                "変えられませんでした。"
            } else {
                "作れませんでした。"
            });
            self.error = Some(error.to_owned().into());
            return Some(Err(()));
        }
        Some(Ok(Made {
            machine: self.machine.clone(),
            id: (result.automation_id.clone()).or_else(|| self.editing.clone()),
            session: result.session_id.clone(),
            made: self.editing.is_none(),
        }))
    }
}

/// What the dialog did, once answered.
pub(super) struct Made {
    pub(super) machine: String,
    pub(super) id: Option<String>,
    pub(super) session: Option<String>,
    /// Made, not changed.
    pub(super) made: bool,
}

/// The working servers a Reaction can be made on: those whose gasho-daemon keeps Reactions, connected.
fn servers(live: &Live) -> Vec<(String, String)> {
    (live.machines.list.iter())
        .filter(|m| m.can_reactions && m.connected)
        .map(|m| (m.id.clone(), m.name.clone()))
        .collect()
}

pub(super) fn render(
    live: &Live,
    d: &ReactionDialog,
    inputs: &[Entity<TextInput>],
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    let field = inputs[REACTION_NAME].read(cx);
    let typed = field.text().to_owned();
    let automations = d.automations(live);
    let ready = d.ready(&typed, automations) && !field.is_composing();
    let initial = initials(&typed);
    let (title, description, ok) = match d.editing {
        None => (
            "新しい Reaction",
            "サイドバーと一覧に出る絵文字と名前を決めます。いつ何をするかは、作ったあとの会話で決めます。",
            if busy {
                "作成しています…"
            } else {
                "作成する"
            },
        ),
        Some(_) => (
            "名前と絵文字を変える",
            "サイドバーと一覧に出る絵文字と名前を変えます。",
            if busy {
                "変更しています…"
            } else {
                "変更する"
            },
        ),
    };
    let (glyph, emoji) = match &d.emoji {
        Some(emoji) => (emoji.clone(), true),
        None => (initial.clone(), false),
    };
    let preview = div()
        .debug_selector(|| "reaction-dialog-glyph".into())
        .flex_none()
        .size(px(44.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_2()
        .border_color(SIDEBAR_BG())
        .bg(SECONDARY())
        .text_size(px(if emoji { 22. } else { 16. }))
        .font_weight(FontWeight::MEDIUM)
        .text_color(MUTED_FG())
        .child(glyph);
    let servers = servers(live);
    let server = (servers.len() > 1 && d.editing.is_none()).then(|| {
        let options = servers
            .iter()
            .map(|(_, name)| SelectOption::new(name.clone()))
            .collect();
        let at = servers.iter().position(|(id, _)| *id == d.machine);
        let ids: Vec<String> = servers.iter().map(|(id, _)| id.clone()).collect();
        let listener = cx.listener(move |this, &i: &usize, _, cx| {
            if let (Some(id), Some(Dialog::Reaction(d))) = (ids.get(i), this.live_mut().and_then(|l| l.dialog.as_mut()))
            {
                d.machine = id.clone();
                d.error = None;
                cx.notify();
            }
        });
        let pick = Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick;
        div().mt_4().child(field_label("working server").child(select(
            "reaction-server",
            d.server.clone(),
            options,
            at,
            Some(pick),
        )))
    });
    let cell = |id: SharedString, label: SharedString, on: bool, pick: Option<String>| {
        div()
            .id(id.clone())
            .debug_selector(move || id.to_string())
            .h_10()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(10.))
            .cursor_pointer()
            .when(on, |b| {
                b.bg(rgb(0x1b1b1b)).border_1().border_color(alpha(FOREGROUND(), 0x38))
            })
            .when(!on, |b| b.border_1().border_color(gpui::transparent_black()))
            .hover_now(|b| b.bg(rgb(0x1b1b1b)))
            .tooltip(super::super::tooltip::text(label))
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(Dialog::Reaction(d)) = this.live_mut().and_then(|l| l.dialog.as_mut()) {
                    d.emoji = pick.clone();
                    cx.notify();
                }
            }))
    };
    let none = cell(
        "reaction-emoji-none".into(),
        "絵文字なし（名前の頭文字）".into(),
        d.emoji.is_none(),
        None,
    )
    .text_size(px(13.))
    .font_weight(FontWeight::MEDIUM)
    .text_color(MUTED_FG())
    .child(initial);
    let cells = EMOJIS.iter().enumerate().map(|(i, e)| {
        cell(
            format!("reaction-emoji-{i}").into(),
            (*e).into(),
            d.emoji.as_deref() == Some(*e),
            Some((*e).to_owned()),
        )
        .text_size(px(20.))
        .child(*e)
    });
    let rows: Vec<gpui::Div> = std::iter::once(none.into_any_element())
        .chain(cells.map(IntoElement::into_any_element))
        .collect::<Vec<_>>()
        .chunks_mut(8)
        .map(|row| {
            div().flex().gap_1().children(row.iter_mut().map(|cell| {
                let cell = std::mem::replace(cell, div().into_any_element());
                div().flex_1().min_w_0().child(cell)
            }))
        })
        .collect();
    div()
        .debug_selector(|| "reaction-dialog".into())
        .flex()
        .flex_col()
        .child(super::title(title, description, busy, focus.get(&Control::Close), cx))
        .child(
            div().mt_4().flex().items_center().gap_3().child(preview).child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(field_label("名前").child(inputs[REACTION_NAME].clone())),
            ),
        )
        .children(server)
        .child(
            div()
                .mt_4()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(div().tw_text_xs().text_color(MUTED_FG()).child("アイコンの絵文字"))
                .child(div().flex().flex_col().gap_1().children(rows)),
        )
        .children(d.problem(&typed, automations).map(|problem| {
            let selector = format!("reaction-dialog-problem-{problem}");
            div()
                .debug_selector(move || selector)
                .mt_2()
                .tw_text_sm()
                .text_color(rgb(AMBER_400))
                .child(problem)
        }))
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("reaction-dialog-cancel", "キャンセル", !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary("reaction-dialog-ok", ok, ready),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.send_reaction_dialog(cx),
                )),
        )
}

impl Root {
    /// The dialog that makes a Reaction (`editing` none), or changes the name and emoji of the Reaction `editing` (its
    /// working server and id).
    pub(in crate::ui) fn open_reaction_dialog(
        &mut self,
        editing: Option<(String, String)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.modal_busy() {
            return;
        }
        let (machine, id, name, emoji) = match &editing {
            Some((machine, id)) => {
                let Some(a) = (live.machines.list.iter())
                    .find(|m| m.id == *machine)
                    .and_then(|m| m.automations.iter().flatten().find(|a| a.id == *id))
                else {
                    return;
                };
                (machine.clone(), Some(id.clone()), a.name.clone(), a.emoji.clone())
            }
            None => {
                // The working server of the Reaction open, else the first that keeps Reactions.
                let servers = servers(live);
                let open = match &self.reactions.pane {
                    reactions::Pane::Chat { machine, .. } => Some(machine.clone()),
                    _ => None,
                };
                let Some(machine) = open
                    .filter(|m| servers.iter().any(|(id, _)| id == m))
                    .or_else(|| servers.first().map(|(id, _)| id.clone()))
                else {
                    return;
                };
                (machine, None, String::new(), None)
            }
        };
        let dialog = ReactionDialog {
            was: id.as_ref().map(|_| (name.clone(), emoji.clone())),
            editing: id,
            machine,
            emoji,
            busy: None,
            error: None,
            server: cx.focus_handle(),
        };
        let opener = self.dialog_opener_now(window, cx);
        self.set_value(REACTION_NAME, &name, cx);
        self.inputs[REACTION_NAME].update(cx, |input, cx| input.select_all(cx));
        self.open_dialog(Dialog::Reaction(dialog), cx);
        self.dialog_opener = opener;
        window.focus(&self.focus(REACTION_NAME, cx), cx);
    }

    /// The dialog's name was typed: its glyph follows it, and why it was refused goes (gasho-web's `setError`).
    pub(in crate::ui) fn reaction_name_edited(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::Reaction(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            d.error = None;
        }
        cx.notify();
    }

    /// The dialog's 「作成する」 or 「変更する」, or Enter in its field.
    pub(in crate::ui) fn send_reaction_dialog(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[REACTION_NAME], cx) {
            return;
        }
        let typed = self.inputs[REACTION_NAME].read(cx).text().to_owned();
        let Some(Screen::Connected(live)) = Some(&self.screen) else {
            return;
        };
        let Some(Dialog::Reaction(d)) = live.dialog.as_ref() else {
            return;
        };
        if !d.ready(&typed, d.automations(live)) {
            return;
        }
        let name = typed.trim().to_owned();
        let (machine, editing, emoji, was) = (d.machine.clone(), d.editing.clone(), d.emoji.clone(), d.was.clone());
        let sent = self.send_command(|request_id| match editing {
            None => ClientToHub::AutomationCreate {
                request_id,
                machine,
                name,
                emoji,
            },
            Some(id) => {
                let (was_name, was_emoji) = was.unwrap_or_default();
                ClientToHub::AutomationEdit {
                    request_id,
                    machine,
                    id,
                    name: (name != was_name).then_some(name),
                    // None takes it away (null); one left as it was is not sent.
                    emoji: (emoji != was_emoji).then_some(emoji),
                }
            }
        });
        if let Some(Dialog::Reaction(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(error) => d.error = Some(error),
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dialog(cx: &mut gpui::TestAppContext, was: Option<(&str, Option<&str>)>) -> ReactionDialog {
        let server = cx.update(|cx| cx.focus_handle());
        ReactionDialog {
            editing: was.map(|_| "a1".into()),
            machine: "m1".into(),
            emoji: was.and_then(|(_, e)| e.map(str::to_owned)),
            was: was.map(|(n, e)| (n.to_owned(), e.map(str::to_owned))),
            busy: None,
            error: None,
            server,
        }
    }

    #[gpui::test]
    fn a_new_one_needs_a_name_and_a_change_needs_something_changed(cx: &mut gpui::TestAppContext) {
        let new = dialog(cx, None);
        assert!(!new.ready("  ", &[]));
        assert!(new.ready("ci-fix", &[]));
        let mut edit = dialog(cx, Some(("ci-fix", Some("🩹"))));
        assert!(!edit.ready(" ci-fix ", &[]), "nothing changed");
        assert!(edit.ready("ci-fix2", &[]));
        edit.emoji = None;
        assert!(edit.ready("ci-fix", &[]), "the emoji taken away");
        edit.busy = Some("r".into());
        assert!(!edit.ready("ci-fix", &[]));
    }

    #[gpui::test]
    fn the_answer_names_the_reaction_made_and_its_conversation(cx: &mut gpui::TestAppContext) {
        let mut new = dialog(cx, None);
        new.busy = Some("r1".into());
        assert!(new.answered("other", &CommandResult::default()).is_none());
        let made = new
            .answered(
                "r1",
                &CommandResult {
                    ok: true,
                    automation_id: Some("a9".into()),
                    session_id: Some("s9".into()),
                    ..Default::default()
                },
            )
            .unwrap()
            .ok()
            .unwrap();
        assert_eq!(
            (
                made.machine.as_str(),
                made.id.as_deref(),
                made.session.as_deref(),
                made.made
            ),
            ("m1", Some("a9"), Some("s9"), true)
        );
        new.busy = Some("r2".into());
        assert!(new.answered("r2", &CommandResult::default()).unwrap().is_err());
        assert_eq!(new.error.as_deref(), Some("作れませんでした。"));
    }
}
