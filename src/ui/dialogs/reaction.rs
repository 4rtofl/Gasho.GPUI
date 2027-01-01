// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialog that makes a Reaction (`automation.create`) and changes its name and emoji (`automation.edit`), as the
//! Reactions' prototype draws it (4rtofl/Gasho.Epic#823): the working server it is made on (only while two or more keep
//! Reactions), the glyph it will have, its name, and the emoji, 「絵文字なし」 (its name's initials) first. What it
//! does is decided in its conversation, after it is made.

use crate::ui::overlay_host::OverlayFields;
use std::rc::Rc;

use gasho_gpui::automation::{Automation, initials};
use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, CommandResult};
use gpui::{App, Context, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::anim::HoverColorsExt;
use super::super::focus_ring::FocusRingExt;
use super::super::radios::Radios;
use super::super::reactions::{self, EMOJIS};
use super::super::select::{OnPick, SelectOption, select_in_dialog};
use super::super::theme::*;
use super::{
    Control, Dialog, DialogFocus, Live, Root, Screen, error_text, field_label, lost, pressable_button, primary,
    secondary, sent_field,
};
use crate::ui::REACTION_NAME;

/// The ground of an emoji picked, or under the pointer.
const CELL_LIT: Shade = Shade::new(0x1b1b1b, 0xf2f2f2);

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
}

impl ReactionDialog {
    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(lost());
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

    /// The emoji offered: one it was given elsewhere (`gasho-daemon automation edit --emoji`) has a cell of its own at
    /// the end (gasho-web's `choices`).
    pub(super) fn choices(&self) -> Vec<SharedString> {
        let was = self.was.as_ref().and_then(|(_, emoji)| emoji.as_deref());
        let elsewhere = was.filter(|emoji| !EMOJIS.contains(emoji));
        (EMOJIS.into_iter().chain(elsewhere))
            .map(|emoji| SharedString::from(emoji.to_owned()))
            .collect()
    }

    /// Whether the working server it is made on is picked: one is made, and two or more keep Reactions.
    pub(super) fn picks_server(&self, live: &Live) -> bool {
        self.editing.is_none() && servers(live).len() > 1
    }

    /// The answer to `request_id`, if it is its: the Reaction made (and its conversation's session), or none for one
    /// changed; `Err` where it failed, said in the dialog.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<Result<Made, ()>> {
        self.busy.take_if(|r| r == request_id)?;
        if !result.ok {
            self.error = Some(match &result.error {
                Some(error) => error.clone().into(),
                None if self.editing.is_some() => i18n::text("common-not-changed").into(),
                None => i18n::text("reactions-not-created").into(),
            });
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

/// The emoji, 「絵文字なし」 first: a group of radio buttons in rows of [`COLUMNS`].
pub(super) const EMOJI: Control = Control::Choices(0);
const COLUMNS: usize = 8;

pub(super) fn render(
    live: &Live,
    d: &ReactionDialog,
    inputs: &OverlayFields,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    let field = inputs[REACTION_NAME].read(cx);
    let typed = field.text().to_owned();
    let automations = d.automations(live);
    let ready = d.ready(&typed, automations) && !field.is_composing();
    let initial = initials(&typed);
    let (title, says, ok) = match d.editing {
        None => (
            i18n::text("reactions-new"),
            Some(i18n::text("reactions-new-note")),
            i18n::text(if busy { "reactions-creating" } else { "reactions-create" }),
        ),
        Some(_) => (
            i18n::text("reactions-edit"),
            None,
            i18n::text(if busy { "common-changing" } else { "common-change" }),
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
        .text_color(MUTED_ON_GRAY())
        .child(glyph);
    let server_focus = focus.get(&Control::ReactionServer).filter(|_| d.picks_server(live));
    let server = server_focus.map(|focus| {
        let servers = servers(live);
        let options = servers
            .iter()
            .map(|(_, name)| SelectOption::new(name.clone()))
            .collect();
        let at = servers.iter().position(|(id, _)| *id == d.machine);
        let ids: Vec<String> = servers.iter().map(|(id, _)| id.clone()).collect();
        let listener = cx.listener(move |this, &i: &usize, _, cx| {
            if let (Some(id), Some(Dialog::Reaction(d))) = (ids.get(i), this.overlay.as_mut(cx).dialog.as_mut()) {
                d.machine = id.clone();
                d.error = None;
            }
        });
        let pick = Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick;
        div().mt_4().child(
            field_label(i18n::text("reactions-working-server")).child(select_in_dialog(
                "reaction-server",
                focus.clone(),
                options,
                at,
                (!busy).then_some(pick),
            )),
        )
    });
    let choices = d.choices();
    let picked = match &d.emoji {
        None => Some(0),
        Some(emoji) => choices.iter().position(|e| e == emoji.as_str()).map(|i| i + 1),
    };
    let offered = choices.clone();
    let emojis = Radios::new(
        vec![!busy; choices.len() + 1],
        picked,
        focus.get(&EMOJI),
        &focus.panel,
        cx,
        move |this, i, cx| {
            if let Some(Dialog::Reaction(d)) = this.overlay.as_mut(cx).dialog.as_mut() {
                d.emoji = i.checked_sub(1).map(|i| offered[i].to_string());
            }
        },
    )
    .in_rows(COLUMNS);
    let cell = |i: usize, id: SharedString, label: SharedString| {
        let on = picked == Some(i);
        let cell = div()
            .id(id.clone())
            .debug_selector(move || id.to_string())
            .h_10()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(10.))
            .when(!busy, |b| b.cursor_pointer())
            .when(on, |b| {
                b.bg(rgb(CELL_LIT)).border_1().border_color(alpha(FOREGROUND(), 0x38))
            })
            .when(!on, |b| b.border_1().border_color(gpui::transparent_black()))
            .hover_now(move |b| if busy { b } else { b.bg(rgb(CELL_LIT)) })
            .tooltip(super::super::tooltip::text(label));
        emojis.option(i, cell).focus_ring(emojis.focus(i)).inset()
    };
    let none = cell(0, "reaction-emoji-none".into(), i18n::text("reactions-no-emoji").into())
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(MUTED_FG())
        .child(initial);
    let cells = choices.into_iter().enumerate().map(|(i, e)| {
        cell(i + 1, format!("reaction-emoji-{i}").into(), e.clone())
            .text_size(px(20.))
            .child(e)
    });
    let mut cells: Vec<gpui::AnyElement> = std::iter::once(none.into_any_element())
        .chain(cells.map(IntoElement::into_any_element))
        .collect();
    // The last row's cells are as wide as the others', as a grid's.
    cells.resize_with(cells.len().next_multiple_of(COLUMNS), || div().into_any_element());
    let rows: Vec<gpui::Div> = cells
        .chunks_mut(COLUMNS)
        .map(|row| {
            div().flex().gap_1().children(row.iter_mut().map(|cell| {
                let cell = std::mem::replace(cell, div().into_any_element());
                div().flex_1().min_w_0().child(cell)
            }))
        })
        .collect();
    div()
        .flex()
        .flex_col()
        .child(super::title(title, None, busy, focus.get(&Control::Close), cx))
        .children(server)
        .child(
            div().mt_4().flex().items_center().gap_3().child(preview).child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(field_label(i18n::text("common-name")).child(sent_field(&inputs[REACTION_NAME], busy))),
            ),
        )
        .child(
            div()
                .mt_4()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(i18n::text("reactions-emoji")),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .when(busy, |b| b.opacity(0.6))
                        .children(rows),
                ),
        )
        .children(says.map(|says| {
            div()
                .debug_selector(|| "reaction-dialog-says".into())
                .mt_3()
                .tw_text_xs()
                .text_color(MUTED_FG())
                .child(says)
        }))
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
                    secondary("reaction-dialog-cancel", i18n::text("common-cancel"), !busy),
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
        if live.modal_busy(cx) {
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
        };
        let opener = self.dialog_opener_now(window, cx);
        self.set_value(REACTION_NAME, &name, cx);
        self.field(REACTION_NAME, cx)
            .clone()
            .update(cx, |input, cx| input.select_all(cx));
        self.open_dialog(Dialog::Reaction(dialog), cx);
        self.dialog_opener = opener;
        window.focus(&self.focus(REACTION_NAME, cx), cx);
    }

    /// The dialog's name was typed: its glyph follows it, and why it was refused goes (gasho-web's `setError`).
    pub(in crate::ui) fn reaction_name_edited(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::Reaction(d)) = &mut self.overlay.as_mut(cx).dialog {
            d.error = None;
        }
    }

    /// The dialog's 「作成する」 or 「変更する」, or Enter in its field.
    pub(in crate::ui) fn send_reaction_dialog(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[REACTION_NAME], cx) {
            return;
        }
        let typed = self.field(REACTION_NAME, cx).read(cx).text().to_owned();
        let Some(Screen::Connected(live)) = Some(&self.screen) else {
            return;
        };
        let Some(Dialog::Reaction(d)) = live.dialog(cx) else {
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
        if let Some(Dialog::Reaction(d)) = &mut self.overlay.as_mut(cx).dialog {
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

    fn dialog(was: Option<(&str, Option<&str>)>) -> ReactionDialog {
        ReactionDialog {
            editing: was.map(|_| "a1".into()),
            machine: "m1".into(),
            emoji: was.and_then(|(_, e)| e.map(str::to_owned)),
            was: was.map(|(n, e)| (n.to_owned(), e.map(str::to_owned))),
            busy: None,
            error: None,
        }
    }

    #[test]
    fn a_new_one_needs_a_name_and_a_change_needs_something_changed() {
        let new = dialog(None);
        assert!(!new.ready("  ", &[]));
        assert!(new.ready("ci-fix", &[]));
        let mut edit = dialog(Some(("ci-fix", Some("🩹"))));
        assert!(!edit.ready(" ci-fix ", &[]), "nothing changed");
        assert!(edit.ready("ci-fix2", &[]));
        edit.emoji = None;
        assert!(edit.ready("ci-fix", &[]), "the emoji taken away");
        edit.busy = Some("r".into());
        assert!(!edit.ready("ci-fix", &[]));
    }

    #[test]
    fn the_answer_names_the_reaction_made_and_its_conversation() {
        let mut new = dialog(None);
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
