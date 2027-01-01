// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The "/" and ":" lists over the message box: what they offer for what is typed, and what their keys and the pointer do.
//! Which row is picked, and whether Esc closed a list, are its [`SelectableList`]'s alone to say. [`super::composer`]
//! draws them.

use gasho_gpui::selectable_list::{Key, Outcome, SelectableList, Start};
use gasho_gpui::state::{SessionProfile, SkillInfo};
use gasho_gpui::{emoji, i18n, slash};
use gpui::{App, Context, SharedString, Window};

use super::detail::SlashView;
use super::input::Nav;
use super::{Root, Screen, composer, palette, trial};

/// The rows of the "/" list, by what follows the "/" typed.
pub(super) type SlashRows = SelectableList<Option<String>>;

/// The rows of the ":" list, by the ":" and name typed.
pub(super) type EmojiRows = SelectableList<Option<emoji::Query>>;

pub(super) fn slash_rows() -> SlashRows {
    SelectableList::new(Start::Unpicked, None, 0)
}

pub(super) fn emoji_rows() -> EmojiRows {
    SelectableList::new(Start::First, None, 0)
}

/// What `nav` does in `list`, of the `rows` rows `query` finds now. Tab picks the row chosen, or the first.
fn press<Q: Clone + PartialEq>(list: &mut SelectableList<Q>, query: Q, rows: usize, nav: Nav) -> Outcome {
    list.show(query, rows);
    let key = match nav {
        Nav::Up => Key::Up,
        Nav::Down => Key::Down,
        Nav::Enter => Key::Enter,
        Nav::Close => Key::Escape,
        Nav::Tab => return Outcome::Picked(list.highlighted().unwrap_or(0)),
    };
    list.press(key)
}

impl Root {
    /// What the "/" list shows for what is written now, or `None` while it shows nothing: there is no "/" query, the
    /// session takes no input or lists no skills, Esc closed it, or no skill has the name and there is nothing to say
    /// (gasho-web's `slashShown`, but for the focus, which [`Self::render`] looks at).
    pub(super) fn slash_matches(&self, cx: &App) -> Option<SlashView> {
        if !self.detail_ref()?.slash_list.is_open() {
            return None;
        }
        self.slash_found(cx)
    }

    /// As [`Self::slash_matches`], whether or not Esc closed the list.
    fn slash_found(&self, cx: &App) -> Option<SlashView> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let (machine, session) = live.open_session()?;
        // gasho-web's MessageInput, a chat's box, lists no skills after "/"; nor does a box that is `disabled` (the
        // working server offline).
        if session.profile == Some(SessionProfile::Chat)
            || !machine.connected
            || !machine.can_do(session.agent(), "skills")
        {
            return None;
        }
        let detail = live.detail.as_ref()?;
        let text = self.message_box(cx).read(cx).text();
        let query = slash::query(text)?;
        let skills = detail.skills.as_deref().filter(|_| machine.can_list_skills);
        let found: Vec<(SkillInfo, usize)> = slash::matches(skills.unwrap_or_default(), query)
            .into_iter()
            .map(|m| (m.skill.clone(), m.at))
            .collect();
        // gasho-web's `commandsNote`: said while no skill is listed at all.
        let note: Option<SharedString> = if !machine.can_list_skills {
            Some(i18n::text("app-skills-outdated").into())
        } else if skills.is_some_and(|s| !s.is_empty()) {
            None
        } else if let Some(error) = &detail.skills_error {
            Some(i18n::text_with("app-skills-failed", [("error", error.as_str().into())]).into())
        } else if detail.skills_request.is_some() || skills.is_none() {
            Some(i18n::text("app-skills-loading").into())
        } else {
            None
        };
        (!found.is_empty() || note.is_some()).then_some(SlashView {
            found,
            typed: query.len(),
            note,
        })
    }

    /// Has the "/" and ":" lists offer what is typed now, and gives them the keys while they have rows.
    pub(super) fn sync_slash(&mut self, cx: &mut Context<Self>) {
        let query = slash::query(self.message_box(cx).read(cx).text()).map(str::to_owned);
        let before = self.composer.read(cx).slash_query.clone();
        if query != before {
            // The skills are read again as the list opens, unless they were a moment ago (gasho-web's
            // `onCommandsOpen`).
            if before.is_none()
                && query.is_some()
                && let Screen::Connected(live) = &mut self.screen
            {
                live.read_skills();
            }
            self.update_composer(cx, |composer| composer.slash_query = query.clone());
        }
        let rows = self.slash_found(cx).map_or(0, |shown| shown.found.len());
        let mut listing = false;
        if let Some(detail) = self.detail_mut() {
            if detail.slash_list.show(query, rows) {
                composer::scroll_to_suggestion(&detail.slash_scroll, 0);
            }
            listing = rows > 0 && detail.slash_list.is_open();
        }
        self.sync_emoji(cx);
        listing |= self.emoji_matches(cx).is_some();
        // gasho-web leaves the Markdown of a shell command as typed (`shellMode ? [] : markdownLooks`).
        let shell = self.shell_input_open(cx);
        self.message_box(cx).update(cx, |input, cx| {
            input.set_intercept(listing);
            input.set_markdown(!shell, cx);
        });
    }

    /// The emoji the ":" list shows for the name typed, or `None` while it shows nothing: no name is typed, none has
    /// it, or Esc closed it.
    pub(super) fn emoji_matches(&self, cx: &App) -> Option<Vec<emoji::Match>> {
        let detail = self.detail_ref()?;
        // `!disabled`: none while the working server is offline.
        if let Screen::Connected(live) = &self.screen
            && live.open_session().is_some_and(|(m, _)| !m.connected)
        {
            return None;
        }
        let found = &self.composer.read(cx).emoji_found;
        (detail.emoji_list.is_open() && !found.is_empty()).then(|| found.clone())
    }

    /// Reads the ":" and name before the message box's cursor, as gasho-web's `prompt-input.tsx` does. Only a change of
    /// the text finds one: a cursor moved into a name, or back to one closed by Esc, would make the next Enter put an
    /// emoji in place of the part before it instead of a line break. None while the IME converts (the name is its own
    /// until it is written), and read again once it has.
    fn sync_emoji(&mut self, cx: &mut Context<Self>) {
        // A shell command is not prose (gasho-web's `!shellMode`).
        let shell = self.shell_input_open(cx);
        let composer = self.composer.read(cx);
        let input = composer.input.read(cx);
        let (text, at, composing) = (input.text(), input.selected_range(), input.is_composing());
        let found = (!composing && !shell && at.is_empty())
            .then(|| emoji::query(&text[..at.start]))
            .flatten();
        let changed = text != composer.emoji_seen.0 || composer.emoji_seen.1 && !composing;
        let typed = match found {
            Some(found) if composer.emoji_typed.as_ref() == Some(&found) => Some(found),
            found if changed => found,
            _ => None,
        };
        let other = typed != composer.emoji_typed;
        if changed {
            let seen = (text.to_owned(), composing);
            self.update_composer(cx, |composer| composer.emoji_seen = seen);
        }
        if other {
            self.update_composer(cx, |composer| {
                composer.emoji_found = typed.as_ref().map_or_else(Vec::new, |t| emoji::matches(&t.name));
                composer.emoji_typed = typed.clone();
            });
        }
        let rows = self.composer.read(cx).emoji_found.len();
        let Some(detail) = self.detail_mut() else {
            return;
        };
        if other {
            composer::scroll_to_suggestion(&detail.emoji_scroll, 0);
        }
        if typed.is_some() {
            detail.emoji_list.show(typed, rows);
        } else {
            // A new list, as the old one would stay closed at the name Esc closed it at: typed anew, it opens the list.
            detail.emoji_list = emoji_rows();
        }
    }

    pub(super) fn emoji_nav(&mut self, nav: Nav, cx: &mut Context<Self>) {
        let Some(found) = self.emoji_matches(cx) else {
            return;
        };
        let typed = self.composer.read(cx).emoji_typed.clone();
        let Some(detail) = self.detail_mut() else {
            return;
        };
        match press(&mut detail.emoji_list, typed, found.len(), nav) {
            Outcome::Moved(row) => composer::scroll_to_suggestion(&detail.emoji_scroll, row),
            Outcome::Picked(row) => {
                if let Some(m) = found.get(row) {
                    self.pick_emoji(m.emoji, cx);
                }
                return;
            }
            Outcome::Closed | Outcome::Ignored => {}
        }
        self.composer_shows(cx);
    }

    pub(super) fn hover_emoji(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && palette::point_at(&mut detail.emoji_list, row)
        {
            self.composer_shows(cx);
        }
    }

    /// The keys of the "/" list: Enter with no row chosen sends what was typed ([`Root::slash_nav`]), or does it where it
    /// is a command the box does itself.
    pub(super) fn slash_key(&mut self, nav: Nav, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.detail_ref().is_some_and(|d| d.slash_list.highlighted().is_some());
        if nav == Nav::Enter && !chosen && trial::take_command(self, window, cx) {
            return;
        }
        self.slash_nav(nav, cx);
    }

    /// gasho-web's: no row is chosen until ↑↓ (or the pointer) choose one. Enter puts the chosen row, and sends what was
    /// typed while none is, since Claude Code's own commands (/review, /help) are not in the list. Tab puts the chosen
    /// row, or the first.
    pub(super) fn slash_nav(&mut self, nav: Nav, cx: &mut Context<Self>) {
        let Some(found) = self.slash_matches(cx).map(|m| m.found) else {
            return;
        };
        let query = slash::query(self.message_box(cx).read(cx).text()).map(str::to_owned);
        let Some(detail) = self.detail_mut() else {
            return;
        };
        match press(&mut detail.slash_list, query, found.len(), nav) {
            Outcome::Moved(row) => composer::scroll_to_suggestion(&detail.slash_scroll, row),
            Outcome::Picked(row) => {
                if let Some((skill, _)) = found.get(row) {
                    self.pick_skill(skill, cx);
                }
                return;
            }
            Outcome::Ignored if nav == Nav::Enter => {
                self.send_input(cx);
                return;
            }
            Outcome::Closed | Outcome::Ignored => {}
        }
        self.composer_shows(cx);
    }

    pub(super) fn hover_slash(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut()
            && palette::point_at(&mut detail.slash_list, row)
        {
            self.composer_shows(cx);
        }
    }
}
