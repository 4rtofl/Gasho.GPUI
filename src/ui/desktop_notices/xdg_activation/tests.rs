// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::ptr::NonNull;
use std::thread;

use raw_window_handle::{DisplayHandle, HandleError, WaylandDisplayHandle, WaylandWindowHandle, WindowHandle};
use wayland_client::protocol::wl_compositor::WlCompositor;

use super::*;

delegate_noop!(State: WlCompositor);
delegate_noop!(State: ignore WlSurface);

/// A window as gpui's on Wayland: its connection to the compositor, and its surface.
struct Window(Connection, WlSurface);

impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let display = NonNull::new(self.0.backend().display_ptr()).unwrap().cast();
        // SAFETY: the connection is the window's own, which the handle borrows.
        Ok(unsafe { DisplayHandle::borrow_raw(WaylandDisplayHandle::new(display).into()) })
    }
}

impl HasWindowHandle for Window {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let surface = NonNull::new(self.1.id().as_ptr()).unwrap().cast();
        // SAFETY: as above, and nothing destroys the surface.
        Ok(unsafe { WindowHandle::borrow_raw(WaylandWindowHandle::new(surface).into()) })
    }
}

/// The compositor of the one client at the other end of `stream`, with `globals`, until the client leaves: what it was
/// asked to activate, as the token and the surface's id.
fn compositor(mut stream: UnixStream, globals: &[&str]) -> Vec<(String, u32)> {
    fn uint(args: &mut &[u8]) -> u32 {
        let (uint, rest) = args.split_first_chunk().unwrap();
        *args = rest;
        u32::from_ne_bytes(*uint)
    }
    fn string(args: &mut &[u8]) -> String {
        let length = uint(args) as usize;
        let (string, rest) = args.split_at(length.next_multiple_of(4));
        *args = rest;
        String::from_utf8(string[..length - 1].to_vec()).unwrap()
    }
    let mut interfaces = HashMap::from([(1, "wl_display".to_owned())]);
    let mut activated = Vec::new();
    let mut head = [0; 8];
    while stream.read_exact(&mut head).is_ok() {
        let head = &mut head.as_slice();
        let (object, size_and_opcode) = (uint(head), uint(head));
        let mut args = vec![0; (size_and_opcode >> 16) as usize - 8];
        stream.read_exact(&mut args).unwrap();
        let args = &mut args.as_slice();
        let event = |object: u32, opcode: u32, args: &[u8]| {
            let size_and_opcode = (args.len() as u32 + 8) << 16 | opcode;
            let head = [object, size_and_opcode].map(u32::to_ne_bytes);
            [head.as_flattened(), args].concat()
        };
        match (interfaces[&object].as_str(), size_and_opcode & 0xffff) {
            ("wl_display", 0) => {
                let sync = uint(args);
                let done = event(sync, 0, &0u32.to_ne_bytes());
                let deleted = event(1, 1, &sync.to_ne_bytes());
                // Not one after the other: the client may leave as soon as it reads the first.
                stream.write_all(&[done, deleted].concat()).unwrap();
            }
            ("wl_display", 1) => {
                let registry = uint(args);
                interfaces.insert(registry, "wl_registry".into());
                for (name, interface) in (1u32..).zip(globals) {
                    let mut string = interface.as_bytes().to_vec();
                    string.resize((interface.len() + 1).next_multiple_of(4), 0);
                    let head = [name, interface.len() as u32 + 1].map(u32::to_ne_bytes);
                    let args = [head.as_flattened(), &string, &1u32.to_ne_bytes()].concat();
                    stream.write_all(&event(registry, 0, &args)).unwrap();
                }
            }
            ("wl_registry", 0) => {
                let (_name, interface, _version) = (uint(args), string(args), uint(args));
                interfaces.insert(uint(args), interface);
            }
            ("wl_compositor", 0) => {
                interfaces.insert(uint(args), "wl_surface".into());
            }
            ("xdg_activation_v1", 0) => {}
            ("xdg_activation_v1", 2) => activated.push((string(args), uint(args))),
            asked => panic!("the compositor was asked for {asked:?}"),
        }
    }
    activated
}

/// Opens a window on a compositor with `globals`, and has `test` do with it: what the compositor was asked to activate,
/// and the id of the window's surface.
fn with_window(globals: &'static [&'static str], test: impl FnOnce(&Window)) -> (Vec<(String, u32)>, u32) {
    let (client, server) = UnixStream::pair().unwrap();
    let compositor = thread::spawn(move || compositor(server, globals));
    let connection = Connection::from_socket(client).unwrap();
    let (globals, queue) = registry_queue_init::<State>(&connection).unwrap();
    let maker: WlCompositor = globals.bind(&queue.handle(), 1..=1, ()).unwrap();
    let window = Window(connection.clone(), maker.create_surface(&queue.handle(), ()));
    test(&window);
    // The window's own connection goes on.
    connection.roundtrip().unwrap();
    let surface = window.1.id().protocol_id();
    drop((window, maker, globals, queue, connection));
    (compositor.join().unwrap(), surface)
}

#[test]
fn the_compositor_is_asked_to_activate_the_window_with_each_token_as_it_was_given() {
    let (activated, surface) = with_window(&["wl_compositor", "xdg_activation_v1"], |window| {
        assert!(activate(window, "first"));
        assert!(activate(window, "second"));
    });
    assert_eq!(
        activated,
        [("first".to_owned(), surface), ("second".to_owned(), surface)]
    );
}

#[test]
fn a_compositor_without_xdg_activation_is_asked_for_nothing() {
    let (activated, _) = with_window(&["wl_compositor"], |window| assert!(!activate(window, "token")));
    assert!(activated.is_empty());
}
