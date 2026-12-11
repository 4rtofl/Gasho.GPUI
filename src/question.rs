//! The answers to an AskUserQuestion as they are being written: the options picked and the text of each question,
//! apart from the screen that shows them.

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
    text: String,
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

    /// Picks the option, or unpicks it when it is picked. Picking one of a question that is not multiSelect unpicks
    /// the other. A question or an option that is not there changes nothing.
    pub fn toggle(&mut self, question: usize, option: usize) {
        let Some(asked) = self.questions.get_mut(question) else {
            return;
        };
        if option >= asked.options {
            return;
        }
        match asked.picked.binary_search(&option) {
            Ok(at) => {
                asked.picked.remove(at);
            }
            Err(_) if !asked.multi_select => asked.picked = vec![option],
            Err(at) => asked.picked.insert(at, option),
        }
    }

    pub fn is_picked(&self, question: usize, option: usize) -> bool {
        self.questions.get(question).is_some_and(|q| q.picked.contains(&option))
    }

    pub fn picked(&self, question: usize) -> &[usize] {
        self.questions.get(question).map_or(&[], |q| &q.picked)
    }

    pub fn set_text(&mut self, question: usize, text: &str) {
        if let Some(asked) = self.questions.get_mut(question)
            && asked.text != text
        {
            asked.text = text.to_owned();
        }
    }

    /// Whether every question has an option picked or something written, and there is a question.
    pub fn is_complete(&self) -> bool {
        !self.questions.is_empty()
            && self
                .questions
                .iter()
                .all(|q| !q.picked.is_empty() || !q.text.trim().is_empty())
    }

    /// One answer per question, in order, the text trimmed and left out when empty.
    pub fn answers(&self) -> Vec<QuestionAnswer> {
        self.questions
            .iter()
            .map(|q| QuestionAnswer {
                picked: q.picked.clone(),
                text: Some(q.text.trim().to_owned()).filter(|t| !t.is_empty()),
            })
            .collect()
    }
}
