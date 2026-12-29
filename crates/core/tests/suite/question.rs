// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::question::QuestionDraft;
use gasho_gpui_core::state::{AskedOption, AskedQuestion, QuestionAnswer};

fn question(options: usize, multi_select: bool) -> AskedQuestion {
    AskedQuestion {
        question: "Which?".into(),
        header: None,
        options: (0..options)
            .map(|i| AskedOption {
                label: format!("option {i}"),
                description: None,
                preview: None,
            })
            .collect(),
        multi_select,
    }
}

fn answer(picked: &[usize], text: Option<&str>) -> QuestionAnswer {
    QuestionAnswer {
        picked: picked.to_vec(),
        text: text.map(Into::into),
    }
}

// gasho-web's radio buttons: the option chosen last is the one, and choosing it again keeps it.
#[test]
fn a_single_choice_keeps_the_option_chosen_last() {
    let mut draft = QuestionDraft::new(&[question(3, false)]);
    draft.pick(0, 1);
    assert_eq!(draft.picked(0), [1]);
    draft.pick(0, 2);
    assert_eq!(draft.picked(0), [2]);
    assert!(!draft.is_picked(0, 1) && draft.is_picked(0, 2));
    draft.pick(0, 2);
    assert_eq!(draft.picked(0), [2]);
}

#[test]
fn a_multiple_choice_toggles_each_option_in_ascending_order_once() {
    let mut draft = QuestionDraft::new(&[question(4, true)]);
    for option in [3, 0, 2] {
        draft.pick(0, option);
    }
    assert_eq!(draft.picked(0), [0, 2, 3]);
    draft.pick(0, 2);
    assert_eq!(draft.picked(0), [0, 3]);
    draft.pick(0, 1);
    draft.pick(0, 1);
    draft.pick(0, 1);
    assert_eq!(draft.picked(0), [0, 1, 3]);
}

// gasho-web's `pick`, `chooseOther` and the field's `onChange`: a question that takes one answer takes an option or
// the words written, whichever was chosen last, and sends only that one.
#[test]
fn a_single_choice_takes_an_option_or_the_words_written_not_both() {
    let mut draft = QuestionDraft::new(&[question(2, false)]);
    draft.pick(0, 1);
    draft.set_text(0, "my own");
    assert!(draft.picked(0).is_empty(), "writing unpicks the option");
    assert!(draft.is_other(0));
    assert_eq!(draft.answers().unwrap(), [answer(&[], Some("my own"))]);

    draft.pick(0, 0);
    assert!(!draft.is_other(0), "an option unchooses the words");
    assert_eq!(
        draft.answers().unwrap(),
        [answer(&[0], None)],
        "the words stay written, unsent"
    );

    draft.choose_other(0, true);
    assert!(draft.picked(0).is_empty());
    assert_eq!(draft.answers().unwrap(), [answer(&[], Some("my own"))]);

    // Erased, the words stay chosen: nothing is answered.
    draft.set_text(0, "  ");
    assert!(draft.is_other(0));
    assert_eq!(draft.answers(), None);
}

// One that takes several takes the words besides its options.
#[test]
fn a_multiple_choice_takes_the_words_written_besides_its_options() {
    let mut draft = QuestionDraft::new(&[question(2, true)]);
    draft.pick(0, 1);
    draft.set_text(0, "  and this \n");
    assert_eq!(draft.answers().unwrap(), [answer(&[1], Some("and this"))]);
    draft.choose_other(0, false);
    assert_eq!(
        draft.answers().unwrap(),
        [answer(&[1], None)],
        "unchosen, the words are not sent"
    );
    draft.choose_other(0, true);
    draft.pick(0, 1);
    assert_eq!(draft.answers().unwrap(), [answer(&[], Some("and this"))]);
}

#[test]
fn complete_once_every_question_has_an_answer() {
    let mut draft = QuestionDraft::new(&[question(2, false), question(2, true)]);
    assert!(!draft.is_complete(), "none answered");
    assert_eq!(draft.answered(), 0);
    draft.pick(0, 0);
    assert!(!draft.is_complete(), "one left");
    assert_eq!(draft.answered(), 1);
    draft.set_text(1, "  ");
    assert!(!draft.is_complete(), "blank words");
    draft.set_text(1, "neither");
    assert!(draft.is_complete(), "an option and words");
    assert_eq!(draft.answered(), 2);
    assert_eq!(
        draft.answers().unwrap(),
        [answer(&[0], None), answer(&[], Some("neither"))],
        "one per question, in order"
    );
    draft.choose_other(1, false);
    assert!(!draft.is_complete(), "the words unchosen");
    assert_eq!(draft.answers(), None, "not one short");
}

#[test]
fn no_questions_is_never_complete() {
    let draft = QuestionDraft::new(&[]);
    assert!(!draft.is_complete());
    assert_eq!(draft.answers(), None);
    assert_eq!(QuestionDraft::default(), draft);
}

#[test]
fn a_question_or_option_that_is_not_there_changes_nothing() {
    let mut draft = QuestionDraft::new(&[question(2, false)]);
    let before = draft.clone();
    draft.pick(0, 2);
    draft.pick(5, 0);
    draft.choose_other(5, true);
    draft.set_text(9, "x");
    assert_eq!(draft, before);
    assert!(!draft.is_picked(7, 0));
    assert!(draft.picked(7).is_empty());
    assert!(!draft.is_other(7));
}
