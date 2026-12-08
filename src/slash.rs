//! The "/" list of the message box, as gasho-web's `lib/slash.ts` has it: while the text is "/" and the start of a
//! name, the skills and custom commands of the session's Claude Code that the name could be.

use crate::state::SkillInfo;

/// What follows the "/" while the text is still a command's name (nothing after it yet); `None` for other texts.
pub fn query(text: &str) -> Option<&str> {
    let name = text.strip_prefix('/')?;
    (!name.contains(char::is_whitespace)).then_some(name)
}

/// A skill the typed name could be, and where in its name the typed text is (to underline it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match<'a> {
    pub skill: &'a SkillInfo,
    pub at: usize,
}

/// The skills whose name starts with the typed text, then those with a part of their name that does (after ":", "_"
/// or "-": "review" finds "impl-review"), then those that have it anywhere in their name. Case is ignored. Each group
/// is in the order of the names after their last ":", so that a plugin's skills sit among the others.
pub fn matches<'a>(skills: &'a [SkillInfo], query: &str) -> Vec<Match<'a>> {
    let q = query.to_lowercase();
    let mut found: Vec<(u8, Match<'a>)> = skills
        .iter()
        .filter_map(|skill| {
            let name = skill.name.to_lowercase();
            if name.starts_with(&q) {
                return Some((0, Match { skill, at: 0 }));
            }
            let after_separator = name
                .match_indices([':', '_', '-'])
                .map(|(at, _)| at + 1)
                .find(|&at| name[at..].starts_with(&q));
            if let Some(at) = after_separator {
                return Some((1, Match { skill, at }));
            }
            name.find(&q).map(|at| (2, Match { skill, at }))
        })
        .collect();
    let order = |s: &SkillInfo| {
        let short = s.name.rsplit(':').next().unwrap_or(&s.name).to_owned();
        (short, s.name.clone())
    };
    found.sort_by(|(ra, a), (rb, b)| ra.cmp(rb).then_with(|| order(a.skill).cmp(&order(b.skill))));
    found.into_iter().map(|(_, m)| m).collect()
}

/// The text once `skill` is picked: its name after "/", and a space to write on after it.
pub fn complete(skill: &SkillInfo) -> String {
    format!("/{} ", skill.name)
}
