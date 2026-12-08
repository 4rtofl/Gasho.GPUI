use gasho_gpui::model::{Current, current, switches};
use gasho_gpui::state::ModelOption;

fn models() -> Vec<ModelOption> {
    [
        ("default", "Sonnet 5.5"),
        ("sonnet", "Sonnet 5.5"),
        ("opus", "Opus 5.5"),
    ]
    .into_iter()
    .map(|(id, name)| ModelOption {
        id: id.into(),
        name: name.into(),
    })
    .collect()
}

#[test]
fn the_default_is_told_apart_from_the_model_of_the_same_name() {
    let m = models();
    assert_eq!(
        current(&m, Some("Sonnet 5.5 (default)")),
        Some(Current::Model("default".into()))
    );
    assert_eq!(current(&m, Some("Sonnet 5.5")), Some(Current::Model("sonnet".into())));
    assert_eq!(current(&m, Some("Opus 5.5")), Some(Current::Model("opus".into())));
    // From the default to the model of the same name, and back, both switch.
    assert!(switches(&m, Some("Sonnet 5.5 (default)"), "sonnet"));
    assert!(switches(&m, Some("Sonnet 5.5"), "default"));
    assert!(!switches(&m, Some("Sonnet 5.5"), "sonnet"));
}

#[test]
fn a_model_the_picker_does_not_list_is_kept_and_an_unknown_one_switches() {
    let m = models();
    assert_eq!(current(&m, Some("Opus 4.6")), Some(Current::Keep));
    assert_eq!(current(&m, None), None);
    assert!(switches(&m, None, "opus"));
    // Without the picker's names, the family is the best guess.
    assert_eq!(current(&[], Some("Opus 5.5")), Some(Current::Model("opus".into())));
}

#[test]
fn an_older_daemon_switches_the_model_but_not_the_effort_or_ultracode() {
    use gasho_gpui::model::supports;
    assert!(supports(&[], "model"));
    assert!(supports(&[], "files"));
    assert!(!supports(&[], "effort"));
    assert!(!supports(&[], "ultracode"));
    let features = vec!["model".to_owned(), "effort".to_owned()];
    assert!(supports(&features, "effort"));
    assert!(!supports(&features, "ultracode"));
}
