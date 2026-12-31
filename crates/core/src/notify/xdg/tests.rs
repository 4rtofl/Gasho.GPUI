// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::os::unix::net::UnixStream;

use zbus::{DynamicType, Guid, OwnedVariant, connection};

use super::*;

/// The arguments of `Notify`.
type Asked = (
    String,
    u32,
    String,
    String,
    String,
    Vec<String>,
    HashMap<String, OwnedVariant>,
    i32,
);

/// A notification service. No bus is between it and the app, so that the desktop of who runs the tests is asked for
/// nothing.
struct Service {
    connection: Connection,
    calls: MessageStream,
}

impl Service {
    /// The service, and the app's connection to it.
    async fn start() -> (Self, Connection) {
        let (app, service) = UnixStream::pair().unwrap();
        let (app, connection) = future::try_zip(
            connection::Builder::unix_stream(app).p2p().build(),
            connection::Builder::unix_stream(service)
                .p2p()
                .server(Guid::generate())
                .build(),
        )
        .await
        .unwrap();
        let calls = MessageStream::from(&connection);
        (Self { connection, calls }, app)
    }

    /// Answers `asking` with the id `id`: what it was asked, and what came of it.
    async fn answer<T>(&mut self, id: u32, asking: impl Future<Output = zbus::Result<T>>) -> (Asked, T) {
        let answered = async {
            let call = self.calls.next().await.expect("the service is asked")?;
            assert_eq!(call.header().member().unwrap(), "Notify");
            let asked: Asked = call.body().deserialize()?;
            self.connection.reply(&call.header(), &id).await?;
            Ok(asked)
        };
        future::try_zip(answered, asking).await.unwrap()
    }

    async fn tell(&self, signal: &str, said: &(impl serde::Serialize + DynamicType)) {
        self.connection
            .emit_signal(None::<&str>, PATH, SERVICE, signal, said)
            .await
            .unwrap();
    }
}

fn notice() -> Notice {
    Notice {
        id: "n1".into(),
        title: "設計".into(),
        body: "応答が終わりました".into(),
        tag: "m1/s1".into(),
    }
}

/// A service that shows a notice by the id 7, and the notice.
async fn shown() -> (Service, Shown) {
    let (mut service, app) = Service::start().await;
    let (_, shown) = service.answer(7, show_on(app, &notice(), true)).await;
    (service, shown)
}

#[test]
fn a_notification_has_the_app_s_name_its_icon_s_file_and_its_desktop_entry() {
    zbus::block_on(async {
        let (mut service, app) = Service::start().await;
        let (asked, mut shown) = service.answer(7, show_on(app, &notice(), true)).await;
        // The one that takes its place has them, too.
        let (next, ()) = service.answer(7, shown.replace(&notice())).await;
        for (asked, place) in [(asked, 0), (next, 7)] {
            let (name, replaces, icon, title, body, actions, hints, timeout) = asked;
            assert_eq!((name.as_str(), replaces, timeout), (edition::NAME, place, -1));
            assert_eq!((title.as_str(), body.as_str()), ("設計", "応答が終わりました"));
            assert_eq!(actions, ["default", "開く"]);
            // By its file: mako looks for a name under /usr/share alone, and the app's icon is under the user's folder.
            let data = app_icon::data_dir(|name| std::env::var_os(name)).unwrap();
            let icon = Url::parse(&icon).unwrap().to_file_path().unwrap();
            assert_eq!(icon, app_icon::icon_path(&data));
            assert_eq!(<&str>::try_from(&*hints["desktop-entry"]).unwrap(), app_icon::APP_ID);
        }
    });
}

#[test]
fn a_press_comes_with_the_token_told_right_before_it() {
    zbus::block_on(async {
        let (service, mut shown) = shown().await;
        service.tell("ActivationToken", &(7u32, "token")).await;
        // Those of another notification are told to all, too.
        service.tell("ActivationToken", &(8u32, "another's")).await;
        service.tell("ActionInvoked", &(8u32, "default")).await;
        service.tell("ActionInvoked", &(7u32, "default")).await;
        let press = shown.pressed().await.expect("it was pressed");
        assert_eq!(press.activation_token.as_deref(), Some("token"));
    });
}

#[test]
fn what_was_told_of_a_notification_is_not_of_the_one_that_took_its_place() {
    zbus::block_on(async {
        let (mut service, mut shown) = shown().await;
        // It closes as its next one is asked for, which dunst shows by the same id all the same.
        service.tell("ActivationToken", &(7u32, "of the last one")).await;
        service.tell("NotificationClosed", &(7u32, 1u32)).await;
        service.answer(7, shown.replace(&notice())).await;
        service.tell("ActionInvoked", &(7u32, "default")).await;
        assert_eq!(shown.pressed().await, Some(Press::default()));

        // mako gives it a new one.
        service.answer(8, shown.replace(&notice())).await;
        service.tell("ActivationToken", &(8u32, "token")).await;
        service.tell("ActionInvoked", &(8u32, "default")).await;
        let press = shown.pressed().await.expect("it was pressed");
        assert_eq!(press.activation_token.as_deref(), Some("token"));
    });
}

#[test]
fn a_press_comes_also_from_a_service_that_tells_no_token() {
    zbus::block_on(async {
        let (service, mut shown) = shown().await;
        service.tell("ActionInvoked", &(7u32, "default")).await;
        assert_eq!(shown.pressed().await, Some(Press::default()));
    });
}

#[test]
fn one_closed_was_not_pressed() {
    zbus::block_on(async {
        let (service, mut shown) = shown().await;
        service.tell("NotificationClosed", &(7u32, 1u32)).await;
        assert_eq!(shown.pressed().await, None);
    });
}
