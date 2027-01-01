// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The page the app runs in on the web (wasm32), which does what a page's own JavaScript may not or cannot: the HTTP
//! and the WebSocket of gasho-hub with the device's cookie, the settings kept, files, notifications and the badge. It
//! puts them on `globalThis.gashoHost` before it starts the app; docs/web-host.md is what the two agreed on.

use std::cell::Cell;

use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

use crate::i18n;

/// The `version` of docs/web-host.md this app knows.
pub const VERSION: u32 = 1;

#[wasm_bindgen]
extern "C" {
    type Page;

    #[wasm_bindgen(method, getter, js_name = gashoHost)]
    fn gasho_host(this: &Page) -> Option<GashoHost>;

    /// `globalThis.gashoHost`.
    #[derive(Clone)]
    pub type GashoHost;

    #[wasm_bindgen(method, getter)]
    fn version(this: &GashoHost) -> JsValue;

    #[wasm_bindgen(method, getter, js_name = deviceName)]
    fn device_name(this: &GashoHost) -> JsValue;

    #[wasm_bindgen(method, catch)]
    fn config(this: &GashoHost) -> Result<Option<String>, JsValue>;

    #[wasm_bindgen(method, catch, js_name = saveConfig)]
    fn save_config(this: &GashoHost, json: &str) -> Result<Promise, JsValue>;

    #[wasm_bindgen(method, catch)]
    pub fn http(this: &GashoHost, request: &Object) -> Result<Promise, JsValue>;

    #[wasm_bindgen(method, catch, js_name = webSocket)]
    pub fn web_socket(this: &GashoHost, request: &Object, on: &Function) -> Result<HostSocket, JsValue>;

    #[wasm_bindgen(method, catch, js_name = pickFiles)]
    fn pick_files(this: &GashoHost) -> Result<Promise, JsValue>;

    #[wasm_bindgen(method, catch, js_name = shareFile)]
    fn share_file(this: &GashoHost, request: &Object) -> Result<Promise, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn notify(this: &GashoHost, notice: &Object) -> Result<Promise, JsValue>;

    /// None in a page from before it was asked to.
    #[wasm_bindgen(method, getter, js_name = allowNotifications)]
    fn can_allow_notifications(this: &GashoHost) -> Option<Function>;

    #[wasm_bindgen(method, catch, js_name = allowNotifications)]
    fn allow_notifications(this: &GashoHost) -> Result<Promise, JsValue>;

    #[wasm_bindgen(method, catch, js_name = onNotificationOpened)]
    fn on_notification_opened(this: &GashoHost, callback: &Function) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = setBadge)]
    fn set_badge(this: &GashoHost, count: u32) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn ready(this: &GashoHost) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    fn failed(this: &GashoHost, message: &str) -> Result<(), JsValue>;

    /// None in a page from before it took the lines of the log.
    #[wasm_bindgen(method, getter, catch, js_name = log)]
    fn can_log(this: &GashoHost) -> Result<Option<Function>, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn log(this: &GashoHost, line: &Object) -> Result<(), JsValue>;

    /// A WebSocket the page opened.
    pub type HostSocket;

    #[wasm_bindgen(method, catch)]
    pub fn send(this: &HostSocket, text: &str) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch)]
    pub fn close(this: &HostSocket) -> Result<(), JsValue>;
}

/// What the page put on `globalThis.gashoHost`, or that it put nothing.
pub fn host() -> Result<GashoHost, String> {
    js_sys::global()
        .unchecked_into::<Page>()
        .gasho_host()
        .ok_or_else(|| i18n::text("app-page-no-host").into())
}

/// Whether this app can start in the page: its `gashoHost` is of the [`VERSION`] this app knows. Told to the page's
/// `failed` where it is not.
pub fn check() -> Result<(), String> {
    let version = host()?.version();
    if version.as_f64() == Some(f64::from(VERSION)) {
        return Ok(());
    }
    let page = version
        .as_f64()
        .map_or_else(|| i18n::text("common-unknown"), |v| v.to_string().into());
    Err(i18n::text_with(
        "app-page-version",
        [("page", page.into()), ("app", i18n::plain(VERSION))],
    ))
}

/// Tells the page that the app could not start, or stopped: on its console, where it has no `gashoHost`.
pub fn failed(message: &str) {
    match host() {
        Ok(host) => {
            host.failed(message).ok();
        }
        Err(_) => web_sys::console::error_1(&message.into()),
    }
}

/// The page, where it takes the lines of the log: of the [`VERSION`] this app knows, whose form they are of.
fn log_host() -> Option<GashoHost> {
    let host = host().ok()?;
    let known = host.version().as_f64() == Some(f64::from(VERSION));
    (known && host.can_log().ok().flatten().is_some()).then_some(host)
}

pub fn takes_log() -> bool {
    log_host().is_some()
}

/// Gives the page a line of the app's log ([`crate::runlog`]), to keep with the time it came, where it takes them.
pub fn log(level: &str, from: &str, text: &str) {
    thread_local! {
        /// Whether this thread is giving the host a line: what is told of as it takes one would come back here.
        static GIVING: Cell<bool> = const { Cell::new(false) };
    }
    if GIVING.replace(true) {
        return;
    }
    if let Some(host) = log_host() {
        let line = object(&[("level", level.into()), ("from", from.into()), ("text", text.into())]);
        host.log(&line).ok();
    }
    GIVING.set(false);
}

/// Tells the page of a panic too, after what the hook set before does (the browser's console).
pub fn tell_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        before(info);
        crate::runlog::panicked(info);
        failed(&i18n::text_with(
            "app-page-stopped",
            [("error", info.to_string().into())],
        ));
    }));
}

/// Tells the page that the first screen was drawn.
pub fn ready() {
    if let Ok(host) = host() {
        host.ready().ok();
    }
}

/// The name of the device the app runs on ("iPhone").
pub fn device_name() -> Option<String> {
    host().ok()?.device_name().as_string()
}

/// What the page threw or rejected with, as a text.
pub fn reason(error: &JsValue) -> String {
    if let Some(text) = error.as_string() {
        return text;
    }
    match Reflect::get(error, &"message".into()).ok().and_then(|m| m.as_string()) {
        Some(message) if !message.is_empty() => message,
        _ => i18n::text("app-page-no-reason").into(),
    }
}

/// `promise`'s value, or why there is none.
pub async fn settled(promise: Result<Promise, JsValue>) -> Result<JsValue, String> {
    let promise = promise.map_err(|e| reason(&e))?;
    JsFuture::from(promise).await.map_err(|e| reason(&e))
}

/// `{ [key]: value, … }`.
pub fn object(fields: &[(&str, JsValue)]) -> Object {
    let object = Object::new();
    for (key, value) in fields {
        // Setting a field of a plain object made here cannot fail.
        Reflect::set(&object, &(*key).into(), value).ok();
    }
    object
}

/// `Header[]`.
pub fn header_list<'a>(headers: impl IntoIterator<Item = (&'a str, &'a str)>) -> JsValue {
    let list = Array::new();
    for (name, value) in headers {
        list.push(&Array::of2(&name.into(), &value.into()));
    }
    list.into()
}

pub fn field(object: &JsValue, key: &str) -> JsValue {
    Reflect::get(object, &key.into()).unwrap_or(JsValue::UNDEFINED)
}

/// The settings the page keeps, as they were saved last.
pub fn config() -> Result<Option<String>, String> {
    host()?.config().map_err(|e| reason(&e))
}

/// Has the page keep `json` as the settings: asked at once, in the order of the calls.
pub fn save_config(json: &str) -> impl Future<Output = Result<(), String>> + use<> {
    let asked = host().map(|host| host.save_config(json));
    async move { settled(asked?).await.map(drop) }
}

/// A file the person picked.
pub struct PickedFile {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// Has the person pick photos or files: none, once they closed it.
pub async fn pick_files() -> Result<Vec<PickedFile>, String> {
    let picked = settled(host()?.pick_files()).await?;
    let text = |file: &JsValue, key| field(file, key).as_string().unwrap_or_default();
    Ok(Array::from(&picked)
        .iter()
        .map(|file| PickedFile {
            name: text(&file, "name"),
            mime: text(&file, "mime"),
            bytes: Uint8Array::new(&field(&file, "bytes")).to_vec(),
        })
        .collect())
}

/// Has the page read the file at `url` and show it as `name` in the system's sheet to share: whether the person did.
pub async fn share_file(url: &str, headers: &[(&str, &str)], name: &str) -> Result<bool, String> {
    let request = object(&[
        ("url", url.into()),
        ("headers", header_list(headers.iter().copied())),
        ("name", name.into()),
    ]);
    Ok(settled(host()?.share_file(&request)).await?.is_truthy())
}

pub async fn notify(id: &str, title: &str, body: &str) -> Result<(), String> {
    let notice = object(&[("id", id.into()), ("title", title.into()), ("body", body.into())]);
    settled(host()?.notify(&notice)).await.map(drop)
}

/// Has the page ask the person to allow the notifications, where it knows how to: why not, once they are not allowed.
pub async fn allow_notifications() -> Result<(), String> {
    let host = host()?;
    if host.can_allow_notifications().is_none() {
        return Ok(());
    }
    settled(host.allow_notifications()).await.map(drop)
}

/// Has `opened` called with the id of each notification pressed, for as long as the app runs: at once with one pressed
/// before it started.
pub fn on_notification_opened(opened: impl FnMut(String) + 'static) {
    let Ok(host) = host() else {
        return;
    };
    let callback = Closure::<dyn FnMut(String)>::new(opened);
    host.on_notification_opened(callback.as_ref().unchecked_ref()).ok();
    callback.forget();
}

pub fn set_badge(count: usize) -> Result<(), String> {
    let count = u32::try_from(count).unwrap_or(u32::MAX);
    host()?.set_badge(count).map_err(|e| reason(&e))
}
