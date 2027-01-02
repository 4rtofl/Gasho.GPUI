// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the app does on Android, with a host that keeps what it is asked in the shell's place (4rtofl/Gasho.GPUI#902).

use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, mpsc};
use std::task::{Context, Poll, Waker};

use serde_json::{Value, json};

use super::{Allowed, Host, Opened};
use crate::config::Config;
use crate::config::android as kept;
use crate::notify::{Notice, android::Desktop};

#[derive(Default)]
struct Fake {
    config: Mutex<Option<String>>,
    full: AtomicBool,
    notices: Mutex<Vec<Notice>>,
    refuses: AtomicBool,
    opened: Mutex<Option<Opened>>,
    badge: Mutex<Vec<usize>>,
    log: Mutex<Vec<[String; 3]>>,
}

impl Host for Arc<Fake> {
    fn device_name(&self) -> String {
        "Pixel 11".into()
    }

    fn config(&self) -> Result<Option<String>, String> {
        Ok(self.config.lock().unwrap().clone())
    }

    fn save_config(&self, json: &str) -> Result<(), String> {
        if self.full.load(Ordering::Relaxed) {
            return Err("空きがありません".into());
        }
        *self.config.lock().unwrap() = Some(json.to_owned());
        Ok(())
    }

    fn allow_notifications(&self) -> Allowed {
        Box::pin(std::future::ready(Err("許されていません".into())))
    }

    fn notify(&self, notice: &Notice) -> Result<(), String> {
        self.notices.lock().unwrap().push(notice.clone());
        if self.refuses.load(Ordering::Relaxed) {
            return Err("許されていません".into());
        }
        Ok(())
    }

    fn on_notification_opened(&self, opened: Opened) {
        *self.opened.lock().unwrap() = Some(opened);
    }

    fn set_badge(&self, count: usize) -> Result<(), String> {
        self.badge.lock().unwrap().push(count);
        Ok(())
    }

    fn log(&self, level: &str, from: &str, text: &str) {
        self.log.lock().unwrap().push([level, from, text].map(str::to_owned));
        // As a shell does whose logger hands what it says of this to `runlog::forward`.
        super::log("warn", "shell", "the line could not be kept");
    }
}

/// The host of this process, as the shell gives one: the tests run at once, and each asks for what no other does.
fn fake() -> &'static Fake {
    static FAKE: LazyLock<Arc<Fake>> = LazyLock::new(|| {
        let fake = Arc::new(Fake::default());
        super::set(fake.clone());
        fake
    });
    &FAKE
}

/// What `future` ends with: nothing here is waited for.
fn settled<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("it waits"),
    }
}

#[test]
fn a_notification_is_shown_by_the_host_asked_once() {
    let host = fake();
    let (tell, told) = mpsc::channel();
    let desktop = Desktop::start(move |shown| tell.send(shown).unwrap());
    let notice = Notice {
        id: "n1".into(),
        title: "設計の相談".into(),
        body: "応答が終わりました".into(),
        tag: "m1/s1".into(),
    };
    desktop.show(notice.clone(), Box::new(|_| panic!("the host says what was pressed")));
    assert_eq!(*host.notices.lock().unwrap(), std::slice::from_ref(&notice));
    assert_eq!(told.try_iter().collect::<Vec<_>>(), [Ok(())]);

    host.refuses.store(true, Ordering::Relaxed);
    desktop.show(notice, Box::new(|_| {}));
    assert_eq!(
        told.try_iter().collect::<Vec<_>>(),
        [Err("許されていません".to_owned())]
    );
}

#[test]
fn the_settings_saved_are_read_back_through_the_host() {
    let host = fake();
    let path = kept::path().unwrap();
    assert_eq!(kept::load(&path).unwrap(), None, "none kept yet");
    assert!(!kept::inherit(&path).unwrap());

    let config: Config = serde_json::from_value(json!({
        "server": "http://127.0.0.1:7742",
        "deviceId": "d1",
        "token": "t1",
        "name": "Pixel 11",
        "chatTextSize": 16,
    }))
    .unwrap();
    kept::save(&path, &config).unwrap();
    assert_eq!(kept::load(&path).unwrap(), Some(config.clone()));
    let json: Value = serde_json::from_str(host.config.lock().unwrap().as_deref().unwrap()).unwrap();
    assert_eq!(json["token"], "t1", "the host has it, and no file");
    assert!(!path.exists());

    let mut next = config;
    next.chat_text_size = Some(18);
    settled(kept::store(&path, &next)).unwrap();
    assert_eq!(kept::load(&path).unwrap(), Some(next.clone()));

    // What the host could not keep is said, and what it kept is still there.
    host.full.store(true, Ordering::Relaxed);
    let mut lost = next.clone();
    lost.device = None;
    assert_eq!(kept::save(&path, &lost).unwrap_err().to_string(), "空きがありません");
    assert_eq!(kept::load(&path).unwrap(), Some(next));
}

#[test]
fn the_host_names_the_phone_shows_the_badge_and_says_which_notification_was_pressed() {
    let host = fake();
    assert_eq!(super::device_name().as_deref(), Some("Pixel 11"));
    super::set_badge(2).unwrap();
    super::set_badge(0).unwrap();
    assert_eq!(*host.badge.lock().unwrap(), [2, 0]);
    assert_eq!(
        settled(super::allow_notifications()),
        Err("許されていません".to_owned())
    );

    let (tell, pressed) = mpsc::channel();
    super::on_notification_opened(move |id| {
        tell.send(id).ok();
    });
    host.opened.lock().unwrap().as_ref().unwrap()("n1".into());
    assert_eq!(pressed.try_recv(), Ok("n1".to_owned()));
}

// 4rtofl/Gasho.GPUI#1257
#[test]
fn the_host_is_given_the_lines_of_the_log_and_not_what_it_says_as_it_keeps_one() {
    let host = fake();
    super::log("warn", "hub", "disconnected: cut");
    super::log("info", "hub", "connected");
    assert_eq!(
        *host.log.lock().unwrap(),
        [["warn", "hub", "disconnected: cut"], ["info", "hub", "connected"]]
    );
}
