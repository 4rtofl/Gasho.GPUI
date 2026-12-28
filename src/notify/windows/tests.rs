// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use windows::Win32::System::Com::CoCreateInstance;

use super::*;

/// What the class of this build is named by in the registry.
const CLASS: &str = if cfg!(feature = "canary") {
    "{9C3FC8AE-EBC6-4ACA-B800-00956B71A743}"
} else {
    "{939E9D7A-4ED2-4587-A0CD-B6CA23F1317A}"
};

#[test]
fn windows_is_told_the_name_the_icon_and_the_class_of_this_app() {
    let data = std::env::temp_dir().join(format!("gasho-notify-{}", std::process::id()));
    let key = format!(r"Software\Gasho.GPUI.Tests.{}", std::process::id());
    register_at(&key, &data).unwrap();

    let told = CURRENT_USER.open(&key).unwrap();
    assert_eq!(told.get_string("DisplayName").unwrap(), edition::NAME);
    assert_eq!(told.get_string("CustomActivator").unwrap(), CLASS);
    let icon = told.get_string("IconUri").unwrap();
    // A file of its own beside the other app's.
    assert_eq!(
        Path::new(&icon),
        data.join("gasho").join(format!("{}.png", edition::APP_ID))
    );
    assert_eq!(std::fs::read(&icon).unwrap(), edition::LINUX_ICON);

    CURRENT_USER.remove_tree(&key).unwrap();
    std::fs::remove_dir_all(&data).unwrap();
}

#[test]
fn a_toast_says_what_its_notice_does_and_a_press_of_it_which_one_it_was() {
    let said = [r#"<設計> & "相談""#, "応答が終わりました"];
    let document = document(&Notice {
        id: "n1".into(),
        title: said[0].into(),
        body: said[1].into(),
        tag: "m1/s1".into(),
    })
    .unwrap();
    let toast = document.DocumentElement().unwrap();
    assert_eq!(toast.GetAttribute(h!("launch")).unwrap(), "n1");
    let texts = document.GetElementsByTagName(h!("text")).unwrap();
    assert_eq!(texts.Length().unwrap(), 2);
    for (i, said) in (0..).zip(said) {
        let text: IXmlNodeSerializer = texts.Item(i).unwrap().cast().unwrap();
        assert_eq!(text.InnerText().unwrap(), said);
    }
}

// The notification center asks COM for the class (4rtofl/Gasho.GPUI#1050), which no key of the registry says how to
// start: this process has it.
#[test]
fn a_press_in_the_notification_center_comes_through_the_class_this_process_serves() {
    let (presses, messages) = mpsc::channel();
    serve_presses(presses).unwrap();
    // SAFETY: `serve_presses` initialized COM on this thread.
    let class: INotificationActivationCallback =
        unsafe { CoCreateInstance(&ACTIVATOR, None, CLSCTX_LOCAL_SERVER) }.unwrap();
    // SAFETY: the strings live for the call, and there is no input.
    unsafe { class.Activate(&HSTRING::from(edition::BUNDLE_ID), h!("n1"), &[]) }.unwrap();
    let Ok(Message::Pressed(id)) = messages.try_recv() else {
        panic!("the press did not come");
    };
    assert_eq!(id, "n1");
}

#[test]
fn a_toast_is_pressed_once_and_the_oldest_past_what_the_notification_center_keeps_is_let_go_of() {
    let mut held = Held::new();
    for i in 0..=KEPT {
        held.put(i.to_string(), i);
    }
    assert_eq!(held.take("0"), None);
    // Told by the popup and by the class both.
    assert_eq!(held.take("1"), Some(1));
    assert_eq!(held.take("1"), None);
    assert_eq!(held.take(&KEPT.to_string()), Some(KEPT));
}
