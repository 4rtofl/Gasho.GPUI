// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use super::input::Nav;
use super::*;
use gasho_gpui::media_controller::{Media, Outcome};

// As gasho-web: a gasho-hub whose protocol does not go with the app is connected to, and a band above the screen
// tells it while the connection says so.
#[test]
fn the_open_list_of_the_messages_sent_takes_the_keys_as_radix_s_menu() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let detail = root.detail_mut().unwrap();
            detail.transcript_mut().loaded = true;
            detail.transcript_mut().entries = ["直して", "テストも"]
                .map(|text| TranscriptEntry {
                    uuid: text.into(),
                    role: TranscriptRole::User,
                    blocks: vec![TranscriptBlock::Text {
                        text: text.into(),
                        cards: Vec::new(),
                    }]
                    .into(),
                    ..TranscriptEntry::default()
                })
                .to_vec();
            root.popover = Some(Popover::SentPrompts);
            let highlight = |root: &Root| root.detail_ref().unwrap().sent_highlight;

            // Nothing to pick before one is highlighted, nor other keys to take.
            assert!(!root.sent_prompts_key("enter", cx));
            assert!(!root.sent_prompts_key("left", cx));
            assert!(root.sent_prompts_key("up", cx));
            assert_eq!(highlight(root), Some(1));
            assert!(root.sent_prompts_key("home", cx));
            assert_eq!(highlight(root), Some(0));
            assert!(root.sent_prompts_key("space", cx));
            assert_eq!(root.popover, None);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn a_gasho_hub_of_another_protocol_is_used_and_told_above_the_screen() {
    use gasho_gpui::session;
    use test_hub::{Reply, Server, health, not_found, temp_dir};

    gpui_platform::headless().run(|cx| {
        for (protocol, mismatch) in [(0, ProtocolMismatch::HubTooOld(0)), (2, ProtocolMismatch::HubTooNew(2))] {
            let server = Server::start(move |request| match request.path.as_str() {
                "/api/health" => health(protocol),
                "/api/me" if request.header("cookie") == Some("gasho_device=dev.tok") => {
                    Reply::json(200, r#"{"id":"dev","name":"test"}"#)
                }
                _ => not_found(),
            });
            let dir = temp_dir("protocol-band");
            let path = dir.join("gpui.json");
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                config::save(
                    &path,
                    &config::Config {
                        server: server.url.clone(),
                        device: Some(root.connection.connected_for_test().device.clone()),
                        chat_text_size: None,
                        notify: None,
                        sidebar: config::Sidebar::default(),
                        home_tile_order: Vec::new(),
                        tab_order: Default::default(),
                        panel_width: None,
                        settings_open: Vec::new(),
                        background_hidden: false,
                        panel_flags: Default::default(),
                        outside_dismissed: Default::default(),
                        theme: Default::default(),
                        picked_theme: None,
                        reactions_opened: Default::default(),
                        reactions_last: None,
                        session_header_hidden: false,
                        ctrl_enter_send: false,
                        sent_cards: Vec::new(),
                        island_header: false,
                        gassho_mode: false,
                        language: None,
                        plugin_kept: Default::default(),
                        #[cfg(feature = "canary")]
                        plugin_views: Default::default(),
                    },
                )
                .unwrap();
                root.connect_done(gasho_gpui::http::block_on(session::connect(&root.agent, &path)), cx);
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("a gasho-hub of another protocol is connected to");
                };
                assert_eq!(root.connection.connected_for_test().me.name, "test");
                let (socket, _) = live.ws.take().expect("the connection is opened");
                socket.join();
                assert_eq!(&server.routes()[..2], ["GET /api/health", "GET /api/me"]);

                let protocol = |root: &Root| match &root.screen {
                    Screen::Connected(live) => live.protocol,
                    _ => panic!("the screen stays connected"),
                };
                root.ws_event(ws::Event::Protocol(Some(mismatch)), cx);
                assert_eq!(protocol(root), Some(mismatch));
                // gasho-hub was updated while the app ran: the next connection tells so.
                root.ws_event(ws::Event::Protocol(None), cx);
                assert_eq!(protocol(root), None);
            });
            std::fs::remove_dir_all(dir).unwrap();
        }
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's `readableEntries`: an entry of another shape no longer loses the whole page, which stayed loading.
#[test]
fn a_page_with_an_entry_of_another_shape_is_shown_with_it_marked_in_its_place() {
    use gasho_gpui::transcript_group::{Item, Part};
    let mut app = gpui::TestAppContext::single();
    let root = app.new(|cx| root_for_test("m1", "s1", cx));
    let page: HubToClient = serde_json::from_str(
        r#"{"type":"transcript.page","machine":"m1","sessionId":"s1","start":0,"total":3,"entries":[
          {"uuid":"u1","role":"user","blocks":[{"type":"text","text":"直して"}]},
          {"uuid":"x1","role":"assistant","blocks":[{"text":"no type"}]},
          {"uuid":"a1","role":"assistant","blocks":[{"type":"text","text":"直しました"}]}]}"#,
    )
    .unwrap();
    root.update(&mut app, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.detail.as_mut().unwrap().set_awaited(Page::Latest);
        live.message_for_detail(page);
        let detail = live.detail.as_ref().unwrap();
        assert!(detail.awaited().is_none());
        assert!(detail.transcript().entries[1].unreadable);
        assert_eq!(
            transcript_group::group(&detail.transcript().entries),
            [
                Item::Entry {
                    entry: 0,
                    parts: vec![Part::Said(0)]
                },
                Item::Entry {
                    entry: 1,
                    parts: vec![]
                },
                Item::Entry {
                    entry: 2,
                    parts: vec![Part::Said(0)]
                },
            ]
        );
    });
}

// gasho-web's `useCopy`: a code block's button says it copied for 1.8 seconds from the last copy.
#[test]
fn a_copied_code_block_says_so_until_its_time_is_up() {
    let mut app = gpui::TestAppContext::single();
    let root = app.new(|cx| root_for_test("m1", "s1", cx));
    let copied = |app: &mut gpui::TestAppContext| {
        root.read_with(app, |root, _| {
            root.detail_ref().and_then(|detail| detail.copied.clone())
        })
    };
    let copy = |app: &mut gpui::TestAppContext, key: &str| {
        root.update(app, |root, cx| root.copy_code(key, "ls", markdown_view::COPIED_FOR, cx));
    };
    copy(&mut app, "a");
    assert_eq!(app.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("ls"));
    app.executor().advance_clock(Duration::from_millis(1000));
    copy(&mut app, "b");
    app.executor().advance_clock(Duration::from_millis(1799));
    app.run_until_parked();
    assert_eq!(copied(&mut app).as_deref(), Some("b"));
    app.executor().advance_clock(Duration::from_millis(1));
    app.run_until_parked();
    assert_eq!(copied(&mut app), None);
}

// gasho-web's `MOVE_ERROR_MS`: why a worktree could not be put under another heading is told for 10 seconds.
#[test]
fn a_worktree_that_could_not_be_moved_is_told_for_ten_seconds() {
    let mut app = gpui::TestAppContext::single();
    let root = app.new(|cx| {
        let mut root = root_for_test("m1", "s1", cx);
        if let Screen::Connected(live) = &mut root.screen {
            live.machines.list = vec![
                serde_json::from_value(serde_json::json!({
                    "id": "m1", "name": "box", "connected": true,
                    "sessions": [{"sessionId": "s1", "managed": true, "cwd": "/repo", "status": "idle"}]
                }))
                .unwrap(),
            ]
            .into();
        }
        root
    });
    let key = worktree::key("m1", "/repo");
    root.update(&mut app, |root, cx| {
        let refused = Refused {
            key,
            reason: "見出しがありません".into(),
            drop: (1, 0),
        };
        root.show_move_error(&[refused], cx)
    });
    let told = |app: &mut gpui::TestAppContext| {
        root.read_with(app, |root, cx| {
            root.sidebar_view
                .read(cx)
                .move_error
                .as_ref()
                .map(|(text, _)| text.clone())
        })
    };
    assert_eq!(
        told(&mut app).as_ref().map(SharedString::as_str),
        Some("「repo」を移せませんでした（見出しがありません）。")
    );
    app.executor().advance_clock(MOVE_ERROR - Duration::from_millis(1));
    app.run_until_parked();
    assert!(told(&mut app).is_some());
    app.executor().advance_clock(Duration::from_millis(1));
    app.run_until_parked();
    assert_eq!(told(&mut app), None);
}

/// A BMP of `width` × `height` grey pixels, for an image to show.
pub(super) fn bmp(width: u32, height: u32) -> Vec<u8> {
    let data = (width * 3).div_ceil(4) * 4 * height;
    let mut bytes = b"BM".to_vec();
    bytes.extend((54 + data).to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(54u32.to_le_bytes());
    bytes.extend(40u32.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    bytes.extend(height.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(24u16.to_le_bytes());
    bytes.extend([0; 24]);
    bytes.resize(bytes.len() + data as usize, 0x80);
    bytes
}

/// A GIF of one pixel, black and white in turn, with a frame for each of `delays` (in 100ths of a second).
pub(super) fn gif(delays: &[u16]) -> Vec<u8> {
    let mut bytes = b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xff\xff\xff".to_vec();
    for (i, delay) in delays.iter().enumerate() {
        bytes.extend([0x21, 0xf9, 4, 4]);
        bytes.extend(delay.to_le_bytes());
        bytes.extend([0, 0]);
        bytes.extend([0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0]);
        // The pixel's color, in LZW.
        bytes.extend([2, 2, if i.is_multiple_of(2) { 0x44 } else { 0x4c }, 1, 0]);
    }
    bytes.push(0x3b);
    bytes
}

/// Connects `root` to the hub at `url` (a [`super::test_hub::ws_hub`]), as it connects once it has signed in.
pub(super) fn connect_for_test(root: &mut Root, url: &str, cx: &mut Context<Root>) {
    use std::{sync::mpsc, time::Duration};

    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    let (connected_tx, connected_rx) = mpsc::channel();
    let client = ws::Client::start(
        url,
        &root.connection.connected_for_test().device,
        ws::Options::default(),
        move |event| {
            if event == ws::Event::Connected {
                connected_tx.send(event).ok();
            }
        },
    )
    .unwrap();
    live.ws = Some((client, cx.spawn(async |_, _| {})));
    root.ws_event(connected_rx.recv_timeout(Duration::from_secs(5)).unwrap(), cx);
}

pub(super) fn root_for_test(open_machine: &str, open_session: &str, cx: &mut Context<Root>) -> Root {
    let inputs = [
        cx.new(|cx| TextInput::new(false, "", "", cx)),
        cx.new(|cx| TextInput::new(false, "", "", cx)),
    ];
    let launch = LaunchForms::new(cx);
    let overlay = {
        let root = cx.weak_entity();
        cx.new(|cx| OverlayHost::new(root, cx))
    };
    let composer = {
        let root = cx.weak_entity();
        cx.new(|cx| ComposerView::new(root, "", cx))
    };
    let connected = gasho_gpui::session::Connected {
        server: "http://127.0.0.1:0".into(),
        device: config::Device {
            device_id: "dev".into(),
            token: "tok".into(),
            name: "test".into(),
        },
        me: hub::Me {
            id: "dev".into(),
            name: "test".into(),
        },
    };
    let live = Live {
        link: Link::Online,
        direct: false,
        machines: Machines::default(),
        reaction_records: reactions::Records::default(),
        senju: screens::SenjuOps::default(),
        route: Route::Session {
            machine: open_machine.into(),
            session_id: open_session.into(),
        },
        ws: None,
        // Read with its turns asked for, which came without: the conversation as a whole until a test gives it
        // turns, as gasho-web's `fallback` (the pages show once it has them).
        detail: Some({
            let mut detail = Detail::new(open_machine, open_session, false);
            detail.transcript_mut().loaded = true;
            detail.transcript_mut().asked_turns = true;
            detail
        }),
        worktree_history: History::default(),
        trail: trail::Trail::default(),
        launch: launch.clone(),
        overlay: overlay.clone(),
        launch_open: LaunchOpen::default(),
        launch_left: Vec::new(),
        #[cfg(feature = "canary")]
        handoffs_left: Vec::new(),
        #[cfg(feature = "canary")]
        trusts: Default::default(),
        removing: Vec::new(),
        remove_in_turn: dialogs::RemoveInTurn::default(),
        tab_launch: None,
        starting: HashMap::new(),
        heading_launch: None,
        tab_launch_error: None,
        protocol: None,
        list_unread: false,
        app_update: false,
        unreadable: HashSet::new(),
        cloneable: Cloneable::default(),
        hidden: HiddenTranscripts::default(),
        watching: Watching::default(),
        at_work: reactions::AtWork::default(),
        #[cfg(feature = "canary")]
        question_bubbles: QuestionBubbles::default(),
        plugin_views: trial::PluginViews::default(),
        subtasks: trial::Subtasks::default(),
    };
    cx.observe_self(Root::parts_changed).detach();
    Root {
        agent: hub::agent(),
        download_agent: hub::download_agent(),
        path: Err("test".into()),
        screen: Screen::Connected(Box::new(live)),
        connection: connection::Connection::online_for_test(connected),
        inputs,
        code: None,
        focus: cx.focus_handle(),
        esc_is_back: cfg!(target_os = "android"),
        composer,
        plus_for_test: Vec::new(),
        sidebar: SidebarState::restore(&config::Sidebar::default()),
        lists: RefCell::new(None),
        sidebar_view: {
            let root = cx.weak_entity();
            cx.new(|_| SidebarView::new(root, &config::Sidebar::default()))
        },
        overlay,
        palette_opener: None,
        dialog_opener: None,
        dialog_focus: dialogs::DialogFocus::default(),
        show_server: false,
        last_opened: HashMap::new(),
        selected: None,
        selected_tab: None,
        kept_sidebar: None,
        restoring: false,
        message: None,
        notice: None,
        task: None,
        usage_tick: None,
        starting_tick: None,
        next_request: 0,
        terminal_controller: cx.new(|_| TerminalController::default()),
        file_reads: FileReads::default(),
        next_file_op: 0,
        images: vec![],
        header: SessionHeader {
            roomy: true,
            small: false,
        },
        popover: None,
        dismissed: None,
        written_on: None,
        pending_inputs: HashMap::new(),
        resends: HashMap::new(),
        outside_dismissed: OutsideDismissed::default(),
        outside_notices: HashMap::new(),
        menu: None,
        menu_opener: None,
        menu_keys: false,
        panel: SidePanel::None,
        dock: {
            let root = cx.weak_entity();
            cx.new(|cx| dock_panel::DockView::new(root, &config::PanelFlags::default(), cx))
        },
        panel_width: None,
        background_open: true,
        panel_edge: resize_edge::Edge::default(),
        edge_focus: resize_edge::EdgeFocus::new(cx),
        auth_stops: tab_stops::Stops::default(),
        banner_stops: tab_stops::Stops::default(),
        replace_moves: false,
        launch,
        home: {
            let root = cx.weak_entity();
            let tiles = home::TileOrder::new(&[], cx);
            cx.new(|cx| home::HomeView::new(root, tiles, cx))
        },
        just_chat: {
            let root = cx.weak_entity();
            cx.new(|cx| just_chat::JustChatView::new(root, cx))
        },
        drawn_page: None,
        tabs_view: {
            let root = cx.weak_entity();
            cx.new(|_| SessionTabsView::new(root, session_tabs::TabSort::new(BTreeMap::new())))
        },
        transcript_view: {
            let root = cx.weak_entity();
            cx.new(|_| TranscriptView::new(root))
        },
        pages_view: {
            let root = cx.weak_entity();
            cx.new(|cx| SessionPagesView::new(root, "", cx))
        },
        devices: {
            let root = cx.weak_entity();
            cx.new(|cx| devices::DevicesView::new(root, cx))
        },
        together: trial::Together::default(),
        setup: trial::ServerSetup::default(),
        plugins: {
            let root = cx.weak_entity();
            cx.new(|cx| plugins::PluginsView::new(root, cx))
        },
        app_badge: AppBadge::default(),
        desktop: desktop_notices::os(cx),
        #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
        allow_notices: desktop_notices::page(),
        #[cfg(any(target_family = "wasm", target_os = "android", all(test, target_os = "linux")))]
        pressed_notification: None,
        settings: {
            let root = cx.weak_entity();
            cx.new(|cx| settings::SettingsView::new(root, settings::Settings::default(), cx))
        },
        #[cfg(feature = "canary")]
        settings_modal: settings::modal::Modal::default(),
        #[cfg(feature = "canary")]
        monitor: settings::monitor::view(cx),
        accounts: {
            let root = cx.weak_entity();
            cx.new(|cx| accounts::AccountsView::new(root, cx))
        },
        automations: {
            let root = cx.weak_entity();
            cx.new(|cx| automations::AutomationsView::new(root, cx))
        },
        reactions: reactions::Reactions::default(),
        chat_text_size: config::CHAT_TEXT_DEFAULT,
        notify: config::Notify::default(),
        ctrl_enter_send: false,
        #[cfg(feature = "canary")]
        island: session_header::Island::new(false, cx),
        #[cfg(feature = "canary")]
        gassho: gassho::Gassho::default(),
        #[cfg(feature = "canary")]
        picked_theme: None,
        // On an OS in Japanese.
        #[cfg(feature = "canary")]
        language: settings::language::Picker::new(None, Some("ja-JP".into()), cx),
        window_active: false,
        updates: app_update::Updates::default(),
        parts: parts::Parts::new(cx),
    }
}

// As gasho-web's `FolderImage` (`loadFile`): an image of Claude's in the session's folder is asked for with file.get,
// by its path from the folder, once; and again once connected again, as the answer may not come over the connection
// lost.
#[test]
fn an_image_of_claude_s_in_the_session_s_folder_is_asked_for_with_file_get_once() {
    use serde_json::{Value, json};
    use std::{net::TcpListener, sync::mpsc, thread};

    gpui_platform::headless().run(|cx| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            while let Ok(tungstenite::Message::Text(text)) = socket.read() {
                sent_tx.send(serde_json::from_str::<Value>(&text).unwrap()).unwrap();
            }
        });

        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = ws::Client::start(
                &format!("http://{addr}"),
                &root.connection.connected_for_test().device,
                ws::Options::default(),
                move |event| {
                    if event == ws::Event::Connected {
                        let _ = connected_tx.send(());
                    }
                },
            )
            .unwrap();
            connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            live.ws = Some((client, cx.spawn(async |_, _| {})));
            live.detail.as_mut().unwrap().cwd = Some("/repo".into());

            root.read_reply_image("./docs/a.png", cx);
            root.read_reply_image("docs/a.png", cx);
            assert_eq!(
                sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(),
                json!({"type": "file.get", "machine": "m1", "sessionId": "s1", "path": "docs/a.png"})
            );
            assert!(
                sent_rx.recv_timeout(Duration::from_millis(300)).is_err(),
                "asked for once"
            );
            let detail = root.detail_ref().unwrap();
            assert!(matches!(detail.media.get("/repo/docs/a.png"), Some(Media::Reading(_))));

            root.read_failed_media_again(cx);
            let detail = root.detail_ref().unwrap();
            assert!(detail.media.get("/repo/docs/a.png").is_none());

            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            if let Some((client, _)) = live.ws.take() {
                client.join();
            }
        });
        server.join().unwrap();
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn older_history_retries_the_failed_page_and_stops_at_the_oldest_entry() {
    use serde_json::{Value, json};
    use std::{net::TcpListener, sync::mpsc, thread};

    gpui_platform::headless().run(|cx| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            for _ in 0..2 {
                let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                sent_tx.send(wire).unwrap();
            }
            // Asked for neither while the page was read nor once the oldest entry came.
            socket
                .get_ref()
                .set_read_timeout(Some(Duration::from_millis(500)))
                .unwrap();
            assert!(!matches!(socket.read(), Ok(tungstenite::Message::Text(_))));
        });

        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = ws::Client::start(
                &format!("http://{addr}"),
                &root.connection.connected_for_test().device,
                ws::Options::default(),
                move |event| {
                    if event == ws::Event::Connected {
                        let _ = connected_tx.send(());
                    }
                },
            )
            .unwrap();
            connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            live.ws = Some((client, cx.spawn(async |_, _| {})));

            let page = |start, error| HubToClient::TranscriptPage {
                machine: "m1".into(),
                session_id: "s1".into(),
                entries: vec![],
                start,
                total: 100,
                error,
                turns: None,
            };
            live.detail.as_mut().unwrap().set_awaited(Page::Latest);
            live.message_for_detail(page(50, None));
            live.load(Page::Older);
            assert!(!live.detail.as_ref().unwrap().can_load_older());
            live.load(Page::Older);

            live.message_for_detail(page(0, Some("履歴を取得できませんでした".into())));
            let detail = live.detail.as_ref().unwrap();
            assert_eq!(detail.transcript().start, 50);
            assert_eq!(detail.not_read(Page::Older), Some("履歴を取得できませんでした"));

            root.retry_older(cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let detail = live.detail.as_ref().unwrap();
            assert!(detail.awaited() == Some(Page::Older));
            assert!(detail.not_read(Page::Older).is_none());

            let expected = json!({
                "type": "transcript.get", "machine": "m1", "sessionId": "s1", "before": 50, "limit": PAGE
            });
            assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), expected);
            assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), expected);
            live.message_for_detail(page(0, None));
            assert!(!live.detail.as_ref().unwrap().can_load_older());
            live.load(Page::Older);
            assert!(live.detail.as_ref().unwrap().awaited().is_none());
            if let Some((client, _)) = live.ws.take() {
                client.join();
            }
        });
        server.join().unwrap();
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_pages_ask_for_the_turns_read_back_to_a_page_far_back_and_follow_the_latest() {
    use serde_json::{Value, json};
    use std::{net::TcpListener, sync::mpsc, thread};

    gpui_platform::headless().run(|cx| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            for _ in 0..2 {
                let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                sent_tx.send(wire).unwrap();
            }
        });

        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = ws::Client::start(
                &format!("http://{addr}"),
                &root.connection.connected_for_test().device,
                ws::Options::default(),
                move |event| {
                    if event == ws::Event::Connected {
                        let _ = connected_tx.send(());
                    }
                },
            )
            .unwrap();
            connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            live.ws = Some((client, cx.spawn(async |_, _| {})));
            live.machines.list = vec![MachineInfo {
                id: "m1".into(),
                connected: true,
                sessions: vec![SessionInfo {
                    session_id: "s1".into(),
                    status: SessionStatus::Idle,
                    ..SessionInfo::default()
                }],
                ..MachineInfo::default()
            }]
            .into();
            live.load(Page::Latest);
            assert!(live.detail.as_ref().unwrap().transcript().asked_turns);
            assert_eq!(
                sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(),
                json!({"type": "transcript.get", "machine": "m1", "sessionId": "s1", "limit": PAGE, "turns": true})
            );
            // While it is read with its turns, the pages say so (gasho-web's `SessionPages`).
            assert_eq!(live.shown_turns().map(<[_]>::len), Some(0));

            let page: HubToClient = serde_json::from_value(json!({
                "type": "transcript.page", "machine": "m1", "sessionId": "s1", "start": 100, "total": 110,
                "entries": (100..110).map(|i| json!({"uuid": format!("e{i}"), "role": "user", "blocks": []}))
                    .collect::<Vec<_>>(),
                "turns": [
                    {"index": 0, "uuid": "e0", "prompt": "最初"},
                    {"index": 60, "uuid": "e60", "prompt": "途中"},
                    {"index": 105, "uuid": "e105", "prompt": "最新"}
                ]
            }))
            .unwrap();
            live.message_for_detail(page);
            assert_eq!(live.shown_turns().map(<[_]>::len), Some(3));
            // The latest page's entries are loaded: nothing more is read.
            assert!(live.detail.as_ref().unwrap().awaited().is_none());

            // The first page is far back: what is before it is read at once.
            root.go_page(0, cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let detail = live.detail.as_ref().unwrap();
            assert!(detail.awaited() == Some(Page::Older));
            assert_eq!(detail.paging.current(3), 0);
            assert_eq!(
                sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(),
                json!({"type": "transcript.get", "machine": "m1", "sessionId": "s1", "before": 100, "limit": 100})
            );

            // A turn that began joins the list; the page shown stays where it is.
            let turn: HubToClient = serde_json::from_value(json!({
                "type": "transcript.turn", "machine": "m1", "sessionId": "s1",
                "turn": {"index": 110, "uuid": "e110", "prompt": "次"}
            }))
            .unwrap();
            assert!(live.message_for_detail(turn));
            assert_eq!(live.shown_turns().map(<[_]>::len), Some(4));
            assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 0);

            // Enter with nothing listed leaves the page and the list as they are.
            live.detail.as_mut().unwrap().paging.list_open = true;
            root.set_value(PAGE_QUERY, "どこにもない", cx);
            assert!(!root.pick_listed(cx));
            assert!(root.turn_list_open());
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 0);

            // The list narrows to the typed words, and Enter opens the first and closes the list.
            root.set_value(PAGE_QUERY, "途中", cx);
            assert!(root.pick_listed(cx));
            assert!(!root.turn_list_open());
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 1);

            // A row clicked in the list opens its page and closes the list.
            live.detail.as_mut().unwrap().paging.list_open = true;
            root.go_page(2, cx);
            assert!(!root.turn_list_open());
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 2);

            // Sent an instruction, the latest page is shown, and follows what comes.
            root.go_page(usize::MAX, cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            assert_eq!(live.detail.as_ref().unwrap().paging.current(4), 3);
            assert_eq!(live.detail.as_ref().unwrap().paging.current(5), 4);
            if let Some((client, _)) = live.ws.take() {
                client.join();
            }
        });
        server.join().unwrap();
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_skills_are_read_again_as_a_turn_begins() {
    use serde_json::{Value, json};
    use std::{net::TcpListener, sync::mpsc, thread};

    gpui_platform::headless().run(|cx| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            for _ in 0..3 {
                let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                sent_tx.send(wire).unwrap();
            }
        });
        let asked =
            json!({"type": "session.skills", "requestId": "gpui-skills-s1", "machine": "m1", "sessionId": "s1"});
        let answer = |ok: bool, names: &[&str]| -> HubToClient {
            serde_json::from_value(json!({
                "type": "command.result", "requestId": "gpui-skills-s1", "machine": "m1",
                "result": {"ok": ok, "skills": names.iter().map(|n| json!({"name": n})).collect::<Vec<_>>()}
            }))
            .unwrap()
        };
        let turn = |i: usize| -> HubToClient {
            serde_json::from_value(json!({
                "type": "transcript.turn", "machine": "m1", "sessionId": "s1",
                "turn": {"index": i, "uuid": format!("e{i}"), "prompt": "次"}
            }))
            .unwrap()
        };
        let names = |live: &Live| -> Vec<String> {
            let skills = live.detail.as_ref().unwrap().skills.as_deref().unwrap();
            skills.iter().map(|k| k.name.clone()).collect()
        };
        // As if the skills were read a minute ago.
        let age = |live: &mut Live| {
            let detail = live.detail.as_mut().unwrap();
            detail.skills_at = detail.skills_at.map(|at| at.checked_sub(SKILLS_FRESH).unwrap());
        };

        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = ws::Client::start(
                &format!("http://{addr}"),
                &root.connection.connected_for_test().device,
                ws::Options::default(),
                move |event| {
                    if event == ws::Event::Connected {
                        let _ = connected_tx.send(());
                    }
                },
            )
            .unwrap();
            connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            live.ws = Some((client, cx.spawn(async |_, _| {})));
            live.machines.list = vec![MachineInfo {
                id: "m1".into(),
                connected: true,
                can_list_skills: true,
                sessions: vec![SessionInfo {
                    session_id: "s1".into(),
                    status: SessionStatus::Idle,
                    ..SessionInfo::default()
                }],
                ..MachineInfo::default()
            }]
            .into();
            live.detail.as_mut().unwrap().transcript_mut().turns = Some(vec![]);

            // Read as the session opens.
            live.read_extras(USAGE_MAX_AGE_MS);
            assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), asked);
            live.message_for_detail(answer(true, &["a"]));
            assert_eq!(names(live), ["a"]);

            // A turn begun within the minute does not read them again.
            assert!(live.message_for_detail(turn(0)));
            assert!(live.detail.as_ref().unwrap().skills_request.is_none());

            // A turn changed, not begun, does not either.
            age(live);
            assert!(live.message_for_detail(turn(0)));
            assert!(live.detail.as_ref().unwrap().skills_request.is_none());

            // A turn begun a minute later does; a read that fails keeps the tags of the skills read before.
            assert!(live.message_for_detail(turn(1)));
            assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), asked);
            live.message_for_detail(answer(false, &[]));
            assert_eq!(names(live), ["a"]);

            // The skill added meanwhile is read with the next turn begun.
            assert!(live.message_for_detail(turn(2)));
            assert_eq!(sent_rx.recv_timeout(Duration::from_secs(5)).unwrap(), asked);
            live.message_for_detail(answer(true, &["a", "b"]));
            assert_eq!(names(live), ["a", "b"]);
            if let Some((client, _)) = live.ws.take() {
                client.join();
            }
        });
        server.join().unwrap();
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_pages_list_what_waits_and_put_the_card_in_place_of_the_box() {
    use serde_json::{Value, json};
    use std::{net::TcpListener, sync::mpsc, thread};

    gpui_platform::headless().run(|cx| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            for _ in 0..4 {
                let wire: Value = serde_json::from_str(socket.read().unwrap().to_text().unwrap()).unwrap();
                sent_tx.send(wire).unwrap();
            }
        });

        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = ws::Client::start(
                &format!("http://{addr}"),
                &root.connection.connected_for_test().device,
                ws::Options::default(),
                move |event| {
                    if event == ws::Event::Connected {
                        let _ = connected_tx.send(());
                    }
                },
            )
            .unwrap();
            connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            live.ws = Some((client, cx.spawn(async |_, _| {})));
            let machine = |requests: Value| -> MachineInfo {
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "canCancelInput": true,
                    "sessions": [{
                        "sessionId": "s1", "cwd": "/repo", "status": "waiting", "managed": true,
                        "pendingInputs": 2,
                        "queuedInputs": [
                            {"id": "q1", "text": "テストも足して", "next": false},
                            {"id": "q2", "text": "/model opus", "next": true}
                        ],
                        "permissionRequests": requests
                    }]
                }))
                .unwrap()
            };
            live.machines.list = vec![machine(json!([
                {"id": "p1", "toolName": "Bash", "input": "{}", "always": "Bash(ls:*)"}
            ]))]
            .into();
            let detail = live.detail.as_mut().unwrap();
            detail.transcript_mut().turns = Some(
                serde_json::from_value(json!([
                    {"index": 0, "uuid": "e0", "prompt": "最初"},
                    {"index": 4, "uuid": "e4", "prompt": "最新"}
                ]))
                .unwrap(),
            );

            // The card is over the message box, which stays to write in.
            let pages = live.composer_pages().unwrap();
            assert_eq!(pages.card.map(|r| r.id.as_str()), Some("p1"));
            assert_eq!((pages.prefix, pages.next_number), (None, 3));
            assert!(root.card_keyed("p1"));
            assert_eq!(root.visible_fields(cx), &[INPUT]);

            // What waits on the working server can be taken back; one typed into the work going on cannot.
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            let session = live.open_session().unwrap().1;
            let typed = Pending {
                text: "それと".into(),
                files: vec![],
                state: PendingState::Sent,
                request_id: "r0".into(),
                after: 4,
                while_working: true,
                sent_at: None,
                page: false,
                at: 0.,
            };
            let rows = composer::waiting_rows(
                std::slice::from_ref(&typed),
                session.queued_inputs.as_deref(),
                CLAUDE,
                3,
                true,
            );
            let notes: Vec<_> = rows.iter().map(|r| (r.note.as_str(), r.id.as_deref())).collect();
            assert_eq!(
                notes,
                [
                    ("今の手順が終わったら届きます · 取り消せません", None),
                    ("確認に答えたら届きます", Some("q1")),
                    ("作業が終わったら送ります · 3 件目になります", Some("q2")),
                ]
            );
            assert!(rows[0].uncancellable);
            // gasho-web's `joins`: Antigravity's one not typed as an instruction of its own (sent while it comes
            // back from hibernation or switches its effort level) goes into the work the one before begins.
            let rows = composer::waiting_rows(&[], session.queued_inputs.as_deref(), ANTIGRAVITY, 3, true);
            let notes: Vec<_> = rows.iter().map(|r| r.note.as_str()).collect();
            assert_eq!(
                notes,
                [
                    "前の指示の作業に加わります",
                    "作業が終わったら送ります · 3 件目になります"
                ]
            );
            root.cancel_input("q2", cx);
            let mut wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            assert!(wire.as_object_mut().unwrap().remove("requestId").is_some());
            assert_eq!(
                wire,
                json!({"type": "session.cancelInput", "machine": "m1", "sessionId": "s1", "inputId": "q2"})
            );

            // On an earlier page, the card says which turn asks.
            root.go_page(0, cx);
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            assert_eq!(live.composer_pages().unwrap().prefix, Some(2));
            // Back on the latest page, Esc right away is the one that moved there.
            root.go_page(usize::MAX, cx);
            assert!(root.detail_ref().unwrap().paging.just_moved());

            // 1 2 3 answer a permission: 2 allows from now on.
            assert!(!root.answer_card_key("4", cx));
            assert!(root.answer_card_key("2", cx));
            let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            assert_eq!(
                (&wire["permissionId"], &wire["decision"]),
                (&json!("p1"), &json!("always"))
            );

            // A question: Esc stops without answering; the numbers are not its.
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = vec![machine(json!([
                {"id": "p2", "toolName": "AskUserQuestion", "input": "{}",
                 "questions": [{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]}
            ]))]
            .into();
            root.sync_forms(cx);
            assert!(root.card_keyed("p2"));
            assert!(!root.answer_card_key("1", cx));
            assert!(root.answer_card_key("escape", cx));
            let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            assert_eq!(
                (&wire["permissionId"], &wire["decision"]),
                (&json!("p2"), &json!("deny"))
            );

            // A plan: Esc stops it, but not while what to change is written.
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = vec![machine(json!([
                {"id": "p3", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"}
            ]))]
            .into();
            root.sync_forms(cx);
            root.toggle_fold("revise-p3", cx);
            assert!(!root.answer_card_key("escape", cx));
            root.toggle_fold("revise-p3", cx);
            assert!(root.answer_card_key("escape", cx));
            let wire = sent_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            assert_eq!(
                (&wire["permissionId"], &wire["decision"]),
                (&json!("p3"), &json!("deny"))
            );

            // One that cannot be allowed from now on.
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = vec![machine(json!([
                {"id": "p4", "toolName": "Bash", "input": "{}"}
            ]))]
            .into();
            assert!(root.card_keyed("p4"));
            assert_eq!(root.visible_fields(cx), &[INPUT]);
            assert!(!root.answer_card_key("2", cx));

            if let Screen::Connected(live) = &mut root.screen
                && let Some((client, _)) = live.ws.take()
            {
                client.join();
            }
        });
        server.join().unwrap();
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

fn question_key(key: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: gpui::Keystroke::parse(key).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

fn question_session(requests: serde_json::Value) -> MachineInfo {
    serde_json::from_value(serde_json::json!({
        "id": "m1", "name": "box", "connected": true,
        "sessions": [{
            "sessionId": "s1", "cwd": "/repo", "status": "waiting", "managed": true,
            "permissionRequests": requests
        }]
    }))
    .unwrap()
}

#[test]
fn question_keys_select_one_radio_option_and_toggle_checkboxes() {
    use serde_json::json;

    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = vec![question_session(json!([
                {"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
                    {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]},
                    {"question": "どれ？", "multiSelect": true, "options": [{"label": "C"}, {"label": "D"}]}
                ]}
            ]))]
            .into();
            root.sync_forms(cx);

            let controls = root.form("p1").unwrap().question.as_ref().unwrap();
            let choice = |at: usize| controls.choice(0, at).handle.clone();
            let (first, other) = (choice(0), choice(2));
            // The radio buttons and the tile of その他: Space chooses, and the arrows go round the three, choosing.
            for (key, current, picked, chose_other, moved) in [
                ("space", 0, &[0][..], false, None),
                ("space", 0, &[0][..], false, None),
                ("space", 1, &[1][..], false, None),
                ("right", 1, &[][..], true, Some(other.clone())),
                ("right", 2, &[0][..], false, Some(first.clone())),
                ("up", 0, &[][..], true, Some(other.clone())),
                ("down", 2, &[0][..], false, Some(first.clone())),
                ("left", 0, &[][..], true, Some(other)),
            ] {
                let mut new_focus = None;
                root.question_option_key(
                    "p1",
                    (0, current, false),
                    &question_key(key),
                    |focus, _, _, _| new_focus = Some(focus.handle.clone()),
                    cx,
                );
                let draft = &root.form("p1").unwrap().draft;
                assert_eq!(draft.picked(0), picked, "{key}");
                assert_eq!(draft.is_other(0), chose_other, "{key}");
                assert_eq!(new_focus, moved, "{key}");
            }
            // The checkboxes, その他's too: Space chooses or no more, the arrows do nothing.
            for (key, at, picked, chose_other) in [
                ("space", 0, &[0][..], false),
                ("space", 1, &[0, 1][..], false),
                ("left", 1, &[0, 1][..], false),
                ("space", 2, &[0, 1][..], true),
                ("space", 1, &[0][..], true),
                ("space", 2, &[0][..], false),
                ("space", 0, &[][..], false),
            ] {
                root.question_option_key(
                    "p1",
                    (1, at, true),
                    &question_key(key),
                    |_, _, _, _| panic!("checkbox keys should leave focus in place"),
                    cx,
                );
                let draft = &root.form("p1").unwrap().draft;
                assert_eq!(draft.picked(1), picked, "{key} {at}");
                assert_eq!(draft.is_other(1), chose_other, "{key} {at}");
            }
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn only_the_answerable_question_sends_a_reply_by_enter_or_space() {
    for key in ["enter", "space"] {
        check_question_answer_key(key);
    }
}

fn check_question_answer_key(key: &'static str) {
    use serde_json::json;
    use std::sync::mpsc;

    gpui_platform::headless().run(move |cx| {
        let (url, sent) = test_hub::ws_hub(&["permission.answer"]);

        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let question =
                json!({"question": "どの方式にしますか？", "options": [{"label": "A 案"}, {"label": "B 案"}]});
            let machine: MachineInfo = serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true,
                "sessions": [{
                    "sessionId": "s1", "cwd": "/repo", "status": "waiting", "permissionRequests": [
                        {"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [question],
                         "unanswerable": "expired", "answerAsMessage": true},
                        {"id": "p2", "toolName": "AskUserQuestion", "input": "", "unanswerable": "undelivered",
                         "summary": "どの方式にしますか？"},
                        {"id": "p3", "toolName": "AskUserQuestion", "input": "{}", "questions": [question]}
                    ]
                }]
            }))
            .unwrap();
            let requests = &machine.sessions[0].permission_requests;
            assert!(matches!(
                permission_card(&requests[0], false),
                PermissionCard::Terminal("expired")
            ));
            assert!(matches!(
                permission_card(&requests[1], false),
                PermissionCard::Terminal("undelivered")
            ));
            assert!(matches!(
                permission_card(&requests[2], false),
                PermissionCard::Questions(_)
            ));

            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = ws::Client::start(
                &url,
                &root.connection.connected_for_test().device,
                ws::Options::default(),
                move |event| {
                    if event == ws::Event::Connected {
                        let _ = connected_tx.send(());
                    }
                },
            )
            .unwrap();
            connected_rx.recv_timeout(Duration::from_secs(5)).unwrap();
            live.ws = Some((client, cx.spawn(async |_, _| {})));
            live.machines.list = vec![machine].into();
            root.sync_forms(cx);

            assert!(root.form("p1").is_none());
            assert!(root.form("p2").is_none());
            let ready = |root: &Root, cx: &App| root.form("p3").unwrap().question_ready(root.detail_ref().unwrap(), cx);
            assert!(!ready(root, cx), "nothing chosen");
            root.answer("p1", PermissionDecision::Deny, cx);
            root.answer("p2", PermissionDecision::Allow, cx);
            root.toggle_option("p3", 0, 1, cx);
            assert!(ready(root, cx), "回答する can be pressed");
            for event in [
                question_key("tab"),
                question_key("shift-enter"),
                KeyDownEvent {
                    is_held: true,
                    ..question_key(key)
                },
            ] {
                root.question_answer_key("p3", &event, cx);
                assert!(root.detail_ref().unwrap().answers.is_empty());
            }
            root.question_answer_key("p3", &question_key(key), cx);

            let wire = sent();
            assert_eq!(wire["type"], "permission.answer");
            assert_eq!(wire["sessionId"], "s1");
            assert_eq!(wire["permissionId"], "p3");
            assert_eq!(wire["decision"], "allow");
            assert_eq!(wire["answers"], json!([{"picked": [1]}]));
            if let Screen::Connected(live) = &mut root.screen
                && let Some((client, _)) = live.ws.take()
            {
                client.join();
            }
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

/// Writes `text` into the message box with the cursor at `cursor`, as typed, and lets the lists look at it.
fn type_into_prompt(root: &mut Root, text: &str, cursor: usize, cx: &mut Context<Root>) {
    root.message_box(cx)
        .update(cx, |input, cx| input.set_text_at(text, cursor, cx));
    root.sync_slash(cx);
}

fn prompt_text(root: &Root, cx: &App) -> String {
    root.message_box(cx).read(cx).text().to_owned()
}

fn emoji_names(root: &Root, cx: &App) -> Option<Vec<&'static str>> {
    root.emoji_matches(cx)
        .map(|found| found.iter().map(|m| m.name).collect())
}

#[test]
fn the_emoji_are_looked_up_once_the_name_typed_changes() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            type_into_prompt(root, ":sm", 3, cx);
            assert_eq!(root.composer.read(cx).emoji_found, emoji::matches("sm"));
            type_into_prompt(root, ":smi", 4, cx);
            assert_eq!(root.composer.read(cx).emoji_found, emoji::matches("smi"));
            assert_ne!(emoji::matches("smi"), emoji::matches("sm"));
            type_into_prompt(root, ":smi ", 5, cx);
            assert!(root.composer.read(cx).emoji_found.is_empty());
            assert_eq!(emoji_names(root, cx), None);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_colon_list_shows_picks_and_closes() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            // No session open runs shell commands: "!" is prose as any other text.
            for before in ["見て ", "!echo "] {
                // Shown for the name typed, the first row picked.
                let text = format!("{before}:sm");
                type_into_prompt(root, &text, text.len(), cx);
                assert_eq!(
                    emoji_names(root, cx).unwrap()[..3],
                    ["smile", "smirk", "smiley"],
                    "{before}"
                );
                assert_eq!(root.detail_ref().unwrap().emoji_list.highlighted(), Some(0));

                // ↑↓ move the row, round the ends; Enter or Tab puts its emoji in place of ":sm".
                root.emoji_nav(Nav::Down, cx);
                assert_eq!(root.detail_ref().unwrap().emoji_list.highlighted(), Some(1));
                root.emoji_nav(Nav::Up, cx);
                root.emoji_nav(Nav::Up, cx);
                let last = root.emoji_matches(cx).unwrap().len() - 1;
                assert_eq!(root.detail_ref().unwrap().emoji_list.highlighted(), Some(last));
                root.emoji_nav(Nav::Down, cx);
                root.emoji_nav(Nav::Down, cx);
                root.emoji_nav(Nav::Enter, cx);
                root.sync_slash(cx);
                assert_eq!(prompt_text(root, cx), format!("{before}😏"));
                assert_eq!(
                    root.message_box(cx).read(cx).selected_range(),
                    text.len() - 3 + 4..text.len() - 3 + 4
                );
                assert_eq!(emoji_names(root, cx), None);

                // Esc closes it and leaves the text as it is, until another name is typed.
                let text = format!("{before}:tad");
                type_into_prompt(root, &text, text.len(), cx);
                assert_eq!(emoji_names(root, cx), Some(vec!["tada"]));
                root.emoji_nav(Nav::Close, cx);
                root.sync_slash(cx);
                assert_eq!(emoji_names(root, cx), None);
                assert_eq!(prompt_text(root, cx), text);
                let text = format!("{before}:tada");
                type_into_prompt(root, &text, text.len(), cx);
                assert_eq!(emoji_names(root, cx), Some(vec!["tada"]));

                // A row clicked is put in, the pointer moving the row to it first.
                root.hover_emoji(0, cx);
                root.pick_emoji("🎉", cx);
                root.sync_slash(cx);
                assert_eq!(prompt_text(root, cx), format!("{before}🎉"));
                assert_eq!(emoji_names(root, cx), None);
            }
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's `prompt-input.tsx`: the ":" list is shown only while `!shellMode`.
#[test]
fn the_colon_list_is_not_shown_in_a_shell_command() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| {
            let mut root = root_for_test("m1", "s1", cx);
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = vec![MachineInfo {
                    id: "m1".into(),
                    connected: true,
                    sessions: vec![SessionInfo {
                        session_id: "s1".into(),
                        managed: true,
                        status: SessionStatus::Idle,
                        ..SessionInfo::default()
                    }],
                    ..MachineInfo::default()
                }]
                .into();
            }
            root
        });
        root.update(cx, |root, cx| {
            for text in ["!echo :sm", "  !echo :tada"] {
                type_into_prompt(root, text, text.len(), cx);
                assert_eq!(emoji_names(root, cx), None, "{text}");
            }
            type_into_prompt(root, "echo :sm", "echo :sm".len(), cx);
            assert_eq!(emoji_names(root, cx).unwrap()[..3], ["smile", "smirk", "smiley"]);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_colon_list_opens_only_as_a_name_is_typed_and_leaves_the_slash_list_alone() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            // The cursor moved into a name already written does not open it: Enter there breaks the line.
            let text = "見て :tada と送る";
            type_into_prompt(root, text, text.len(), cx);
            assert_eq!(emoji_names(root, cx), None);
            type_into_prompt(root, text, "見て :tada".len(), cx);
            assert_eq!(emoji_names(root, cx), None);

            // A time, a URL and a "/" command are not names.
            for text in ["12:30", "https://example", "/sm", "/review"] {
                type_into_prompt(root, text, text.len(), cx);
                assert_eq!(emoji_names(root, cx), None, "{text}");
            }
            assert_eq!(root.composer.read(cx).slash_query.as_deref(), Some("review"));

            // A name no emoji has shows nothing, and Enter is the box's own.
            type_into_prompt(root, ":zzzzz", 6, cx);
            assert_eq!(emoji_names(root, cx), None);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn reads_only_the_open_session_notifications_while_the_window_is_active() {
    use serde_json::json;
    use std::sync::mpsc;

    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s2", cx));
        root.update(cx, |root, cx| {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (requests, received) = mpsc::channel();
            let server = std::thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut socket = tungstenite::accept(stream).unwrap();
                while let Ok(tungstenite::Message::Text(text)) = socket.read() {
                    let message: serde_json::Value = serde_json::from_str(&text).unwrap();
                    if matches!(message["type"].as_str(), Some("notification.read" | "latest.check")) {
                        requests.send(message).unwrap();
                    }
                }
            });
            let (events, connection) = mpsc::channel();
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let client = ws::Client::start(
                &format!("http://{addr}"),
                &root.connection.connected_for_test().device,
                ws::Options {
                    poll: Duration::from_millis(10),
                    ..ws::Options::default()
                },
                move |event| {
                    let _ = events.send(event);
                },
            )
            .unwrap();
            loop {
                match connection.recv_timeout(Duration::from_secs(5)).unwrap() {
                    ws::Event::Connected => break,
                    ws::Event::Connecting => continue,
                    other => panic!("unexpected ws event: {other:?}"),
                }
            }
            live.ws = Some((client, cx.spawn(async |_, _| {})));
            let event = |msg| ws::Event::Message(serde_json::from_value(msg).unwrap());
            let notice = |id, machine, session_id| json!({"id": id, "machine": machine, "sessionId": session_id});
            let incoming = |id| event(json!({"type": "notification", "notification": notice(id, "m1", "s1")}));
            let ack = |ids| event(json!({"type": "notification.read", "ids": ids}));
            let next_request = || received.recv_timeout(Duration::from_secs(5)).unwrap();

            root.go(Route::Home, cx);
            root.window_activation_changed(true, cx);
            root.ws_event(
                event(json!({
                    "type": "snapshot",
                    "machines": [
                        {"id": "m1", "name": "box", "connected": true, "sessions": [
                            {"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true,
                             "previousSessionIds": ["old-s1"]}
                        ]},
                        {"id": "m2", "name": "box2", "connected": true, "sessions": [
                            {"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}
                        ]}
                    ],
                    "notifications": [
                        notice("open", "m1", "s1"), notice("before-clear", "m1", "old-s1"),
                        notice("other-session", "m1", "s2"), notice("other-machine", "m2", "s1")
                    ]
                })),
                cx,
            );
            root.go(
                Route::Session {
                    machine: "m1".into(),
                    session_id: "s1".into(),
                },
                cx,
            );
            assert_eq!(
                next_request(),
                json!({"type": "notification.read", "ids": ["open", "before-clear"]})
            );
            root.ws_event(ack(json!(["open", "before-clear"])), cx);

            root.ws_event(incoming("new"), cx);
            assert_eq!(next_request(), json!({"type": "notification.read", "ids": ["new"]}));
            root.ws_event(ack(json!(["new"])), cx);

            root.window_activation_changed(false, cx);
            root.ws_event(incoming("background"), cx);
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            // A request queued after the notification proves no read was sent while in the background.
            live.send(&ClientToHub::LatestCheck).unwrap();
            assert_eq!(next_request(), json!({"type": "latest.check"}));
            root.window_activation_changed(true, cx);
            assert_eq!(
                next_request(),
                json!({"type": "notification.read", "ids": ["background"]})
            );
            root.ws_event(ack(json!(["background"])), cx);

            root.go(Route::Home, cx);
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            let unread: Vec<_> = live
                .machines
                .listed_notifications()
                .filter(|n| !n.read)
                .map(|n| n.id.as_str())
                .collect();
            assert_eq!(unread, ["other-session", "other-machine"]);
            assert_eq!(live.machines.unread(), 2);

            let (client, _) = live.ws.take().unwrap();
            client.join();
            server.join().unwrap();
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn remove_command_asks_in_the_dialog_and_cancel_keeps_the_session() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected a connected screen");
            };
            live.machines.list.push(
                serde_json::from_value(serde_json::json!({
                    "id": "m1",
                    "name": "box",
                    "connected": true,
                    "daemonVersion": "0.9.0",
                    "sessions": [{
                        "sessionId": "s1",
                        "cwd": "/repo",
                        "managed": true,
                        "status": "idle",
                        "lastActivityAt": 100.0
                    }]
                }))
                .unwrap(),
            );
            root.set_value(PALETTE, "削除", cx);

            for (managed, connected, version, reason) in [
                (false, true, "0.9.0", Some("セッションを開いているときに使えます。")),
                (true, false, "0.9.0", Some("box はオフラインです。")),
                (
                    true,
                    true,
                    "0.8.0",
                    Some("box の gasho-daemon を 0.9.0 以上に更新すると使えます。"),
                ),
                (true, true, "0.9.0", None),
            ] {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                let machine = &mut live.machines.list[0];
                machine.sessions[0].managed = managed;
                machine.connected = connected;
                machine.daemon_version = Some(version.into());
                let Screen::Connected(live) = &root.screen else {
                    unreachable!();
                };
                let palette = root.palette_entries(live, &root.lists(live, cx), cx);
                let remove = palette.iter().find(|e| e.command == Command::RemoveSession).unwrap();
                assert_eq!(remove.keys, ["Ctrl", "Alt", "W"]);
                assert_eq!(remove.unavailable.as_deref(), reason);
                assert_eq!(
                    root.palette_rows(cx, |entries, rows| rows
                        .iter()
                        .map(|&i| (entries[i].command.clone(), entries[i].unavailable.is_none()))
                        .collect::<Vec<_>>()),
                    vec![(Command::RemoveSession, reason.is_none())]
                );

                root.notice = None;
                if let Screen::Connected(live) = &mut root.screen {
                    live.drop_dialog(cx);
                }
                root.ask_remove_open(cx);
                assert_eq!(
                    root.notice.as_ref().map(|notice| notice.as_ref()),
                    if managed { reason } else { None }
                );
                let asks = matches!(&root.screen, Screen::Connected(live)
                    if matches!(live.dialog(cx), Some(dialogs::Dialog::SessionRemove(_))));
                assert_eq!(asks, reason.is_none());
                assert_eq!(root.next_request, 0);
            }

            root.close_modal(cx);
            assert!(matches!(&root.screen, Screen::Connected(live) if live.dialog(cx).is_none()));
            assert!(root.detail_ref().unwrap().transcript().is_for("m1", "s1"));
            root.remove_asked(cx);
            assert_eq!(root.next_request, 0);

            root.ask_remove_open(cx);
            root.remove_asked(cx);
            assert_eq!(root.next_request, 1);

            let Screen::Connected(live) = &mut root.screen else {
                unreachable!();
            };
            live.route = Route::Home;
            live.detail = None;
            let Screen::Connected(live) = &root.screen else {
                unreachable!();
            };
            let palette = root.palette_entries(live, &root.lists(live, cx), cx);
            let remove = palette.iter().find(|e| e.command == Command::RemoveSession).unwrap();
            assert_eq!(
                remove.unavailable.as_deref(),
                Some("セッションを開いているときに使えます。")
            );
            assert_eq!(
                root.palette_rows(cx, |entries, rows| rows
                    .iter()
                    .map(|&i| (entries[i].command.clone(), entries[i].unavailable.is_none()))
                    .collect::<Vec<_>>()),
                vec![(Command::RemoveSession, false)]
            );
            root.notice = None;
            root.ask_remove_open(cx);
            assert!(root.notice.is_none());
            assert!(root.detail_ref().is_none());
            assert_eq!(root.next_request, 1);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn a_message_typed_in_is_shown_until_recorded_kept_waiting_or_while_the_session_works() {
    let now = Instant::now();
    let settled = |queued: bool, shell: bool, busy: bool| {
        let mut pending = Pending {
            text: "それと".into(),
            files: vec![],
            state: PendingState::Sending,
            request_id: "r1".into(),
            after: 3,
            while_working: true,
            sent_at: Some(now),
            page: false,
            at: 0.,
        };
        pending.settle(queued, shell, busy, now);
        (pending.state, pending.while_working, pending.sent_at.is_some())
    };
    // Kept by gasho-hub until the session is idle: no time runs on it, whatever it is.
    assert_eq!(settled(true, false, true), (PendingState::Queued, false, false));
    assert_eq!(settled(true, true, false), (PendingState::Queued, false, false));
    // Typed in while the session is idle: it goes a while after, should the conversation not show it.
    assert_eq!(settled(false, false, false), (PendingState::Sent, false, true));
    assert_eq!(settled(false, true, false), (PendingState::Sent, false, true));
    // Typed in while it works: a message waits in Claude Code, and a shell command runs, as long as it works.
    assert_eq!(settled(false, false, true), (PendingState::Sent, true, false));
    assert_eq!(settled(false, true, true), (PendingState::Sent, false, false));
    // Sent as the newest page while the session was stopped, it is the work going on, should it work already.
    let mut page = Pending {
        text: "直して".into(),
        files: vec![],
        state: PendingState::Sending,
        request_id: "r2".into(),
        after: 3,
        while_working: false,
        sent_at: None,
        page: true,
        at: 0.,
    };
    page.settle(false, false, true, now);
    assert_eq!((page.state, page.while_working), (PendingState::Sent, false));
    assert!(page.at > 0., "the time it was typed in");
}

// gasho-web's `submit`: an input not taken comes back to its own session's box (its draft, while another session is
// open), into an empty one only; the open session's box is untouched.
#[test]
fn an_input_not_taken_goes_back_to_its_own_session_s_draft() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s2", cx));
        let key_a = ("m1".to_owned(), "s1".to_owned());
        root.update(cx, |root, cx| {
            root.message_box(cx).update(cx, |i, cx| i.set_text("typing in B", cx));
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(Sending::for_test(("m1", "s1"), "req-a", "hello from A"));
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(Sending::for_test(("m1", "s1"), "req-a2", "again from A"));
            let err: CommandResult =
                serde_json::from_value(serde_json::json!({ "ok": false, "error": "boom" })).unwrap();
            root.handle_input_result("req-a", &err, cx);
            assert_eq!(
                root.composer.read(cx).drafts.get(&key_a).map(|d| d.text.as_str()),
                Some("hello from A")
            );
            assert_eq!(root.message_box(cx).read(cx).text(), "typing in B");
            // A second one not taken does not write over what came back first.
            root.handle_input_result("req-a2", &err, cx);
            assert_eq!(
                root.composer.read(cx).drafts.get(&key_a).map(|d| d.text.as_str()),
                Some("hello from A")
            );
            assert!(root.composer.read(cx).sending_inputs.is_empty());
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's `unsent`: inputs whose results the connection took are kept, not put back at once; 入力欄に戻す puts
// the oldest back after what was typed since, and 閉じる forgets it; the conversation showing one drops it.
#[test]
fn inputs_whose_results_were_lost_wait_to_be_put_back() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        let key = ("m1".to_owned(), "s1".to_owned());
        root.update(cx, |root, cx| {
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(Sending::for_test(("m1", "s1"), "r1", "first"));
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(Sending::for_test(("m1", "s1"), "r2", "second"));
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(Sending::for_test(("m1", "s1"), "r3", "third"));
            root.clear_inflight_inputs(cx);
            assert!(root.composer.read(cx).sending_inputs.is_empty());
            let texts = |root: &Root, cx: &App| {
                root.composer.read(cx).unsent[&key]
                    .iter()
                    .map(|u| u.text.clone())
                    .collect::<Vec<_>>()
            };
            assert_eq!(texts(root, cx), ["first", "second", "third"]);
            assert_eq!(root.message_box(cx).read(cx).text(), "", "not put back at once");

            root.composer.as_mut(cx).unsent.get_mut(&key).unwrap().drain(..2);
            assert_eq!(texts(root, cx), ["third"]);
        });
        root.update(cx, |root, cx| {
            // Nothing else waits: the conversation is looked through all the same.
            assert!(root.pending_inputs.is_empty());
            let mut show = |uuid: &str, ts: &str, text: &str| -> usize {
                let entry = serde_json::json!({
                    "uuid": uuid, "ts": ts, "role": "user", "blocks": [{"type": "text", "text": text}]
                });
                let mut transcript = root.detail_mut().unwrap().transcript_mut();
                transcript.entries.push(serde_json::from_value(entry).unwrap());
                drop(transcript);
                root.settle_open_pending(cx);
                root.composer.read(cx).unsent.get(&key).map_or(0, Vec::len)
            };
            assert_eq!(show("u1", "2020-01-01T00:00:00Z", "third"), 1, "of before it was sent");
            assert_eq!(show("u2", "2100-01-01T00:00:00Z", "third time"), 1, "another");
            assert_eq!(
                show("u3", "2100-01-01T00:00:00Z", "third"),
                0,
                "the conversation shows it"
            );
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn end_outside_routes_to_remaining_session_or_empty_worktree_and_batches_over_100() {
    let mut all_ids: Vec<String> = (0..105).map(|i| format!("ext-{i}")).collect();
    let batch1 = dialogs::take_end_batch(&mut all_ids);
    let batch2 = dialogs::take_end_batch(&mut all_ids);
    assert_eq!(batch1.len(), 100);
    assert_eq!(batch2.len(), 5);
    assert!(all_ids.is_empty());

    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "ext-b", cx));
        root.update(cx, |root, cx| {
            let machine: MachineInfo = serde_json::from_value(serde_json::json!({
                "id": "m1",
                "name": "box",
                "connected": true,
                "canEnd": true,
                "sessions": [
                    {
                        "sessionId": "managed-a",
                        "cwd": "/repo",
                        "managed": true,
                        "status": "idle",
                        "lastActivityAt": 200.0
                    },
                    {
                        "sessionId": "ext-b",
                        "cwd": "/repo",
                        "managed": false,
                        "status": "idle",
                        "pid": 1234,
                        "lastActivityAt": 100.0
                    },
                    {
                        "sessionId": "ext-only",
                        "cwd": "/repo2",
                        "managed": false,
                        "status": "idle",
                        "pid": 5678,
                        "lastActivityAt": 100.0
                    }
                ]
            }))
            .unwrap();
            let key_repo = worktree::key("m1", "/repo");
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = vec![machine].into();
                live.show_dialog(
                    dialogs::Dialog::EndOutside(dialogs::EndOutside {
                        machine: "m1".into(),
                        machine_name: "box".into(),
                        worktree_path: "/repo".into(),
                        worktree_key: key_repo.clone(),
                        sessions: vec![],
                        busy: Some(dialogs::Asked::for_test("req-1")),
                        pending: vec![],
                        ended_so_far: vec![],
                        warnings: vec![],
                    }),
                    cx,
                );
            }
            let res: CommandResult =
                serde_json::from_value(serde_json::json!({ "ok": true, "ended": ["ext-b"] })).unwrap();
            root.dialog_result("req-1", &res, cx);
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            assert!(live.dialog(cx).is_none());
            assert_eq!(
                live.route,
                Route::Session {
                    machine: "m1".into(),
                    session_id: "managed-a".into(),
                }
            );
            assert!(root.outside_notices.contains_key(&key_repo));

            // When no sessions remain in the worktree (even across >100 batched ends), route to Route::Worktree
            // and report the combined count from all batches.
            let key_repo2 = worktree::key("m1", "/repo2");
            if let Screen::Connected(live) = &mut root.screen {
                live.route = Route::Session {
                    machine: "m1".into(),
                    session_id: "ext-only".into(),
                };
                live.show_dialog(
                    dialogs::Dialog::EndOutside(dialogs::EndOutside {
                        machine: "m1".into(),
                        machine_name: "box".into(),
                        worktree_path: "/repo2".into(),
                        worktree_key: key_repo2.clone(),
                        sessions: vec![],
                        busy: Some(dialogs::Asked::for_test("req-2")),
                        pending: vec![],
                        ended_so_far: (0..100).map(|i| format!("prior-{i}")).collect(),
                        warnings: vec![],
                    }),
                    cx,
                );
            }
            let res2: CommandResult =
                serde_json::from_value(serde_json::json!({ "ok": true, "ended": ["ext-only"] })).unwrap();
            root.dialog_result("req-2", &res2, cx);
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            assert!(live.dialog(cx).is_none());
            assert_eq!(
                live.route,
                Route::Worktree {
                    machine: "m1".into(),
                    path: "/repo2".into(),
                }
            );
            assert_eq!(
                root.outside_notices.get(&key_repo2).map(|s| s.as_ref()),
                Some(outside::end_notice(101, None).as_str())
            );

            // Follow-up batch failure: viewing an ended session from batch 1 must navigate away immediately (not
            // stay stranded on the ended session), and retrying the remaining batch must preserve prior ended count
            // and warnings in the final notice.
            let key_repo3 = worktree::key("m1", "/repo3");
            let machine3: MachineInfo = serde_json::from_value(serde_json::json!({
                "id": "m1",
                "name": "box",
                "connected": true,
                "canEnd": true,
                "sessions": [
                    {
                        "sessionId": "managed-keep",
                        "cwd": "/repo3",
                        "managed": true,
                        "status": "idle",
                        "lastActivityAt": 50.0
                    },
                    {
                        "sessionId": "ext-1",
                        "cwd": "/repo3",
                        "managed": false,
                        "status": "idle",
                        "pid": 1001,
                        "lastActivityAt": 300.0
                    },
                    {
                        "sessionId": "ext-2",
                        "cwd": "/repo3",
                        "managed": false,
                        "status": "idle",
                        "pid": 1002,
                        "lastActivityAt": 200.0
                    }
                ]
            }))
            .unwrap();
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = vec![machine3].into();
                live.route = Route::Session {
                    machine: "m1".into(),
                    session_id: "ext-1".into(),
                };
                live.show_dialog(
                    dialogs::Dialog::EndOutside(dialogs::EndOutside {
                        machine: "m1".into(),
                        machine_name: "box".into(),
                        worktree_path: "/repo3".into(),
                        worktree_key: key_repo3.clone(),
                        sessions: vec![
                            dialogs::OutsideRow {
                                session_id: "ext-1".into(),
                                pid: Some(1001),
                                name: "ext-1".into(),
                                dot: theme::rgb(0),
                                time: None,
                                working: false,
                            },
                            dialogs::OutsideRow {
                                session_id: "ext-2".into(),
                                pid: Some(1002),
                                name: "ext-2".into(),
                                dot: theme::rgb(0),
                                time: None,
                                working: false,
                            },
                        ],
                        busy: Some(dialogs::Asked::for_test("req-b1")),
                        pending: vec!["ext-2".into()],
                        ended_so_far: vec![],
                        warnings: vec![],
                    }),
                    cx,
                );
            }
            // Batch 1 ends ext-1 (with warning), then batch 2 send fails (ws is None in test).
            let res_b1: CommandResult = serde_json::from_value(serde_json::json!({
                "ok": true,
                "ended": ["ext-1"],
                "warning": "warn-1"
            }))
            .unwrap();
            root.dialog_result("req-b1", &res_b1, cx);
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            // Immediately switched off ended ext-1 to non-pending managed-keep despite batch 2 error.
            assert_eq!(
                live.route,
                Route::Session {
                    machine: "m1".into(),
                    session_id: "managed-keep".into(),
                }
            );
            let Some(dialogs::Dialog::EndOutside(d)) = live.dialog(cx) else {
                panic!("dialog must stay open showing batch-2 send error");
            };
            assert!(dialogs::told::last().is_some() && d.busy.is_none());
            assert_eq!(d.ended_so_far, vec!["ext-1".to_owned()]);
            assert_eq!(d.warnings, vec!["warn-1".to_owned()]);
            assert_eq!(d.sessions.len(), 1);
            assert_eq!(d.sessions[0].session_id, "ext-2");

            // Attach a live loopback WebSocket so retrying via confirm_end_outside exercises the real Ok(request_id)
            // send branch and preserves prior ended_so_far and warnings.
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            let (sent_tx, sent_rx) = std::sync::mpsc::channel::<String>();
            let server = std::thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                let mut sock = tungstenite::accept(stream).unwrap();
                if let Ok(tungstenite::Message::Text(text)) = sock.read() {
                    let _ = sent_tx.send(text.to_string());
                }
                let _ = sock.close(None);
            });
            let (ev_tx, ev_rx) = std::sync::mpsc::channel();
            let ws_client = ws::Client::start(
                &format!("http://{addr}"),
                &config::Device {
                    device_id: "dev".into(),
                    token: "tok".into(),
                    name: "test".into(),
                },
                ws::Options {
                    poll: std::time::Duration::from_millis(10),
                    ..ws::Options::default()
                },
                move |ev| {
                    let _ = ev_tx.send(ev);
                },
            )
            .unwrap();
            loop {
                match ev_rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap() {
                    ws::Event::Connected => break,
                    ws::Event::Connecting => continue,
                    other => panic!("unexpected ws event before connected: {other:?}"),
                }
            }
            if let Screen::Connected(live) = &mut root.screen {
                live.ws = Some((ws_client, cx.spawn(async |_, _| {})));
            }

            root.confirm_end_outside(cx);
            let retry_req_id = {
                let Screen::Connected(live) = &root.screen else {
                    panic!("expected connected screen");
                };
                let Some(dialogs::Dialog::EndOutside(d)) = live.dialog(cx) else {
                    panic!("dialog must remain open while retry request is in flight");
                };
                assert_eq!(dialogs::told::last(), None);
                assert_eq!(d.ended_so_far, vec!["ext-1".to_owned()]);
                assert_eq!(d.warnings, vec!["warn-1".to_owned()]);
                let asked = d
                    .busy
                    .as_ref()
                    .expect("confirm_end_outside must issue retry request_id");
                asked.request_id.clone()
            };
            let wire: serde_json::Value =
                serde_json::from_str(&sent_rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap()).unwrap();
            assert_eq!(wire["type"], "session.end");
            assert_eq!(wire["requestId"], retry_req_id);
            assert_eq!(wire["sessionIds"], serde_json::json!(["ext-2"]));

            // Completing the retry request reports combined count (2) and combined warnings.
            let res_b2: CommandResult = serde_json::from_value(serde_json::json!({
                "ok": true,
                "ended": ["ext-2"],
                "warning": "warn-2"
            }))
            .unwrap();
            root.dialog_result(&retry_req_id, &res_b2, cx);
            if let Screen::Connected(live) = &mut root.screen
                && let Some((client, _)) = live.ws.take()
            {
                client.stop();
            }
            server.join().unwrap();
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            assert!(live.dialog(cx).is_none());
            assert_eq!(
                root.outside_notices.get(&key_repo3).map(|s| s.as_ref()),
                Some(outside::end_notice(2, Some("warn-1 / warn-2")).as_str())
            );
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

/// The home of a root just connected, waiting for its first snapshot, that had `selected` open last.
fn restoring_root(selected: Option<String>, cx: &mut Context<Root>) -> Root {
    let mut root = root_for_test("m1", "s0", cx);
    if let Screen::Connected(live) = &mut root.screen {
        live.route = Route::Home;
        live.detail = None;
    }
    root.selected = selected;
    root.restoring = true;
    root
}

/// A snapshot of the working server m1, with the sessions s1 and s2 (used last) in the folder /repo.
fn snapshot_of_m1(connected: bool) -> ws::Event {
    ws::Event::Message(
        serde_json::from_value(serde_json::json!({
            "type": "snapshot",
            "machines": [{
                "id": "m1",
                "name": "box",
                "connected": connected,
                "sessions": [
                    {"sessionId": "s1", "managed": true, "cwd": "/repo", "status": "idle", "lastActivityAt": 100.0},
                    {"sessionId": "s2", "managed": true, "cwd": "/repo", "status": "idle", "lastActivityAt": 200.0}
                ]
            }]
        }))
        .unwrap(),
    )
}

fn route_of(root: &Root) -> Route {
    let Screen::Connected(live) = &root.screen else {
        panic!("expected connected screen");
    };
    live.route.clone()
}

#[test]
fn closing_the_home_launcher_and_the_sidebar_dialog_uses_their_own_placement() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| restoring_root(None, cx));
        root.update(cx, |root, cx| {
            root.new_session(LaunchPlacement::Home, cx);
            assert_eq!(route_of(root), Route::Home);
            assert!(!root.modal_open(cx));

            root.close_modal(cx);
            root.launcher_machine("m2", cx);
            let launcher = root.launcher(cx).unwrap();
            assert!(launcher.placement == LaunchPlacement::Home);
            assert_eq!(launcher.machine, "m2");
            assert!(!root.modal_open(cx));

            root.close_launcher(cx);
            assert!(root.launcher(cx).is_none());
            assert_eq!(route_of(root), Route::Home);

            root.ws_event(snapshot_of_m1(true), cx);
            root.new_session(LaunchPlacement::Home, cx);
            root.set_value(LAUNCH_NAME, "ホームから", cx);
            root.new_session(LaunchPlacement::Modal, cx);
            assert!(root.modal_open(cx));
            assert!(root.launcher(cx).unwrap().placement == LaunchPlacement::Modal);
            assert!(root.value(LAUNCH_NAME, cx).is_empty());
            // gasho-web's home form is its own: back as it was once the dialog closes.
            root.close_modal(cx);
            let launcher = root.launcher(cx).unwrap();
            assert!(launcher.placement == LaunchPlacement::Home);
            assert_eq!(root.value(LAUNCH_NAME, cx), "ホームから");
            assert_eq!(route_of(root), Route::Home);

            // …and gone with the home, once another screen opened meanwhile.
            root.new_session(LaunchPlacement::Modal, cx);
            root.go(Route::Devices, cx);
            root.go(Route::Home, cx);
            assert!(root.launcher(cx).is_none());
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

/// A working server m1 that starts sessions in /a or /b (gasho-daemon 0.10.0), and m2 that also can.
fn launchable() -> ws::Event {
    ws::Event::Message(
        serde_json::from_value(serde_json::json!({
            "type": "snapshot",
            "machines": [
                {"id": "m1", "name": "box", "connected": true, "canLaunch": true, "folders": ["/a", "/b"],
                 "daemonVersion": "0.10.0", "sessions": []},
                {"id": "m2", "name": "other", "connected": true, "canLaunch": true, "folders": ["/c"],
                 "daemonVersion": "0.10.0", "sessions": []}
            ]
        }))
        .unwrap(),
    )
}

fn asked_trust(root: &mut Root, machine: &str, cwd: &str, cx: &mut App) {
    let launch = Launch::at(machine, cwd);
    let warnings = vec![];
    root.change_launcher(cx, |launcher| {
        launcher.flow = LaunchFlow::NeedsTrust { launch, warnings }
    });
}

// gasho-web's `onChange` of the folder: picked anew or typed anew, Claude Code's question goes and 「起動する」 is
// back; the folder is picked from the list, the last choice typed in.
#[test]
fn picking_or_typing_another_folder_takes_the_trust_question_away() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| restoring_root(None, cx));
        root.update(cx, |root, cx| {
            root.ws_event(launchable(), cx);
            root.new_session(LaunchPlacement::Modal, cx);
            assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), "/a".into())));
            asked_trust(root, "m1", "/a", cx);
            root.pick_launch_folder(Some("/b".into()), cx);
            assert_eq!(root.launcher(cx).unwrap().flow, LaunchFlow::Idle);
            assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), "/b".into())));

            root.pick_launch_folder(None, cx);
            assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), String::new())));
            assert_eq!(root.visible_fields(cx), &[LAUNCH_NAME, FOLDER]);
            asked_trust(root, "m1", "/x", cx);
            root.set_value(FOLDER, "/x/y", cx);
            root.folder_typed(cx);
            assert_eq!(root.launcher(cx).unwrap().flow, LaunchFlow::Idle);
            assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), "/x/y".into())));
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's `machine`: the working server picked, while it can start one; else the first that can, with its first
// folder, and Claude Code's question asked on the one before is gone.
#[test]
fn the_launcher_moves_to_another_working_server_when_the_one_picked_goes() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| restoring_root(None, cx));
        root.update(cx, |root, cx| {
            root.ws_event(launchable(), cx);
            root.new_session(LaunchPlacement::Home, cx);
            root.launcher_machine("m2", cx);
            assert_eq!(root.launcher_cwd(cx), Some(("m2".into(), "/c".into())));
            asked_trust(root, "m2", "/c", cx);
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list[1].connected = false;
            }
            assert_eq!(root.launcher_cwd(cx), Some(("m1".into(), "/a".into())));
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            let stops = launcher::stops(live, live.launch_form(cx).unwrap().read(cx), cx);
            assert!(stops.contains(&(dialogs::Stop::Control(dialogs::Control::Launch), true)));
            assert!(
                !stops
                    .iter()
                    .any(|(s, _)| *s == dialogs::Stop::Control(dialogs::Control::Trust))
            );
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's form is all HTML controls: Tab goes through each, in the order they show, past those disabled.
#[test]
fn tab_goes_through_every_control_of_the_launcher_in_order() {
    use dialogs::{Control, Stop};
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| restoring_root(None, cx));
        root.update(cx, |root, cx| {
            root.ws_event(launchable(), cx);
            root.new_session(LaunchPlacement::Modal, cx);
            let order = |root: &Root, cx: &App| {
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                launcher::stops(live, live.launch_form(cx).unwrap().read(cx), cx)
            };
            assert_eq!(
                order(root, cx),
                [
                    (Stop::Control(Control::Close), true),
                    (Stop::Control(Control::LaunchMachine), true),
                    (Stop::Field(LAUNCH_NAME), true),
                    (Stop::Control(Control::Tip), true),
                    (Stop::Control(Control::LaunchFolder), true),
                    (Stop::Control(Control::ToolFolder), true),
                    (Stop::Control(Control::ToolClone), true),
                    (Stop::Control(Control::Launch), true),
                ]
            );
            root.pick_launch_folder(None, cx);
            asked_trust(root, "m1", "/a", cx);
            assert_eq!(
                order(root, cx)[3..],
                [
                    (Stop::Control(Control::Tip), true),
                    (Stop::Control(Control::LaunchFolder), true),
                    (Stop::Field(FOLDER), true),
                    (Stop::Control(Control::ToolFolder), false),
                    (Stop::Control(Control::ToolClone), false),
                    (Stop::Control(Control::TrustCancel), true),
                    (Stop::Control(Control::Trust), true),
                ]
            );
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's `started`: a session that started with a warning is not opened until 「セッションを開く」.
#[test]
fn a_launch_with_a_warning_tells_it_before_the_session_opens() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| restoring_root(None, cx));
        root.update(cx, |root, cx| {
            root.ws_event(snapshot_of_m1(true), cx);
            root.new_session(LaunchPlacement::Modal, cx);
            root.change_launcher(cx, |launcher| {
                launcher.flow.sent(
                    Launch {
                        machine: "m1".into(),
                        cwd: "/repo".into(),
                        name: None,
                        agent: None,
                        account: None,
                        orchestration: None,
                    },
                    "launch".into(),
                    false,
                )
            });
            root.ws_event(
                ws::Event::Message(HubToClient::CommandResult {
                    request_id: "launch".into(),
                    machine: "m1".into(),
                    result: CommandResult {
                        ok: true,
                        session_id: Some("s1".into()),
                        warning: Some("Codex は使えないため、Claude Code で起動しました。".into()),
                        ..CommandResult::default()
                    },
                }),
                cx,
            );
            assert_eq!(route_of(root), Route::Home);
            assert!(root.modal_open(cx));
            assert_eq!(root.visible_fields(cx), &[] as &[usize]);
            root.open_started(cx);
            assert!(matches!(route_of(root), Route::Session { session_id, .. } if session_id == "s1"));
            assert!(root.launcher(cx).is_none());
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's `maxLength={60}` and its placeholders: who names a session started without a name.
#[cfg(target_os = "linux")]
#[test]
fn the_launcher_s_name_takes_60_characters_and_says_who_names_it() {
    // As the app's window does (`reading::turn`): there is none here.
    gasho_gpui_ui_kit::texts::find_with(i18n::text);
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| restoring_root(None, cx));
        let sync = |root: &Root, cx: &mut Context<Root>| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            (root.launch.dialog).update(cx, |form, cx| form.sync_placeholders(live, cx));
        };
        root.update(cx, |root, cx| {
            root.ws_event(launchable(), cx);
            root.new_session(LaunchPlacement::Modal, cx);
            root.set_value(LAUNCH_NAME, "", cx);
            sync(root, cx);
            assert_eq!(
                root.field(LAUNCH_NAME, cx).read(cx).placeholder(),
                "空なら、最初のメッセージから付けます"
            );
            assert_eq!(
                root.field(FOLDER, cx).read(cx).placeholder(),
                "/home/rg/repos/…（絶対パス）"
            );
            root.set_value(CLONE_REPO, "https://github.com/owner/tool.git", cx);
            sync(root, cx);
            assert_eq!(root.field(CLONE_AS, cx).read(cx).placeholder(), "tool");
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list[0].daemon_version = Some("0.9.0".into());
            }
            sync(root, cx);
            assert_eq!(root.field(LAUNCH_NAME, cx).read(cx).placeholder(), "例：Bobert の調査");
            // With no working server to start on.
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = Vec::new().into();
            }
            sync(root, cx);
            assert_eq!(root.field(FOLDER, cx).read(cx).placeholder(), "/home/me/project");
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn a_successful_launch_opens_the_conversation_from_either_placement() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| restoring_root(None, cx));
        root.update(cx, |root, cx| {
            root.ws_event(snapshot_of_m1(true), cx);
            for placement in [LaunchPlacement::Home, LaunchPlacement::Modal] {
                root.go(Route::Home, cx);
                root.new_session(placement, cx);
                root.change_launcher(cx, |launcher| {
                    launcher.flow.sent(
                        Launch {
                            machine: "m1".into(),
                            cwd: "/repo".into(),
                            name: None,
                            agent: None,
                            account: None,
                            orchestration: None,
                        },
                        "launch".into(),
                        false,
                    )
                });

                root.close_launcher(cx);
                assert!(root.launcher(cx).unwrap().busy());
                root.ws_event(
                    ws::Event::Message(HubToClient::CommandResult {
                        request_id: "launch".into(),
                        machine: "m1".into(),
                        result: CommandResult {
                            ok: true,
                            session_id: Some("s1".into()),
                            ..CommandResult::default()
                        },
                    }),
                    cx,
                );
                assert!(root.detail_ref().unwrap().transcript().is_for("m1", "s1"));
                assert!(matches!(route_of(root), Route::Session { session_id, .. } if session_id == "s1"));
                assert!(root.launcher(cx).is_none());
                assert!(!root.modal_open(cx));
            }
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_files_and_the_graph_take_the_conversation_s_place_while_the_window_is_narrow() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected a connected screen");
            };
            live.machines.list.push(
                serde_json::from_value(serde_json::json!({
                    "id": "m1",
                    "name": "box",
                    "connected": true,
                    "sessions": [{
                        "sessionId": "s1",
                        "cwd": "/repo",
                        "managed": true,
                        "status": "idle",
                        "lastActivityAt": 100.0
                    }]
                }))
                .unwrap(),
            );
            let session = Route::Session {
                machine: "m1".into(),
                session_id: "s1".into(),
            };
            let panels: [fn() -> SidePanel; 3] = [
                || SidePanel::Folder { path: "/repo".into() },
                || SidePanel::File {
                    path: "/repo/README.md".into(),
                },
                || SidePanel::Graph { repo: None },
            ];
            for panel in panels {
                // Wide: beside the conversation.
                root.sidebar.narrow = false;
                root.open_panel(panel(), cx);
                assert!(root.panel == panel());
                assert!(!root.panel_alone());
                assert!(root.alone_panel(root.dock.read(cx), 400., cx).is_none());
                assert!(root.dock_layout(1200., cx).is_some());
                assert_eq!(root.visible_fields(cx), &[INPUT]);

                // Narrowed while open: in the conversation's place, which is hidden.
                root.sidebar.narrow = true;
                assert!(root.panel_alone());
                assert!(root.alone_panel(root.dock.read(cx), 400., cx).is_some());
                assert!(root.dock_layout(1200., cx).is_none());
                assert!(root.visible_fields(cx).is_empty());

                // Closed: the same conversation again.
                root.close_panel(cx);
                assert!(root.panel == SidePanel::None);
                assert!(!root.panel_alone());
                assert!(root.alone_panel(root.dock.read(cx), 400., cx).is_none());
                assert_eq!(route_of(root), session);
                assert!(root.detail_ref().unwrap().transcript().is_for("m1", "s1"));
                assert_eq!(root.visible_fields(cx), &[INPUT]);

                // Opened while narrow: in the conversation's place at once; widened, beside it.
                root.open_panel(panel(), cx);
                assert!(root.panel_alone());
                assert!(root.alone_panel(root.dock.read(cx), 400., cx).is_some());
                root.sidebar.narrow = false;
                assert!(root.alone_panel(root.dock.read(cx), 400., cx).is_none());
                assert!(root.dock_layout(1200., cx).is_some());
                root.close_panel(cx);
            }
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

/// The machine `m1` with the session `s1` started from Gasho, in `status`, asking what `requests` hold.
fn machine_with_s1(status: &str, requests: serde_json::Value) -> MachineInfo {
    serde_json::from_value(serde_json::json!({
        "id": "m1",
        "name": "box",
        "connected": true,
        "sessions": [{
            "sessionId": "s1",
            "cwd": "/repo",
            "managed": true,
            "status": status,
            "lastActivityAt": 100.0,
            "permissionRequests": requests
        }]
    }))
    .unwrap()
}

// 4rtofl/Gasho.Epic#535: what opened a dialog or the palette gets the focus back only if the frame drawn last still
// showed it; one that has gone with its screen, or was never drawn, does not.
#[test]
fn the_focus_goes_back_only_to_an_opener_the_last_frame_showed() {
    let mut app = gpui::TestAppContext::single();
    let (root, cx) = parts::window_for_test(&mut app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected a connected screen");
        };
        live.machines.list.push(machine_with_s1("idle", serde_json::json!([])));
        root
    });
    cx.simulate_resize(gpui::size(px(1200.), px(900.)));
    cx.run_until_parked();
    let (window_keys, message_box, never_drawn) = root.update(cx, |root, cx| {
        (root.focus.clone(), root.focus(INPUT, cx), cx.focus_handle())
    });
    // The keys on the window, then given back to `opener`: whether `opener` has them, and whether the window still
    // does, before anything is drawn again (a frame drawn puts them in the first field shown).
    let back = |cx: &mut gpui::VisualTestContext, opener: &FocusHandle| {
        cx.update(|window, cx| {
            window.focus(&window_keys, cx);
            root.update(cx, |root, cx| root.focus_back(opener, window, cx));
            (opener.is_focused(window), window_keys.is_focused(window))
        })
    };

    // The message box, drawn in the conversation.
    assert_eq!(back(cx, &message_box), (true, false));
    assert_eq!(back(cx, &never_drawn), (false, true), "never drawn");

    // Gone with the conversation, as the home is drawn.
    root.update(cx, |root, cx| root.go(Route::Home, cx));
    cx.run_until_parked();
    assert_eq!(back(cx, &message_box), (false, true), "gone with its screen");
}

#[test]
fn esc_in_the_conversation_s_place_neither_closes_the_panel_nor_stops_the_work_behind_it() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected a connected screen");
            };
            live.machines.list.push(machine_with_s1("busy", serde_json::json!([])));
            let session = route_of(root);
            // No hub in the test: the stop asked for says that it could not be sent.
            let stop_asked = |root: &Root| {
                root.detail_ref()
                    .unwrap()
                    .error
                    .as_ref()
                    .is_some_and(|e| e == &*not_connected())
            };

            // Beside the conversation: Esc in its message box stops the work, and the panel stays.
            root.open_panel(SidePanel::Folder { path: "/repo".into() }, cx);
            assert!(root.escape_last(root.in_prompt(true), cx));
            assert!(stop_asked(root));
            assert!(matches!(root.panel, SidePanel::Folder { .. }));
            root.detail_mut().unwrap().error = None;

            // In the conversation's place, as gasho-web's on a phone: the hidden message box keeps the focus, but Esc
            // stops nothing, and the panel stays (its button back closes it).
            root.sidebar.narrow = true;
            assert!(root.panel_alone());
            assert!(!root.escape_last(root.in_prompt(true), cx));
            assert!(!stop_asked(root));
            assert!(matches!(root.panel, SidePanel::Folder { .. }));
            assert_eq!(route_of(root), session);

            // Back in the conversation, which is narrow too: Esc in its message box stops the work again.
            root.close_panel(cx);
            assert!(root.escape_last(root.in_prompt(true), cx));
            assert!(stop_asked(root));
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_first_snapshot_opens_again_the_worktree_and_the_session_open_last() {
    gpui_platform::headless().run(|cx| {
        let key = worktree::key("m1", "/repo");
        let root = cx.new(|cx| restoring_root(Some(key.clone()), cx));
        root.update(cx, |root, cx| {
            root.last_opened.insert(key.clone(), "s1".into());
            root.ws_event(snapshot_of_m1(true), cx);
            let s1 = Route::Session {
                machine: "m1".into(),
                session_id: "s1".into(),
            };
            assert_eq!(route_of(root), s1);
            assert_eq!(root.selected.as_deref(), Some(key.as_str()));
            assert!(!root.restoring);
            // The place the app starts at, as gasho-web's page loaded: there is none before it.
            root.travel(trail::Way::Back, cx);
            assert_eq!(route_of(root), s1);

            // The home taken since is what is opened again next; a snapshot of a later connection opens nothing.
            root.go(Route::Home, cx);
            assert_eq!(root.selected, None);
            root.ws_event(snapshot_of_m1(true), cx);
            assert_eq!(route_of(root), Route::Home);

            // Opening a session selects its worktree.
            root.open_session("m1", "s2", cx);
            assert_eq!(root.selected.as_deref(), Some(key.as_str()));
            assert_eq!(root.last_opened.get(&key).map(String::as_str), Some("s2"));
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's `watchBadge`: the app icon's badge is left as it was until the first snapshot, then follows the
// sessions waiting for a confirmation.
#[test]
fn the_app_icon_shows_the_sessions_waiting_from_the_first_snapshot() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let m1_with_s1 = |status: &str| {
                hub_event(serde_json::json!({
                    "type": "machine",
                    "machine": {"id": "m1", "name": "box", "connected": true, "sessions": [
                        {"sessionId": "s1", "managed": true, "cwd": "/repo", "status": status}
                    ]}
                }))
            };
            root.ws_event(m1_with_s1("waiting"), cx);
            assert_eq!(root.app_badge.shown(), None);
            root.ws_event(snapshot_of_m1(true), cx);
            assert_eq!(root.app_badge.shown(), Some(0));
            root.ws_event(m1_with_s1("waiting"), cx);
            assert_eq!(root.app_badge.shown(), Some(1));
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_session_used_last_opens_when_the_one_open_last_is_gone() {
    gpui_platform::headless().run(|cx| {
        let key = worktree::key("m1", "/repo");
        let root = cx.new(|cx| restoring_root(Some(key.clone()), cx));
        root.update(cx, |root, cx| {
            root.last_opened.insert(key.clone(), "gone".into());
            root.ws_event(snapshot_of_m1(true), cx);
            let s2 = Route::Session {
                machine: "m1".into(),
                session_id: "s2".into(),
            };
            assert_eq!(route_of(root), s2);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_home_opens_when_nothing_is_selected_or_the_worktree_cannot_be_opened() {
    gpui_platform::headless().run(|cx| {
        let cases = [
            // A gpui.json from before: nothing selected.
            (None, true),
            // The worktree is gone, or its working server's registration with it.
            (Some(worktree::key("m1", "/gone")), true),
            (Some(worktree::key("m9", "/repo")), true),
            // Its working server is not connected.
            (Some(worktree::key("m1", "/repo")), false),
        ];
        for (selected, connected) in cases {
            let root = cx.new(|cx| restoring_root(selected.clone(), cx));
            root.update(cx, |root, cx| {
                root.ws_event(snapshot_of_m1(connected), cx);
                assert_eq!(route_of(root), Route::Home, "{selected:?} {connected}");
                assert!(!root.restoring);
                // Kept for the next start, when it may be there again.
                assert_eq!(root.selected, selected);
            });
        }
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

pub(super) fn hub_event(json: serde_json::Value) -> ws::Event {
    ws::Event::Message(serde_json::from_value(json).unwrap())
}

/// A snapshot of the working server m1, numbered for its `machine.sessions`, with the sessions s1 and s2.
fn numbered_snapshot(connected: bool) -> ws::Event {
    hub_event(serde_json::json!({
        "type": "snapshot",
        "machines": [{
            "id": "m1", "name": "box", "connected": connected, "sessionsSeq": 1,
            "sessions": [
                {"sessionId": "s1", "cwd": "/repo", "status": "idle"},
                {"sessionId": "s2", "cwd": "/repo", "status": "idle"}
            ]
        }]
    }))
}

fn s1_status(seq: u64, status: &str) -> ws::Event {
    hub_event(serde_json::json!({
        "type": "machine.sessions", "machine": "m1", "seq": seq, "ids": ["s1", "s2"],
        "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": status}]
    }))
}

/// An append to s1 of an entry `uuid` sending the image at `path`.
fn sent_image(uuid: &str, path: &str) -> ws::Event {
    hub_event(serde_json::json!({
        "type": "transcript.append", "machine": "m1", "sessionId": "s1",
        "entries": [{"uuid": uuid, "role": "assistant", "blocks": [
            {"type": "tool_use", "name": "SendUserFile", "sent": {"files": [{"path": path, "kind": "image"}]}}
        ]}]
    }))
}

fn media_asked(root: &Root) -> Vec<String> {
    let asked = root.detail_ref().unwrap().media.asked();
    asked.into_iter().map(str::to_owned).collect()
}

/// A snapshot of the working server m1, with a session in each of the folders /a and /b.
fn two_folders() -> ws::Event {
    hub_event(serde_json::json!({
        "type": "snapshot",
        "machines": [{
            "id": "m1", "name": "box", "connected": true,
            "sessions": [
                {"sessionId": "s1", "managed": true, "cwd": "/a", "status": "idle"},
                {"sessionId": "s2", "managed": true, "cwd": "/b", "status": "idle"}
            ]
        }]
    }))
}

fn kept_lists(root: &Root, cx: &App) -> Rc<Lists> {
    let Screen::Connected(live) = &root.screen else {
        panic!("expected connected screen");
    };
    let lists = root.lists(live, cx);
    // Kept, it is what would be worked out now: the same rows, in the same order.
    let fresh = Lists::of(root, live, cx);
    let keys = |l: &Lists| l.entries.iter().map(|e| e.key.clone()).collect::<Vec<_>>();
    let groups = |l: &Lists| {
        l.groups
            .iter()
            .map(|g| (g.id.clone(), g.rows.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(keys(&lists), keys(&fresh));
    assert_eq!(lists.rows, fresh.rows);
    assert_eq!(groups(&lists), groups(&fresh));
    assert_eq!((&lists.open, &lists.repos), (&fresh.open, &fresh.repos));
    lists
}

fn shown_paths(lists: &Lists) -> Vec<&str> {
    lists
        .rows
        .iter()
        .chain(lists.groups.iter().flat_map(|g| &g.rows))
        .map(|r| lists.entries[r.index].path.as_str())
        .collect()
}

#[test]
fn the_sidebar_is_worked_out_again_only_once_what_it_comes_from_changes() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            root.ws_event(two_folders(), cx);
            let kept = kept_lists(root, cx);
            assert_eq!(shown_paths(&kept), ["/a", "/b"]);
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            assert!(Arc::ptr_eq(&kept.entries, live.machines.list.shared_worktrees()));
            assert_eq!(kept.open, Some(worktree::key("m1", "/a")));
            // Drawn again, or told what is not of the machines: the same.
            assert!(Rc::ptr_eq(&kept, &kept_lists(root, cx)));
            root.ws_event(
                hub_event(serde_json::json!({"type": "notification.read", "ids": []})),
                cx,
            );
            assert!(Rc::ptr_eq(&kept, &kept_lists(root, cx)));

            // Each of what the rows come from works them out again.
            let a = worktree::key("m1", "/a");
            let b = worktree::key("m1", "/b");
            let mut last = kept;
            let mut worked_out_again = |root: &Root, what: &str, cx: &App| {
                let now = kept_lists(root, cx);
                assert!(!Rc::ptr_eq(&last, &now), "{what}");
                last = now;
            };
            root.sidebar_view.as_mut(cx).order = vec![b.clone(), a.clone()];
            worked_out_again(root, "order", cx);
            root.sidebar_view.as_mut(cx).folded.insert(a.clone());
            worked_out_again(root, "folded", cx);
            root.sidebar_view.as_mut(cx).repos.insert("gasho".into());
            worked_out_again(root, "narrowed", cx);
            root.sidebar_view.as_mut(cx).unnested = true;
            worked_out_again(root, "nesting", cx);
            root.sidebar_view.as_mut(cx).grouping = Grouping::Status;
            worked_out_again(root, "grouping", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!();
            };
            live.route = Route::Home;
            worked_out_again(root, "route", cx);
            root.ws_event(
                hub_event(serde_json::json!({
                    "type": "machine",
                    "machine": {"id": "m1", "name": "box", "connected": true, "sessions": [
                        {"sessionId": "s1", "cwd": "/a", "status": "busy"}
                    ]}
                })),
                cx,
            );
            worked_out_again(root, "machines", cx);
            let notification = |id: &str, read: bool| {
                hub_event(serde_json::json!({
                    "type": "notification",
                    "notification": {
                        "id": id, "machine": "m1", "sessionId": "s1", "at": 1, "kind": "done", "read": read
                    }
                }))
            };
            root.ws_event(notification("n1", false), cx);
            worked_out_again(root, "a notification come", cx);
            root.ws_event(
                hub_event(serde_json::json!({"type": "notification.read", "ids": ["n1"]})),
                cx,
            );
            worked_out_again(root, "a notification read", cx);
            assert_eq!(last.open, None);
            // A notification already read shows no bell: the same.
            root.ws_event(notification("n2", true), cx);
            assert!(Rc::ptr_eq(&last, &kept_lists(root, cx)));
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_palette_is_made_once_and_searched_again_for_another_query() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            root.ws_event(two_folders(), cx);
            let Screen::Connected(live) = &root.screen else {
                unreachable!();
            };
            let lists = root.lists(live, cx);
            let palette = lists.palette(root, live, cx);
            let made = root.palette_entries(live, &lists, cx);
            assert_eq!(
                palette.entries.iter().map(|e| &e.command).collect::<Vec<_>>(),
                made.iter().map(|e| &e.command).collect::<Vec<_>>()
            );
            assert!(std::ptr::eq(palette, root.lists(live, cx).palette(root, live, cx)));

            let items: Vec<_> = made.into_iter().map(|e| e.item).collect();
            let all = palette.found("");
            assert_eq!(*all, gasho_gpui::palette::shown(&items, ""));
            assert!(Rc::ptr_eq(&all, &palette.found("")));
            let b = palette.found("/b");
            assert_eq!(*b, gasho_gpui::palette::shown(&items, "/b"));
            assert!(b.len() < all.len());
            assert_eq!(palette.found(""), all);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// gasho-web's palette: the sidebar's pages, and no logging out.
#[test]
fn the_palette_s_pages_are_the_sidebar_s() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let labels = |root: &Root, group: &str| {
                let Screen::Connected(live) = &root.screen else {
                    unreachable!();
                };
                let lists = root.lists(live, cx);
                let palette = lists.palette(root, live, cx);
                palette
                    .entries
                    .iter()
                    .filter(|e| e.item.group == group)
                    .map(|e| e.item.label.clone())
                    .collect::<Vec<_>>()
            };
            // In Gasho Canary 端末 is in the settings.
            let pages: &[&str] = if cfg!(feature = "canary") {
                &["ホーム", "プラグイン", "自動処理", "設定"]
            } else {
                &["ホーム", "端末", "プラグイン", "自動処理", "設定"]
            };
            assert_eq!(labels(root, "ページ"), pages);
            assert!(!labels(root, "操作").iter().any(|label| label.contains("ログアウト")));
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_palette_shows_the_dot_of_each_worktree_and_session_and_a_bell_for_one_with_a_notification_not_read() {
    use serde_json::json;

    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!();
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "sessions": [
                        {"sessionId": "s1", "cwd": "/a", "managed": true, "status": "idle"},
                        {
                            "sessionId": "s2", "cwd": "/b", "managed": true, "status": "idle",
                            "hibernation": "resuming"
                        },
                    ]
                }))
                .unwrap(),
            ]
            .into();
            let dots = |root: &Root| {
                let Screen::Connected(live) = &root.screen else {
                    unreachable!();
                };
                let mut dots: Vec<(String, StatusDot)> = root
                    .palette_entries(live, &root.lists(live, cx), cx)
                    .into_iter()
                    .filter_map(|e| e.dot)
                    .map(|(key, dot)| (key.to_string(), dot))
                    .collect();
                dots.sort_by(|a, b| a.0.cmp(&b.0));
                dots
            };
            let still = StatusDot::Dot {
                color: theme::rgb(theme::EMERALD),
                ping: theme::Ping::Still,
            };
            // s2 coming back: its worktree is shown at rest, as gasho-web's `worktreeDot` shows it.
            let working = StatusDot::Dot {
                color: theme::rgb(theme::AMBER),
                ping: theme::Ping::Pinging,
            };
            let (a, b) = (
                format!("worktree-{}", worktree::key("m1", "/a")),
                format!("worktree-{}", worktree::key("m1", "/b")),
            );
            let (s1, s2) = ("session-m1-s1".to_owned(), "session-m1-s2".to_owned());
            let mut want = vec![(s1, still), (s2, working), (a, still), (b, still)];
            want.sort_by(|x, y| x.0.cmp(&y.0));
            assert_eq!(dots(root), want);

            let Screen::Connected(live) = &mut root.screen else {
                unreachable!();
            };
            live.machines.notifications = vec![
                serde_json::from_value(
                    json!({"id": "n1", "machine": "m1", "sessionId": "s1", "kind": "done", "title": "n1"}),
                )
                .unwrap(),
            ];
            for (key, dot) in &mut want {
                if key.ends_with("-s1") || key.ends_with(&worktree::key("m1", "/a")) {
                    *dot = StatusDot::Bell;
                }
            }
            assert_eq!(dots(root), want);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn the_images_are_looked_for_when_what_they_come_from_changes_not_at_each_message() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            root.ws_event(numbered_snapshot(true), cx);
            root.ws_event(sent_image("a", "/a.png"), cx);
            assert_eq!(media_asked(root), ["/a.png"]);

            // Forgotten (as an image sent again is): a session working does not look for it again.
            root.detail_mut().unwrap().media = media::Images::of("m1", "s1");
            root.ws_event(s1_status(2, "busy"), cx);
            assert!(media_asked(root).is_empty());
            // While the working server is away, nothing is read (gasho-web shows no picture then); back, it is.
            root.ws_events_for_test(vec![numbered_snapshot(false), s1_status(2, "busy")], cx);
            assert!(media_asked(root).is_empty());
            root.ws_event(numbered_snapshot(true), cx);
            assert_eq!(media_asked(root), ["/a.png"]);

            root.detail_mut().unwrap().media = media::Images::of("m1", "s1");
            root.ws_events_for_test(vec![s1_status(3, "idle"), sent_image("b", "/b.png")], cx);
            assert_eq!(media_asked(root), ["/a.png", "/b.png"]);
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

/// A TIFF, or an AVIF, which gasho-daemon lists as an image, offered as a file and opened, then sent again under its
/// name: it is not opened as it was.
#[cfg(feature = "canary")]
#[test]
fn gasho_canary_reads_again_a_tiff_or_an_avif_offered_as_a_file_that_is_sent_again() {
    use serde_json::json;

    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let offered = |uuid: &str| {
                hub_event(json!({
                    "type": "transcript.append", "machine": "m1", "sessionId": "s1",
                    "entries": [{"uuid": uuid, "role": "assistant", "blocks": [{
                        "type": "tool_use", "id": uuid, "name": "SendUserFile",
                        "sent": {"files": [
                            {"path": "/a.tiff", "kind": "file"}, {"path": "/b.avif", "kind": "image"}
                        ], "attach": true}
                    }]}]
                }))
            };
            root.ws_event(numbered_snapshot(true), cx);
            root.ws_event(offered("a"), cx);
            assert!(media_asked(root).is_empty(), "neither is opened yet");
            for (path, mime) in [("/a.tiff", "image/tiff"), ("/b.avif", "image/avif")] {
                let broken = Outcome::Unsupported(mime.into());
                root.detail_mut().unwrap().media.put(path, broken);
            }
            root.ws_event(offered("b"), cx);
            assert!(media_asked(root).is_empty(), "neither is kept as it was");
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

// As gasho-web's `Picture`, which reads again once connected: it may have failed only because a server was away.
#[test]
fn an_image_that_could_not_be_read_is_read_again_once_gasho_hub_or_the_working_server_is_back() {
    gpui_platform::headless().run(|cx| {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let failed = |root: &mut Root| {
                root.detail_mut().unwrap().media.put("/a.png", Outcome::Failed);
            };
            let state = |root: &Root| match root.detail_ref().unwrap().media.get("/a.png") {
                Some(Media::Done(Outcome::Failed)) => "failed",
                Some(Media::Reading(_)) => "reading",
                _ => "other",
            };
            root.ws_event(numbered_snapshot(true), cx);
            root.ws_event(sent_image("a", "/a.png"), cx);
            failed(root);
            root.ws_event(s1_status(2, "busy"), cx);
            assert_eq!(state(root), "failed", "not at each message");
            root.ws_event(ws::Event::Connected, cx);
            assert_eq!(state(root), "reading", "gasho-hub connected again");

            failed(root);
            root.ws_event(numbered_snapshot(false), cx);
            assert_eq!(state(root), "failed");
            root.ws_event(numbered_snapshot(true), cx);
            assert_eq!(state(root), "reading", "the working server connected again");
        });
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}

#[test]
fn events_taken_together_leave_what_they_leave_one_by_one() {
    gpui_platform::headless().run(|cx| {
        let events = || {
            vec![
                numbered_snapshot(true),
                sent_image("a", "/a.png"),
                s1_status(2, "busy"),
                hub_event(serde_json::json!({
                    "type": "notification",
                    "notification": {"id": "n1", "machine": "m1", "sessionId": "s2", "at": 1, "kind": "done", "read": true}
                })),
                sent_image("b", "/b.png"),
                sent_image("a", "/a.png"),
                s1_status(3, "idle"),
            ]
        };
        let state = |root: &Root| {
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            let detail = live.detail.as_ref().unwrap();
            (
                detail.transcript().entries.clone(),
                live.machines.clone(),
                media_asked(root),
                live.route.clone(),
            )
        };
        let one_by_one = cx.new(|cx| root_for_test("m1", "s1", cx));
        let together = cx.new(|cx| root_for_test("m1", "s1", cx));
        one_by_one.update(cx, |root, cx| {
            for event in events() {
                root.ws_event(event, cx);
            }
        });
        together.update(cx, |root, cx| root.ws_events_for_test(events(), cx));
        let expected = state(one_by_one.read(cx));
        assert_eq!(state(together.read(cx)), expected);
        let uuids: Vec<_> = expected.0.iter().map(|e| e.uuid.as_str()).collect();
        assert_eq!(uuids, ["a", "b"]);
        assert_eq!(expected.1.list[0].sessions[0].status, SessionStatus::Idle);
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    });
}
