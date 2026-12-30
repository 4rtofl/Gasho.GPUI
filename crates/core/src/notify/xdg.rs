// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Linux's notifications, asked of the desktop's notification service over D-Bus (the Desktop Notifications spec), and
//! not with notify-rust: 4.19.0 does not read the `ActivationToken` that comes with a press, and keeps its connection
//! to itself, the only one that dunst and GNOME Shell tell of the press.

use std::collections::HashMap;

use futures_lite::{StreamExt, future};
use url::Url;
use zbus::{Connection, MatchRule, MessageStream, Variant, message};

use super::{Notice, Press};
use crate::{app_icon, edition, i18n};

/// The service's name on the bus, and its interface's.
const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// A notification that was shown, by the connection it was asked for with.
pub struct Shown {
    id: u32,
    connection: Connection,
    signals: MessageStream,
}

/// Shows `notice`. Only a `clickable` one says what a click on it does.
pub async fn show(notice: &Notice, clickable: bool) -> zbus::Result<Shown> {
    show_on(Connection::session().await?, notice, clickable).await
}

async fn show_on(connection: Connection, notice: &Notice, clickable: bool) -> zbus::Result<Shown> {
    let rule = MatchRule::builder()
        .msg_type(message::Type::Signal)
        .interface(SERVICE)
        .path(PATH)
        .build()?;
    // Before it is shown, so that a press right away is not missed.
    let signals = MessageStream::for_match_rule(rule, &connection, None).await?;
    let id = notify(&connection, notice, 0, clickable).await?;
    Ok(Shown {
        id,
        connection,
        signals,
    })
}

/// Asks for `notice` in the place of the notification of the id `replaces`, or of none by 0, and gives its id.
async fn notify(connection: &Connection, notice: &Notice, replaces: u32, clickable: bool) -> zbus::Result<u32> {
    // What a click on the notification takes, where the service asks for one.
    let open = i18n::text("app-notification-open");
    let actions: &[&str] = if clickable { &["default", &open] } else { &[] };
    connection
        .call_method(
            Some(SERVICE),
            PATH,
            Some(SERVICE),
            "Notify",
            &(
                edition::NAME,
                replaces,
                icon(),
                &notice.title,
                &notice.body,
                actions,
                HashMap::from([("desktop-entry", Variant::from(app_icon::APP_ID))]),
                // For as long as the service has it.
                -1i32,
            ),
        )
        .await?
        .body()
        .deserialize()
}

/// The icon [`app_icon::show`] wrote, by its file: by a name, mako looks for one under `/usr/share` alone. Empty, which
/// is none, where the user has no data folder.
fn icon() -> String {
    app_icon::data_dir(|name| std::env::var_os(name))
        .and_then(|data| Url::from_file_path(app_icon::icon_path(&data)).ok())
        .map(String::from)
        .unwrap_or_default()
}

impl Shown {
    /// Shows `notice` in the place of this one.
    pub async fn replace(&mut self, notice: &Notice) -> zbus::Result<()> {
        self.id = notify(&self.connection, notice, self.id, true).await?;
        // What was told until now is of the one before, whose id this one may have.
        while let Some(Some(_)) = future::poll_once(self.signals.next()).await {}
        Ok(())
    }

    /// Waits until the notification is pressed. None once it is closed, or the service is gone.
    pub async fn pressed(&mut self) -> Option<Press> {
        let mut press = Press::default();
        while let Some(Ok(signal)) = self.signals.next().await {
            let (header, body) = (signal.header(), signal.body());
            match header.member()?.as_str() {
                "ActivationToken" => {
                    if let Ok((id, token)) = body.deserialize::<(u32, String)>()
                        && id == self.id
                    {
                        press.activation_token = Some(token);
                    }
                }
                "ActionInvoked" => {
                    if let Ok((id, action)) = body.deserialize::<(u32, &str)>()
                        && id == self.id
                    {
                        return (action == "default").then_some(press);
                    }
                }
                "NotificationClosed" => {
                    if let Ok((id, _reason)) = body.deserialize::<(u32, u32)>()
                        && id == self.id
                    {
                        return None;
                    }
                }
                _ => {}
            }
        }
        None
    }
}

#[cfg(test)]
mod tests;
