// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What opens over the whole window as a view of its own, as the 端末 screen is ([`super::devices::DevicesView`]): the
//! command palette, the clone palette and the dialogs, with what is typed and picked in them. It stays as long as the
//! window, and [`super::parts::Shell`] draws it while something of it is open. The launch form's dialog is a view of its
//! own ([`super::launcher::LaunchFormView`]), and a plugin's detail is drawn by [`super::parts::Parts`]. What had the
//! focus as they opened, and the focus of the controls, which the launch forms have too, are [`Root`]'s.

use std::ops::Index;

use gasho_gpui::selectable_list::{SelectableList, Start};
use gpui::{AnyElement, App, Context, Empty, Entity, ListState, Render, WeakEntity, Window, div, prelude::*};

use super::dialogs::{self, Confirming, Dialog};
use super::input::{Placeholder, TextInput};
use super::{
    CLONE_QUERY, FORK_NAME, Live, NAMES_REPLACE, NAMES_SEARCH, PALETTE, REACTION_NAME, Root, SESSION_NAME, Screen,
    WORKTREE_NAME, clone_palette, palette, reactions, touch, worktree,
};

pub(super) const OVERLAY_FIELDS: [usize; 8] = [
    PALETTE,
    WORKTREE_NAME,
    NAMES_SEARCH,
    NAMES_REPLACE,
    REACTION_NAME,
    FORK_NAME,
    SESSION_NAME,
    CLONE_QUERY,
];

/// The fields of the palettes and the dialogs, by their places in [`OVERLAY_FIELDS`].
pub(super) struct OverlayFields([Entity<TextInput>; OVERLAY_FIELDS.len()]);

impl Index<usize> for OverlayFields {
    type Output = Entity<TextInput>;

    fn index(&self, field: usize) -> &Entity<TextInput> {
        let at = OVERLAY_FIELDS.iter().position(|&index| index == field);
        &self.0[at.expect("a field of a palette or a dialog")]
    }
}

#[cfg(all(test, target_os = "linux"))]
impl OverlayFields {
    pub(super) fn iter(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        self.0.iter()
    }

    #[cfg(feature = "canary")]
    pub(super) fn replace(&mut self, field: usize, by: Entity<TextInput>) {
        let at = OVERLAY_FIELDS.iter().position(|&index| index == field);
        self.0[at.expect("a field of a palette or a dialog")] = by;
    }
}

pub(super) struct OverlayHost {
    root: WeakEntity<Root>,
    /// The dialog open over the screen, the clone palette among them.
    pub(super) dialog: Option<Dialog>,
    /// How many dialogs were opened: which of them `dialog` is.
    pub(super) opened: usize,
    /// What draws `dialog` where it asks to confirm, once one has.
    pub(super) confirming: Option<Confirming>,
    /// The rows of the open command palette, by what is searched for.
    pub(super) palette: Option<SelectableList<String>>,
    pub(super) palette_scroll: ListState,
    /// ↑↓ moved the palette's row: the list scrolls it into view.
    pub(super) palette_follow: bool,
    pub(super) fields: OverlayFields,
}

impl OverlayHost {
    pub(super) fn new(root: WeakEntity<Root>, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            dialog: None,
            opened: 0,
            confirming: None,
            palette: None,
            palette_scroll: palette::scroll(),
            palette_follow: false,
            fields: OverlayFields(OVERLAY_FIELDS.map(|index| cx.new(|cx| overlay_field(index, cx)))),
        }
    }

    /// Whether there is something of it to draw.
    pub(super) fn open(&self) -> bool {
        self.palette.is_some() || !matches!(self.dialog, None | Some(Dialog::PluginDetail(_)))
    }

    /// Closes all of it and forgets what is typed in it: another registration signs in, or none.
    pub(super) fn reset(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        self.palette = None;
        for field in &self.fields.0 {
            field.update(cx, |field, cx| field.set_text("", cx));
        }
        cx.notify();
    }

    /// Until a field of theirs is touched, on a device used by touch, the keyboard is not up for it.
    pub(super) fn untouched(&self, cx: &mut App) {
        for field in &self.fields.0 {
            field.update(cx, |input, _| input.set_touched(false));
        }
    }

    /// Opens the command palette at its first row.
    pub(super) fn open_palette(&mut self) {
        self.palette = Some(SelectableList::new(Start::First, String::new(), 0));
        self.palette_scroll = palette::scroll();
    }

    /// Has the open palette offer the `rows` rows `query` finds, scrolled to the first of them as it is a new one.
    pub(super) fn palette_shows(&mut self, query: String, rows: usize) -> Option<&mut SelectableList<String>> {
        let list = self.palette.as_mut()?;
        if list.show(query, rows) {
            self.palette_scroll = palette::scroll();
        }
        Some(list)
    }

    /// Draws what is open. [`Root`] reads nothing of this view here, which is being drawn: what it needs is handed to it.
    fn draw(&mut self, root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> AnyElement {
        root.parts.overlay_drawn();
        // Here, as what is typed in a dialog draws it alone.
        if let Some(dialog) = &self.dialog {
            root.sync_controls_of(dialog, &self.fields, cx);
        }
        let follow = std::mem::take(&mut self.palette_follow);
        let (Screen::Connected(live), Some(connected)) = (&root.screen, root.connection.connected()) else {
            return Empty.into_any_element();
        };
        let room = touch::room(window);
        let modal = match &mut self.dialog {
            Some(Dialog::ClonePalette(d)) => Some(clone_palette::render(
                live,
                d,
                &self.fields[CLONE_QUERY],
                room,
                &root.parts.modal_motion,
                cx,
            )),
            // [`super::parts::Shell`] draws it over the screen ([`super::parts::Parts::plugin_detail`]).
            Some(Dialog::PluginDetail(_)) | None => None,
            Some(dialog) if dialog.confirms() => {
                (self.confirming.as_ref()).map(|confirming| confirming.host.clone().into_any_element())
            }
            Some(dialog) => Some(dialogs::render(
                live,
                &connected.server,
                dialog,
                &self.fields,
                &root.dialog_focus,
                &root.parts.modal_motion,
                cx,
            )),
        };
        let palette = self.palette.is_some().then(|| {
            let lists = root.lists(live, cx);
            let palette = lists.palette(root, live, cx);
            let query = self.fields[PALETTE].read(cx).text().to_owned();
            let found = palette.found(&query);
            let active = self
                .palette_shows(query, found.len())
                .and_then(|list| list.highlighted());
            palette::render(
                palette.entries.clone(),
                found,
                active.unwrap_or_default(),
                self.fields[PALETTE].clone(),
                &self.palette_scroll,
                follow,
                room,
                &root.parts.palette_motion,
                cx,
            )
        });
        div().size_full().children(modal).children(palette).into_any_element()
    }
}

impl Render for OverlayHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::parts::drawn::count(cx.entity_id());
        let root = self.root.clone();
        root.update(cx, |root, cx| self.draw(root, window, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

fn overlay_field(index: usize, cx: &mut Context<TextInput>) -> TextInput {
    let placeholder = match index {
        PALETTE => Placeholder::Text("app-palette-search"),
        NAMES_SEARCH => "feat/".into(),
        REACTION_NAME => Placeholder::Text("app-reaction-name"),
        _ => "".into(),
    };
    let field = TextInput::new(false, "", placeholder, cx);
    match index {
        PALETTE => field.bare(),
        CLONE_QUERY => field.palette_box(),
        WORKTREE_NAME | SESSION_NAME => field.max_len(worktree::MAX_NAME),
        FORK_NAME => field.max_chars(dialogs::session_fork::MAX_SESSION_NAME),
        REACTION_NAME => field.form().max_chars(reactions::MAX_NAME),
        _ => field,
    }
}

impl Live {
    /// The dialog open over the screen.
    pub(super) fn dialog<'a>(&self, cx: &'a App) -> Option<&'a Dialog> {
        self.overlay.read(cx).dialog.as_ref()
    }

    pub(super) fn show_dialog(&self, dialog: Dialog, cx: &mut App) {
        let mut overlay = self.overlay.as_mut(cx);
        overlay.opened += 1;
        overlay.dialog = Some(dialog);
    }

    /// Closes the dialog, whatever it waits for ([`Root::close_modal`] leaves one that waits).
    pub(super) fn drop_dialog(&self, cx: &mut App) {
        self.overlay.as_mut(cx).dialog = None;
    }
}

impl Root {
    pub(super) fn palette_open(&self, cx: &App) -> bool {
        self.overlay.read(cx).palette.is_some()
    }

    pub(super) fn drop_palette(&self, cx: &mut App) {
        self.overlay.as_mut(cx).palette = None;
    }
}

#[cfg(all(test, target_os = "linux"))]
mod view_tests;
