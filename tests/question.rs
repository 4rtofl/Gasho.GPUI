use gasho_gpui::question::QuestionDraft;
use gasho_gpui::state::{AskedOption, AskedQuestion, QuestionAnswer};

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

#[test]
fn a_single_choice_keeps_the_last_option_picked_and_unpicks_it_when_pressed_again() {
    let mut draft = QuestionDraft::new(&[question(3, false)]);
    draft.toggle(0, 1);
    assert_eq!(draft.picked(0), [1]);
    draft.toggle(0, 2);
    assert_eq!(draft.picked(0), [2]);
    assert!(!draft.is_picked(0, 1) && draft.is_picked(0, 2));
    draft.toggle(0, 2);
    assert!(draft.picked(0).is_empty());
}

#[test]
fn a_multiple_choice_toggles_each_option_in_ascending_order_once() {
    let mut draft = QuestionDraft::new(&[question(4, true)]);
    for option in [3, 0, 2] {
        draft.toggle(0, option);
    }
    assert_eq!(draft.picked(0), [0, 2, 3]);
    draft.toggle(0, 2);
    assert_eq!(draft.picked(0), [0, 3]);
    draft.toggle(0, 1);
    draft.toggle(0, 1);
    draft.toggle(0, 1);
    assert_eq!(draft.picked(0), [0, 1, 3]);
}

#[test]
fn the_text_is_trimmed_and_left_out_when_empty() {
    let mut draft = QuestionDraft::new(&[question(2, false), question(2, true), question(0, false)]);
    draft.toggle(0, 1);
    draft.set_text(0, "   ");
    draft.toggle(1, 0);
    draft.toggle(1, 1);
    draft.set_text(1, "  both, \n");
    draft.set_text(2, "\tmy own\n");
    assert_eq!(
        draft.answers(),
        vec![
            answer(&[1], None),
            answer(&[0, 1], Some("both,")),
            answer(&[], Some("my own"))
        ]
    );
}

#[test]
fn complete_once_every_question_has_an_option_or_a_text() {
    let mut draft = QuestionDraft::new(&[question(2, false), question(2, true)]);
    assert!(!draft.is_complete(), "none answered");
    draft.toggle(0, 0);
    assert!(!draft.is_complete(), "one left");
    draft.set_text(1, "  ");
    assert!(!draft.is_complete(), "blank text");
    draft.set_text(1, "neither");
    assert!(draft.is_complete(), "an option and a text");
    draft.toggle(1, 1);
    assert!(draft.is_complete(), "both on one");
    draft.toggle(0, 0);
    assert!(!draft.is_complete(), "unpicked again");
    draft.set_text(0, "x");
    draft.set_text(1, "");
    assert!(draft.is_complete(), "a text and an option");

    let mut texts = QuestionDraft::new(&[question(2, false), question(2, false)]);
    texts.set_text(0, "a");
    texts.set_text(1, "b");
    assert!(texts.is_complete(), "texts only");
}

#[test]
fn no_questions_is_never_complete() {
    let draft = QuestionDraft::new(&[]);
    assert!(!draft.is_complete());
    assert!(draft.answers().is_empty());
    assert_eq!(QuestionDraft::default(), draft);
}

#[test]
fn a_question_or_option_that_is_not_there_changes_nothing() {
    let mut draft = QuestionDraft::new(&[question(2, false)]);
    let before = draft.clone();
    draft.toggle(0, 2);
    draft.toggle(5, 0);
    draft.set_text(9, "x");
    assert_eq!(draft, before);
    assert!(!draft.is_picked(7, 0));
    assert!(draft.picked(7).is_empty());
}
