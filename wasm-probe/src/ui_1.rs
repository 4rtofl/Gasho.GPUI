// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The probe's views as plugin API 2.0 has them (interface ui, with the parts of revision 1).
use crate::exports::gasho::plugin::ui;
use crate::gasho::plugin::parts::{
    Align, Button, ButtonStyle, Direction, EventValue, FieldValue, Gap, Node, Part, Stack, Text, TextStyle, Tone, Tree,
    UiEvent,
};
use crate::gasho::plugin::types::{PluginError, Session, Worktree};
use crate::gasho::plugin::ui_types::{Screen, ViewContext};
use crate::{Drawing, Line, Probe, View};

fn text(t: String) -> Node {
    Node {
        part: Part::Text(Text {
            text: t,
            style: TextStyle::Normal,
            tone: Tone::Neutral,
            max_lines: None,
            selectable: false,
        }),
        key: None,
    }
}

fn column(children: Vec<u32>) -> Node {
    Node {
        part: Part::Stack(Stack {
            direction: Direction::Column,
            gap: Gap::Small,
            align: Align::Stretch,
            spread: false,
            children,
        }),
        key: None,
    }
}

fn line(line: Line) -> Node {
    match line {
        Line::Text(t) => text(t),
        Line::Button { label, action, key } => Node {
            part: Part::Button(Button {
                label: label.into(),
                action: action.into(),
                style: ButtonStyle::Primary,
                icon: None,
                disabled: false,
                confirm: None,
            }),
            key: Some(key.into()),
        },
    }
}

fn value_text(v: &EventValue) -> String {
    match v {
        EventValue::None => "none".into(),
        EventValue::Text(t) => t.clone(),
        EventValue::Flag(f) => f.to_string(),
        EventValue::Form(fields) => fields
            .iter()
            .map(|(k, v)| match v {
                FieldValue::Text(t) => format!("{k}={t}"),
                FieldValue::Flag(f) => format!("{k}={f}"),
            })
            .collect::<Vec<_>>()
            .join("&"),
        _ => "other".into(),
    }
}

impl ui::GuestView for View {
    fn new(instance: String, context: ViewContext) -> Self {
        View::opened(instance, context)
    }

    fn render(&self) -> Tree {
        let nodes = match self.draws() {
            Drawing::Lines(lines) => {
                let mut nodes: Vec<Node> = lines.into_iter().map(line).collect();
                nodes.push(column((0..nodes.len() as u32).collect()));
                nodes
            }
            Drawing::Bad => vec![column(vec![1]), text("a".into())],
        };
        Tree { nodes }
    }

    async fn handle(&self, event: UiEvent, screen: Screen) -> Result<(), PluginError> {
        let value = value_text(&event.value);
        self.does(&event.action, event.key, value, &screen).await
    }
}

impl ui::Guest for Probe {
    type View = View;

    fn contributions(_place: String, _session: Option<Session>, _worktree: Option<Worktree>) -> Tree {
        Tree { nodes: Vec::new() }
    }

    async fn contribution_event(_place: String, event: UiEvent, screen: Screen) -> Result<(), PluginError> {
        screen.toast(&event.action);
        Ok(())
    }
}
