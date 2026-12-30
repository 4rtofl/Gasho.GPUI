// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The answers to an AskUserQuestion as they are being written, apart from the screen that shows them: for each
//! question, the options chosen and the answer written in one's own words (gasho-web's `Choice`), and whether that one
//! is chosen. A question that takes one answer takes an option or the words, not both.

use crate::state::{AskedQuestion, QuestionAnswer};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QuestionDraft {
    questions: Vec<Asked>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Asked {
    options: usize,
    multi_select: bool,
    /// In ascending order, each once; at most one unless `multi_select`.
    picked: Vec<usize>,
    /// The answer written is chosen (gasho-web's `other`).
    other: bool,
    text: String,
}

impl Asked {
    /// The answer to send (`answerOf`): none while nothing is chosen.
    fn answer(&self) -> Option<QuestionAnswer> {
        let text = if self.other { self.text.trim() } else { "" };
        (!self.picked.is_empty() || !text.is_empty()).then(|| QuestionAnswer {
            picked: self.picked.clone(),
            text: Some(text.to_owned()).filter(|t| !t.is_empty()),
        })
    }
}

impl QuestionDraft {
    pub fn new(questions: &[AskedQuestion]) -> Self {
        Self {
            questions: questions
                .iter()
                .map(|q| Asked {
                    options: q.options.len(),
                    multi_select: q.multi_select,
                    ..Asked::default()
                })
                .collect(),
        }
    }

    /// Chooses the option (`pick`): of a question that takes one, it alone, the answer written no more; of one that
    /// takes several, it as well, or no more when it was. A question or an option that is not there changes nothing.
    pub fn pick(&mut self, question: usize, option: usize) {
        let Some(asked) = self.questions.get_mut(question).filter(|asked| option < asked.options) else {
            return;
        };
        if !asked.multi_select {
            asked.picked = vec![option];
            asked.other = false;
            return;
        }
        match asked.picked.binary_search(&option) {
            Ok(at) => {
                asked.picked.remove(at);
            }
            Err(at) => asked.picked.insert(at, option),
        }
    }

    /// Chooses a question's choice `at`, as its radio button or checkbox is pressed: its option ([`Self::pick`]), or
    /// right past them the answer written, which one that takes several no more takes when it did.
    pub fn choose(&mut self, question: usize, at: usize) {
        let Some(asked) = self.questions.get(question) else {
            return;
        };
        if at < asked.options {
            self.pick(question, at);
        } else if at == asked.options {
            let on = !(asked.multi_select && asked.other);
            self.choose_other(question, on);
        }
    }

    /// Whether a question takes several answers (`multiSelect`).
    pub fn takes_several(&self, question: usize) -> bool {
        self.questions.get(question).is_some_and(|q| q.multi_select)
    }

    /// Chooses the answer written, or no more (`chooseOther`): of a question that takes one, in place of its option.
    pub fn choose_other(&mut self, question: usize, on: bool) {
        if let Some(asked) = self.questions.get_mut(question) {
            asked.other = on;
            if on && !asked.multi_select {
                asked.picked.clear();
            }
        }
    }

    pub fn is_picked(&self, question: usize, option: usize) -> bool {
        self.questions.get(question).is_some_and(|q| q.picked.contains(&option))
    }

    pub fn picked(&self, question: usize) -> &[usize] {
        self.questions.get(question).map_or(&[], |q| &q.picked)
    }

    /// Whether the answer written is chosen.
    pub fn is_other(&self, question: usize) -> bool {
        self.questions.get(question).is_some_and(|q| q.other)
    }

    /// The answer as it is written: something written chooses it (of a question that takes one, in place of its
    /// option); erased, it stays chosen or not as it was.
    pub fn set_text(&mut self, question: usize, text: &str) {
        let Some(asked) = self.questions.get_mut(question) else {
            return;
        };
        text.clone_into(&mut asked.text);
        if !text.trim().is_empty() {
            asked.other = true;
            if !asked.multi_select {
                asked.picked.clear();
            }
        }
    }

    /// How many questions have an answer.
    pub fn answered(&self) -> usize {
        self.questions.iter().filter(|q| q.answer().is_some()).count()
    }

    /// Whether every question has an answer, and there is a question.
    pub fn is_complete(&self) -> bool {
        self.answers().is_some()
    }

    /// One answer per question, in order, once every question has one: the options chosen, and the answer written
    /// when it is chosen (trimmed, left out when empty).
    pub fn answers(&self) -> Option<Vec<QuestionAnswer>> {
        let answers = self.questions.iter().map(Asked::answer).collect::<Option<Vec<_>>>()?;
        (!answers.is_empty()).then_some(answers)
    }
}
