// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the person looks for and picks in the list of a `picker`, from when it opens until it closes: which of its
//! options are found, which one Enter picks, and what was checked since. Its options may be others with each tree.

use super::{Picker, PickerOption};
use crate::palette::fold;

/// What Enter picks in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pointed {
    /// The option of this value.
    Option(String),
    /// What was typed, which none of the options is called: it is made.
    New(String),
}

/// The list of a picker while it is open.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Picking {
    /// The values as they were first given since it opened, and whether each was checked then.
    first: Vec<(String, bool)>,
    /// Those the person checked or unchecked.
    changed: Vec<(String, bool)>,
    /// What is typed in its search box.
    query: String,
    /// The text its part gave the options for.
    answered: String,
    /// The text its part took, whose options come with its next tree.
    taken: Option<String>,
    /// The option the keys are at: none for the first there is.
    at: Option<Pointed>,
}

fn of<'a>(list: &'a [(String, bool)], value: &str) -> Option<&'a bool> {
    list.iter().find(|(of, _)| of == value).map(|(_, on)| on)
}

/// Whether these are the same values, in whatever order.
fn same(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().all(|value| b.contains(value))
}

impl Picking {
    /// The list of `picker` opens with `checked`, the values checked in it now.
    pub fn new(picker: &Picker, checked: Vec<String>) -> Self {
        let mut picking = Self {
            first: checked.into_iter().map(|value| (value, true)).collect(),
            ..Self::default()
        };
        for option in &picker.options {
            if of(&picking.first, &option.value).is_none() {
                picking.first.push((option.value.clone(), false));
            }
        }
        picking
    }

    /// Its part gives `picker` now: the options read since it opened count as they are given first. `last`: it was asked
    /// for after what its part took last.
    pub fn follow(&mut self, picker: &Picker, last: bool) {
        for option in &picker.options {
            if of(&self.first, &option.value).is_none() {
                self.first.push((option.value.clone(), option.checked));
            }
        }
        if last && let Some(text) = self.taken.take() {
            self.answered = text;
        }
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    /// `text` is typed in the search box: whether that is another than before.
    pub fn look_for(&mut self, text: &str) -> bool {
        if self.query == text {
            return false;
        }
        self.query = text.to_owned();
        self.at = None;
        true
    }

    /// Its part took the search for `text`: its options come with its next tree.
    pub fn took(&mut self, text: String) {
        self.taken = Some(text);
    }

    /// Whether its options are those of what is typed now: before that, Enter picks none.
    pub fn settled(&self, picker: &Picker) -> bool {
        picker.on_search.is_none() || (self.answered == self.query && self.taken.is_none() && !picker.busy)
    }

    /// Whether `value` is checked.
    pub fn is_checked(&self, value: &str) -> bool {
        (of(&self.changed, value).or_else(|| of(&self.first, value))).is_some_and(|on| *on)
    }

    /// The values checked, those that are no longer among the options too.
    pub fn checked(&self) -> Vec<String> {
        let changed = (self.changed.iter()).filter(|(value, _)| of(&self.first, value).is_none());
        (self.first.iter().chain(changed))
            .filter(|(value, _)| self.is_checked(value))
            .map(|(value, _)| value.clone())
            .collect()
    }

    /// Whether others are checked than at first.
    pub fn is_changed(&self) -> bool {
        let first: Vec<_> = (self.first.iter().filter(|(_, on)| *on))
            .map(|(value, _)| value.clone())
            .collect();
        !same(&self.checked(), &first)
    }

    /// Checks `value`, or unchecks it.
    pub fn toggle(&mut self, value: &str) {
        let on = !self.is_checked(value);
        match self.changed.iter_mut().find(|(of, _)| of == value) {
            Some((_, was)) => *was = on,
            None => self.changed.push((value.to_owned(), on)),
        }
    }

    /// The options that what is typed finds: all that its part gives, where that searches itself.
    pub fn found<'a>(&self, picker: &'a Picker) -> Vec<&'a PickerOption> {
        let looked = fold(&self.query);
        let looked = looked.trim();
        let has = |text: &str| fold(text).contains(looked);
        (picker.options.iter())
            .filter(|option| {
                picker.on_search.is_some()
                    || looked.is_empty()
                    || has(&option.label)
                    || option.hint.as_deref().is_some_and(has)
            })
            .collect()
    }

    /// The name that is offered to be made: what is typed, where no option is called that.
    pub fn creates(&self, picker: &Picker) -> Option<&str> {
        let name = self.query.trim();
        picker.on_create.as_ref()?;
        let plain = |text: &str| fold(text).trim().to_owned();
        let called = |option: &PickerOption| plain(&option.label) == plain(name);
        (!name.is_empty() && self.settled(picker) && !picker.options.iter().any(called)).then_some(name)
    }

    /// What can be picked, in the order it is listed.
    fn targets(&self, picker: &Picker) -> Vec<Pointed> {
        let found = self.found(picker);
        let options =
            (found.iter().filter(|option| !option.disabled)).map(|option| Pointed::Option(option.value.clone()));
        let new = self.creates(picker).map(|name| Pointed::New(name.to_owned()));
        options.chain(new).collect()
    }

    /// What the keys are at: the first there is, unless they or the mouse went to another that is still there.
    pub fn pointed(&self, picker: &Picker) -> Option<Pointed> {
        let targets = self.targets(picker);
        let at = self.at.as_ref().filter(|at| targets.contains(at)).cloned();
        at.or_else(|| targets.into_iter().next())
    }

    /// The keys are at `target` now.
    pub fn point(&mut self, target: Pointed) {
        self.at = Some(target);
    }

    /// The keys go on by one, or `back`, round from the last to the first.
    pub fn step(&mut self, picker: &Picker, back: bool) {
        let targets = self.targets(picker);
        let Some(now) = self.pointed(picker) else { return };
        let at = targets.iter().position(|target| *target == now).unwrap_or_default();
        let by = if back { targets.len() - 1 } else { 1 };
        self.at = targets.get((at + by) % targets.len()).cloned();
    }
}
