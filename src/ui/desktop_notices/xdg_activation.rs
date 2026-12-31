// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Brings a window to the front on Wayland with a token another app was given for it (xdg-activation), as the
//! notification service is by the press of a notification. gpui 0.3.0 takes no token: `Window::activate_window` asks for
//! one of its own, by the last press in the app, which a compositor may turn down.

use std::error::Error;

use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1;

/// Asks the compositor to bring `window` to the front by `token`. Whether it could be asked: not on X11, nor of a
/// compositor without xdg-activation. The compositor does not tell whether it took the token.
pub fn activate(window: &(impl HasDisplayHandle + HasWindowHandle), token: &str) -> bool {
    let (Ok(display), Ok(surface)) = (window.display_handle(), window.window_handle()) else {
        return false;
    };
    let (RawDisplayHandle::Wayland(raw_display), RawWindowHandle::Wayland(raw_surface)) =
        (display.as_raw(), surface.as_raw())
    else {
        return false;
    };
    // SAFETY: `display` borrows the window, whose `wl_display` is open for as long. The backend and all that comes of it
    // end with this function, and leave the display open.
    let backend = unsafe { Backend::from_foreign_display(raw_display.display.as_ptr().cast()) };
    // SAFETY: `surface` borrows the window too, whose `wl_surface` is there for as long, and the id ends with this
    // function.
    let surface_id = unsafe { ObjectId::from_ptr(WlSurface::interface(), raw_surface.surface.as_ptr().cast()) };
    surface_id.is_ok_and(|surface| ask(&Connection::from_backend(backend), surface, token).is_ok())
}

/// The window's own connection to the compositor, on a queue apart from gpui's: waiting for the compositor's answer
/// here takes nothing from gpui, which reads its own next.
fn ask(connection: &Connection, surface: ObjectId, token: &str) -> Result<(), Box<dyn Error>> {
    let surface = WlSurface::from_id(connection, surface)?;
    let (globals, queue) = registry_queue_init::<State>(connection)?;
    let activation: XdgActivationV1 = globals.bind(&queue.handle(), 1..=1, ())?;
    activation.activate(token.to_owned(), &surface);
    activation.destroy();
    globals.destroy();
    Ok(connection.flush()?)
}

struct State;

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(State: XdgActivationV1);

#[cfg(test)]
mod tests;
