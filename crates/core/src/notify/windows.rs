// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Windows' notifications (toasts), which show the name and the icon the app's id has in the registry ([`register`]):
//! those of Windows PowerShell with notify-rust, which takes its id where it is given none (4rtofl/Gasho.GPUI#1050).
//!
//! A press comes back in one of two ways. While the toast is on screen, by its `Activated`. Once it is in the
//! notification center, Windows tells the toast nothing, and asks COM for the class the registry has with the name
//! (`CustomActivator`, `INotificationActivationCallback`), which this process serves while it runs. The registry does
//! not say how to start it, so that a toast left from an app that ended opens nothing.

use std::collections::VecDeque;
use std::error::Error;
use std::ffi::c_void;
use std::path::Path;
use std::sync::mpsc;

use windows::Data::Xml::Dom::{IXmlNodeSerializer, XmlDocument};
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::Win32::Foundation::CLASS_E_NOAGGREGATION;
use windows::Win32::System::Com::{
    CLSCTX_LOCAL_SERVER, COINIT_MULTITHREADED, CoInitializeEx, CoRegisterClassObject, IClassFactory,
    IClassFactory_Impl, REGCLS_MULTIPLEUSE,
};
use windows::Win32::UI::Notifications::{
    INotificationActivationCallback, INotificationActivationCallback_Impl, NOTIFICATION_USER_INPUT_DATA,
};
use windows::core::{
    BOOL, GUID, HSTRING, IInspectable, IUnknown, IUnknownImpl, Interface, PCWSTR, Ref, Result, h, implement,
};
use windows_registry::CURRENT_USER;

use super::{Clicked, Notice, Press};
use crate::{app_icon, edition};

const ACTIVATOR: GUID = GUID::from_u128(edition::TOAST_ACTIVATOR);

/// The most toasts whose press is waited for: as many as the notification center keeps of an app, the oldest going
/// first.
const KEPT: usize = 20;

/// Tells Windows the name and the icon to show with the app's notifications, and the class to ask for as one is
/// pressed: on a thread of its own, so that the files never hold up the window. The id is not made the process's, which
/// would change how the taskbar groups and pins its windows.
pub fn register() {
    std::thread::spawn(|| {
        let key = format!(r"Software\Classes\AppUserModelId\{}", edition::BUNDLE_ID);
        let registered = std::env::var("LOCALAPPDATA")
            .map_err(Into::into)
            .and_then(|data| register_at(&key, Path::new(&data)));
        if let Err(e) = registered {
            eprintln!("通知に出すアプリの名前とアイコンを登録できませんでした: {e}");
        }
    });
}

/// [`register`] in `key` of this user's registry, with the icon under the folder `data`.
fn register_at(key: &str, data: &Path) -> std::result::Result<(), Box<dyn Error>> {
    let key = CURRENT_USER.create(key)?;
    key.set_string("DisplayName", edition::NAME)?;
    key.set_string("CustomActivator", format!("{{{ACTIVATOR:?}}}"))?;
    let icon = data.join("gasho").join(format!("{}.png", edition::APP_ID));
    app_icon::write_if_changed(&icon, edition::LINUX_ICON)?;
    key.set_hstring("IconUri", &icon.as_path().into())?;
    Ok(())
}

enum Message {
    Show(Notice, Clicked),
    /// The toast of the notice of this id was pressed: told twice, maybe.
    Pressed(String),
}

/// Shows the desktop notifications one after another, on a thread of its own, since the OS call waits for the
/// notification service. The same thread is told of the presses, so that none waits for one.
///
/// A session's next one does not take the place of its last: they pile up, as on macOS.
pub struct Desktop {
    queue: mpsc::Sender<Message>,
}

impl Desktop {
    /// `told` is called with what became of each: that it was shown, or why the OS did not.
    pub fn start(told: impl Fn(std::result::Result<(), String>) + Send + 'static) -> Self {
        let (queue, messages) = mpsc::channel();
        let presses = queue.clone();
        std::thread::spawn(move || {
            if let Err(e) = serve_presses(presses.clone()) {
                eprintln!("通知センターで押された通知を受け取れません: {e}");
            }
            let mut held = Held::new();
            for message in messages {
                match message {
                    Message::Show(notice, clicked) => told(
                        Toast::show(&notice, &presses)
                            .map(|toast| held.put(notice.id, (toast, clicked)))
                            .map_err(|e| e.to_string()),
                    ),
                    Message::Pressed(id) => {
                        if let Some((_, clicked)) = held.take(&id) {
                            clicked(Press::default());
                        }
                    }
                }
            }
        });
        Self { queue }
    }

    /// Shows `notice`, and calls `clicked` once it is clicked (gasho-web's `gasho.open`, which opens its session).
    pub fn show(&self, notice: Notice, clicked: Clicked) {
        self.queue.send(Message::Show(notice, clicked)).ok();
    }
}

/// What is kept of the last [`KEPT`] toasts, by their notices' ids.
struct Held<T>(VecDeque<(String, T)>);

impl<T> Held<T> {
    fn new() -> Self {
        Self(VecDeque::with_capacity(KEPT))
    }

    fn put(&mut self, id: String, toast: T) {
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back((id, toast));
    }

    fn take(&mut self, id: &str) -> Option<T> {
        let at = self.0.iter().position(|(held, _)| held == id)?;
        self.0.remove(at).map(|(_, toast)| toast)
    }
}

/// A toast that was shown, which tells of its press on screen for as long as it is held.
struct Toast {
    toast: ToastNotification,
    activated: i64,
}

impl Toast {
    fn show(notice: &Notice, presses: &mpsc::Sender<Message>) -> Result<Self> {
        let toast = ToastNotification::CreateToastNotification(&document(notice)?)?;
        let (presses, id) = (presses.clone(), notice.id.clone());
        let pressed = TypedEventHandler::<ToastNotification, IInspectable>::new(move |_, _| {
            presses.send(Message::Pressed(id.clone())).ok();
            Ok(())
        });
        let activated = toast.Activated(&pressed)?;
        let shown = Self { toast, activated };
        ToastNotificationManager::CreateToastNotifierWithId(&edition::BUNDLE_ID.into())?.Show(&shown.toast)?;
        Ok(shown)
    }
}

impl Drop for Toast {
    fn drop(&mut self) {
        // Windows keeps handles for the event until then, also once the toast is let go of
        // (tauri-apps/winrt-notification#65).
        self.toast.RemoveActivated(self.activated).ok();
    }
}

/// The toast of `notice`, silent as notify-rust's are. `launch` is what a press in the notification center comes with.
fn document(notice: &Notice) -> Result<XmlDocument> {
    let document = XmlDocument::new()?;
    document.LoadXml(h!(
        "<toast><visual><binding template='ToastGeneric'><text/><text/></binding></visual><audio silent='true'/></toast>"
    ))?;
    document
        .DocumentElement()?
        .SetAttribute(h!("launch"), &HSTRING::from(&notice.id))?;
    let texts = document.GetElementsByTagName(h!("text"))?;
    for (i, said) in (0..).zip([&notice.title, &notice.body]) {
        let text: IXmlNodeSerializer = texts.Item(i)?.cast()?;
        text.SetInnerText(&HSTRING::from(said))?;
    }
    Ok(document)
}

/// Has COM find the class of [`register`] in this process, for as long as it runs, and `presses` told of what it is
/// called with. COM looks among the running processes' classes before it looks in the registry how to start one.
fn serve_presses(presses: mpsc::Sender<Message>) -> Result<()> {
    let class: IClassFactory = Activator(presses).into();
    // SAFETY: the thread is the caller's own, on which nothing asked for another kind of COM before. Its calls come on
    // COM's threads, with no messages to pump, and what they share is a `Sender`, which is `Sync`. COM keeps a reference
    // of its own to the class, which is never taken back.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        CoRegisterClassObject(&ACTIVATOR, &class, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE)?;
    }
    Ok(())
}

/// The class Windows asks for as a notification is pressed, and the only one of its kind: it makes itself.
#[implement(IClassFactory, INotificationActivationCallback)]
struct Activator(mpsc::Sender<Message>);

impl IClassFactory_Impl for Activator_Impl {
    fn CreateInstance(&self, outer: Ref<'_, IUnknown>, iid: *const GUID, made: *mut *mut c_void) -> Result<()> {
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let class: INotificationActivationCallback = self.to_interface();
        // SAFETY: COM calls this with an id to read, and a place to write the interface of that id to.
        unsafe { class.query(iid, made) }.ok()
    }

    fn LockServer(&self, _lock: BOOL) -> Result<()> {
        Ok(())
    }
}

impl INotificationActivationCallback_Impl for Activator_Impl {
    /// `launched` is the `launch` of the toast ([`document`]).
    fn Activate(
        &self,
        _app: &PCWSTR,
        launched: &PCWSTR,
        _inputs: *const NOTIFICATION_USER_INPUT_DATA,
        _count: u32,
    ) -> Result<()> {
        // It may be null, by the interface's definition.
        if !launched.is_null() {
            // SAFETY: Windows calls this with a string that ends in a null and lives for the call.
            let id = unsafe { launched.to_string() }?;
            self.0.send(Message::Pressed(id)).ok();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
