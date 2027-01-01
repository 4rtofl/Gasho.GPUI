// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What of a card goes beside what (4rtofl/Gasho.Epic#1460): the parts right in it in groups, its picture apart from
//! the rest, and how wide each side is.

use g2rusl::Tree;
use g2rusl::tree::{Card, Look, NodeId, Part, SeriesKind, Shape};

use super::scene;

/// A card at least this wide has its picture at the left of the rest, or without one its sliders in two columns.
pub const WIDE: f32 = 540.;
/// The room between the picture and the rest, and how much wider the picture is.
pub const BESIDE: f32 = 26.;
const PICTURE: f32 = 1.22;
/// The room between two columns of sliders.
pub const COLUMNS: f32 = 32.;

/// What a group of parts is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Drawings, scenes and plots: at the left where there is room.
    Picture,
    /// Values, large.
    Values,
    Sliders,
    /// The buttons that send, and the one that puts the values back.
    Actions,
    /// A part with a frame of its own.
    Framed,
    /// Small words.
    Notes,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub kind: Kind,
    pub nodes: Vec<NodeId>,
}

/// The card at the root of `tree`.
pub fn card(tree: &Tree) -> Option<&Card> {
    match &tree.root()?.part {
        Part::Card(card) => Some(card),
        _ => None,
    }
}

fn part(tree: &Tree, id: NodeId) -> Option<&Part> {
    tree.node(id).map(|node| &node.part)
}

/// The values of `id`, when it is one or a stack of them alone.
pub fn values(tree: &Tree, id: NodeId) -> Option<Vec<NodeId>> {
    match part(tree, id)? {
        Part::Value(_) => Some(vec![id]),
        Part::Stack(stack)
            if !stack.children.is_empty()
                && (stack.children.iter()).all(|child| matches!(part(tree, *child), Some(Part::Value(_)))) =>
        {
            Some(stack.children.clone())
        }
        _ => None,
    }
}

fn kind(tree: &Tree, id: NodeId) -> Option<Kind> {
    if values(tree, id).is_some() {
        return Some(Kind::Values);
    }
    Some(match part(tree, id)? {
        Part::Divider => return None,
        Part::Canvas(_) | Part::Scene(_) | Part::Plot(_) => Kind::Picture,
        Part::Slider(_) => Kind::Sliders,
        Part::Send(_) | Part::Reset(_) => Kind::Actions,
        Part::Callout(_) | Part::Disclosure(_) => Kind::Framed,
        Part::Text(text) if text.style == Look::Small => Kind::Notes,
        _ => Kind::Other,
    })
}

/// The parts right in the card, those of a kind beside each other together. The lines between them are left out: the
/// room between the groups sets them apart.
pub fn groups(tree: &Tree) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for &id in card(tree).map_or(&[][..], |card| &card.children) {
        let Some(kind) = kind(tree, id) else { continue };
        match groups.last_mut() {
            Some(last) if last.kind == kind && !matches!(kind, Kind::Values | Kind::Framed) => last.nodes.push(id),
            _ => groups.push(Group { kind, nodes: vec![id] }),
        }
    }
    groups
}

/// How wide the picture and the rest beside it are in a card of `room`.
pub fn beside(room: f32) -> (f32, f32) {
    let rest = (room - BESIDE).max(0.) / (PICTURE + 1.);
    (rest * PICTURE, rest)
}

/// How far down its column, `column` high, the picture beside the rest is, `picture` high: in the middle, or in a column
/// much higher than it is, at the top, and then where it is seen as the card is scrolled past, `edge` from the edges of
/// what is `seen` of the column (from and to, from its top). One higher than that stays once its end was seen.
pub fn picture_top(column: f32, picture: f32, seen: (f32, f32), edge: f32) -> f32 {
    /// How much higher the column is where the picture is no longer in the middle.
    const HIGHER: f32 = 300.;
    let room = (column - picture).max(0.);
    if room <= HIGHER {
        return room / 2.;
    }
    (seen.0 + edge).min(seen.1 - edge - picture).clamp(0., room)
}

/// The room between a slider and its value.
pub const SLIDER_VALUE: f32 = 18.;

/// How many bars a slider has in `room`, beside its value, which is up to `value` wide: each is 7px wide with the room
/// after it.
pub fn bars(room: f32, value: f32) -> usize {
    /// The least room of the value: a short one leaves the bars as many as beside others.
    const VALUE: f32 = 60.;
    (((room - SLIDER_VALUE - value.max(VALUE) + 4.) / 7.).max(0.) as usize).clamp(12, 36)
}

/// How wide each of what is slid or written in is in a row of `room`: two beside each other where there is room for
/// them, or the row's own beside a picture.
pub fn each(room: f32, beside_picture: bool) -> f32 {
    const BETWEEN: f32 = 24.;
    const LEAST: f32 = 150.;
    let half = (room - BETWEEN) / 2.;
    if beside_picture || half < LEAST { room } else { half }
}

/// The least a value takes beside others, its figures `figures` wide: its label goes on as many lines as it takes, but
/// no word of it is cut.
pub fn value_room(label: &str, figures: f32) -> f32 {
    /// The size of the label.
    const LABEL: f32 = 13.;
    let words = label.split(|c: char| !c.is_ascii_graphic());
    let longest = words.map(str::len).max().unwrap_or_default() as f32 * 0.62;
    figures.max(longest.max(3.) * LABEL)
}

/// The size of a value, by how many are beside it: large in a wide card, smaller beside a picture, and again where the
/// card is narrow.
pub fn value_size(count: usize, beside_picture: bool, narrow: bool) -> f32 {
    let sizes = match (beside_picture, narrow) {
        (true, _) => [44., 30., 22.],
        (false, true) => [42., 32., 24.],
        (false, false) => [52., 40., 28.],
    };
    sizes[count.clamp(1, 3) - 1]
}

/// How large a value is written, and how wide that is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figures {
    pub size: f32,
    /// The size of its units.
    pub unit: f32,
    pub wide: f32,
}

/// A unit's size to its value's.
pub const UNIT: f32 = 0.44;

/// A value of `size`, smaller where it would go out of `room`: `numbers` is how wide its numbers and the room around its
/// units are to its size, `units` how wide its units are to theirs.
pub fn figures(numbers: f32, units: f32, size: f32, room: f32) -> Figures {
    /// The least of either, as large as a card's smallest words.
    const LEAST: f32 = 12.;
    let mut fits = room / (numbers + units * UNIT).max(1.);
    if fits * UNIT < LEAST && units > 0. {
        fits = (room - units * LEAST) / numbers.max(0.1);
    }
    let size = size.min(fits).max(LEAST);
    // Smaller than that, a unit is only where the smallest value leaves it no more room.
    let left = (room - size * numbers) / units.max(0.1);
    let unit = (size * UNIT).max(LEAST.min(left));
    Figures {
        size,
        unit,
        wide: size * numbers + unit * units,
    }
}

/// The presses of a drawing, in the order they are drawn.
fn presses(shapes: &[Shape], out: &mut Vec<g2rusl::tree::Press>) {
    for shape in shapes {
        out.extend(shape.press.clone());
        if let g2rusl::tree::Form::Group { shapes, .. } = &shape.form {
            presses(shapes, out);
        }
    }
}

/// Whether `a` and `b` are drawn alike but for what moves on its own: the drawings, the solids, the plots and the
/// figures of the values, which are drawn over the conversation. While they are, the conversation need not be drawn again.
pub fn alike(a: &Tree, b: &Tree) -> bool {
    a.nodes.len() == b.nodes.len()
        && a.nodes.iter().zip(&b.nodes).all(|(a, b)| match (&a.part, &b.part) {
            (Part::Canvas(a), Part::Canvas(b)) => {
                let (mut on, mut of) = (Vec::new(), Vec::new());
                presses(&a.shapes, &mut on);
                presses(&b.shapes, &mut of);
                a.width == b.width && a.height == b.height && a.label == b.label && a.omitted == b.omitted && on == of
            }
            (Part::Scene(a), Part::Scene(b)) => {
                a.width == b.width
                    && a.height == b.height
                    && a.label == b.label
                    && a.omitted == b.omitted
                    && scene::presses(a) == scene::presses(b)
            }
            (Part::Plot(a), Part::Plot(b)) => {
                a.height == b.height
                    && a.label == b.label
                    && a.omitted == b.omitted
                    && a.series.len() == b.series.len()
                    && (a.series.iter().zip(&b.series)).all(|(a, b)| {
                        // Bars that lie down are laid out with the rest.
                        let still = a.kind != SeriesKind::Row || a.points == b.points;
                        still
                            && a.kind == b.kind
                            && a.label == b.label
                            && a.color == b.color
                            && a.points.len() == b.points.len()
                    })
            }
            (Part::Value(a), Part::Value(b)) => {
                a.label == b.label
                    && a.note == b.note
                    && a.tone == b.tone
                    && a.text.chars().count() == b.text.chars().count()
            }
            (a, b) => a == b,
        })
}
