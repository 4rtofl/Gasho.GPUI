// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::path::PathBuf;

use gasho_gpui::attachment::{
    AttachmentQueue, DedupKey, FileKind, IncomingFile, MAX_FILE_BYTES, MAX_FILES, MAX_TOTAL_BYTES, MessagePart,
    SentAttachment, THUMBNAIL_EDGE_PX, allows_attachments, base64_encode, can_send, downsample_bgra_to_bmp,
    empty_shell_input, first_gif_frame, format_bytes, guess_mime, image_dimensions, image_frames, is_stop_shown,
    kind_of, message_parts, read_local_batch, read_local_file, remote_file_name, sent_attachment,
    should_decode_thumbnail, summarize_problems, validate_send,
};
use gasho_gpui::state::{ClientToHub, InputFile, MachineInfo, SessionInfo};

fn mk(name: &str, mime: Option<&str>, bytes: Vec<u8>) -> IncomingFile {
    IncomingFile {
        name: name.to_string(),
        mime: mime.map(|s| s.to_string()),
        dedup: Some(DedupKey {
            name: name.to_string(),
            size: bytes.len(),
            modified_ms: Some(1_700_000_000_000),
        }),
        bytes,
    }
}

fn mk_ms(name: &str, bytes: Vec<u8>, ms: u128) -> IncomingFile {
    IncomingFile {
        name: name.to_string(),
        mime: None,
        dedup: Some(DedupKey {
            name: name.to_string(),
            size: bytes.len(),
            modified_ms: Some(ms),
        }),
        bytes,
    }
}

fn mk_nodedup(name: &str, bytes: Vec<u8>) -> IncomingFile {
    IncomingFile {
        name: name.to_string(),
        mime: None,
        dedup: None,
        bytes,
    }
}

#[test]
fn base64_rfc4648_vectors() {
    assert_eq!(base64_encode(b""), "");
    assert_eq!(base64_encode(b"f"), "Zg==");
    assert_eq!(base64_encode(b"fo"), "Zm8=");
    assert_eq!(base64_encode(b"foo"), "Zm9v");
    assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
    assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
    assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
}

#[test]
fn base64_binary_bytes() {
    assert_eq!(base64_encode(&[0x00, 0xff, 0x80, 0x7f]), "AP+Afw==");
}

#[test]
fn format_bytes_boundaries() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(1), "1 B");
    assert_eq!(format_bytes(1023), "1023 B");
    assert_eq!(format_bytes(1024), "1.0 KB");
    assert_eq!(format_bytes(10239), "10.0 KB");
    assert_eq!(format_bytes(10240), "10 KB");
    assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
    assert_eq!(format_bytes(10 * 1024 * 1024), "10.0 MB");
}

#[test]
fn kind_of_maps_extensions_and_mime() {
    assert_eq!(kind_of("a.png", None), FileKind::Image);
    assert_eq!(kind_of("a.JPG", None), FileKind::Image);
    assert_eq!(kind_of("a.webp", None), FileKind::Image);
    assert_eq!(kind_of("a.pdf", None), FileKind::Pdf);
    assert_eq!(kind_of("a.PDF", None), FileKind::Pdf);
    assert_eq!(kind_of("a.zip", None), FileKind::Archive);
    assert_eq!(kind_of("a.tar.gz", None), FileKind::Archive);
    assert_eq!(kind_of("a.csv", None), FileKind::Data);
    assert_eq!(kind_of("a.json", None), FileKind::Data);
    assert_eq!(kind_of("a.rs", None), FileKind::Code);
    assert_eq!(kind_of("a.txt", None), FileKind::Code);
    assert_eq!(kind_of("mystery.bin", None), FileKind::File);
    assert_eq!(kind_of("", None), FileKind::File);

    // MIME takes precedence for images and PDFs; text/* falls back to Code.
    assert_eq!(kind_of("a.png", Some("application/pdf")), FileKind::Pdf);
    assert_eq!(kind_of("a.pdf", Some("image/png")), FileKind::Image);
    assert_eq!(kind_of("mystery", Some("text/plain")), FileKind::Code);

    for kind in [
        FileKind::Image,
        FileKind::Pdf,
        FileKind::Code,
        FileKind::Data,
        FileKind::Archive,
        FileKind::File,
    ] {
        assert!(!kind.icon_name().is_empty());
    }
}

#[test]
fn guess_mime_known_and_unknown() {
    assert_eq!(guess_mime("a.png"), Some("image/png"));
    assert_eq!(guess_mime("a.JPEG"), Some("image/jpeg"));
    assert_eq!(guess_mime("a.webp"), Some("image/webp"));
    assert_eq!(guess_mime("a.pdf"), Some("application/pdf"));
    assert_eq!(guess_mime("a.json"), Some("application/json"));
    assert_eq!(guess_mime("a.rs"), Some("text/plain"));
    assert_eq!(guess_mime("a.unknown"), None);
    assert_eq!(guess_mime("noext"), None);
}

#[test]
fn queue_add_remove_and_dedup() {
    let mut q = AttachmentQueue::default();
    assert!(q.is_empty());

    let out = q.add_incoming(
        vec![
            mk("a.txt", Some("text/plain"), b"hello".to_vec()),
            mk("b.txt", Some("text/plain"), b"world!".to_vec()),
        ],
        vec![],
        false,
    );
    assert_eq!(out.error, None);
    assert_eq!(out.added_ids.len(), 2);
    assert_eq!(q.len(), 2);
    assert_eq!(q.total_bytes(), 11);

    // Duplicate file with identical DedupKey is silently skipped.
    let dup = q.add_incoming(vec![mk("a.txt", Some("text/plain"), b"hello".to_vec())], vec![], false);
    assert_eq!(dup.error, None);
    assert!(dup.added_ids.is_empty());
    assert_eq!(q.len(), 2);

    // Different modified_ms or dedup: None is accepted.
    let diff_ms = q.add_incoming(
        vec![mk_ms("a.txt", b"hello".to_vec(), 1_800_000_000_000)],
        vec![],
        false,
    );
    assert_eq!(diff_ms.added_ids.len(), 1);
    let pasted = q.add_incoming(vec![mk_nodedup("image.png", b"png".to_vec())], vec![], false);
    assert_eq!(pasted.added_ids.len(), 1);
    assert_eq!(q.len(), 4);

    // remove and remove_ids keep newly added files intact.
    let ids = q.ids();
    assert!(q.remove(ids[0]));
    assert!(!q.remove(ids[0]));
    q.remove_ids(&[ids[1], 999_999]);
    assert_eq!(q.len(), 2);
    assert_eq!(q.names(), vec!["a.txt", "image.png"]);

    q.clear();
    assert!(q.is_empty());
}

#[test]
fn limit_validation_and_combined_error_summary() {
    assert_eq!(MAX_FILES, 5);
    assert_eq!(MAX_FILE_BYTES, 10 * 1024 * 1024);
    assert_eq!(MAX_TOTAL_BYTES, 10 * 1024 * 1024);

    // Single file exceeding 10 MB is rejected.
    let mut q = AttachmentQueue::default();
    let too_big = mk_nodedup("huge.bin", vec![0u8; MAX_FILE_BYTES + 1]);
    let out = q.add_incoming(vec![too_big], vec![], false);
    assert!(out.added_ids.is_empty());
    assert_eq!(out.error.as_deref(), Some("huge.bin は 10 MB を超えています"));

    // Exceeding MAX_FILES rejects the 6th file and deduplicates repeated error lines.
    let six: Vec<IncomingFile> = (1..=7)
        .map(|i| mk_nodedup(&format!("f{i}.txt"), b"x".to_vec()))
        .collect();
    let out = q.add_incoming(six, vec![], false);
    assert_eq!(out.added_ids.len(), MAX_FILES);
    assert_eq!(q.len(), MAX_FILES);
    assert_eq!(out.error.as_deref(), Some("添付できるファイルは 5 個までです"));

    // Total size across multiple files cannot exceed 10 MB.
    let mut q2 = AttachmentQueue::default();
    let a = mk_nodedup("a.bin", vec![0u8; 6 * 1024 * 1024]);
    let b = mk_nodedup("b.bin", vec![0u8; 5 * 1024 * 1024]);
    let out = q2.add_incoming(vec![a, b], vec![], false);
    assert_eq!(out.added_ids.len(), 1);
    assert_eq!(out.error.as_deref(), Some("添付できるのは、合わせて 10 MB までです"));

    // Multiple distinct problems merge pre_errors and summarize remaining count.
    let summary = summarize_problems(&[
        "a.bin は 10 MB を超えています".into(),
        "a.bin は 10 MB を超えています".into(),
        "添付できるファイルは 5 個までです".into(),
        "dir はフォルダーのため添付できません".into(),
    ]);
    assert_eq!(summary.as_deref(), Some("a.bin は 10 MB を超えています（ほかに 2 件）"));
}

#[test]
fn shell_mode_rejects_attachments_and_send_validation() {
    let mut q = AttachmentQueue::default();
    let out = q.add_incoming(vec![mk_nodedup("note.txt", b"hi".to_vec())], vec![], true);
    assert!(out.added_ids.is_empty());
    assert_eq!(
        out.error.as_deref(),
        Some("シェルのコマンドには、ファイルを添付できません。")
    );

    // Adding in normal mode, then switching input to "!ls" fails validate_send.
    q.add_incoming(vec![mk_nodedup("note.txt", b"hi".to_vec())], vec![], false);
    assert_eq!(
        validate_send("!ls", &q, false),
        Err("シェルのコマンドには、ファイルを添付できません。添付を外してください。")
    );
    // Attachments-only message is valid in normal mode.
    assert_eq!(validate_send("   ", &q, false), Ok(()));
    assert!(can_send("", 1, false));
    assert!(!can_send("", 0, false));
    assert!(!can_send("hello", 1, true));

    // Shell empty check and shell + attachment guard.
    assert!(empty_shell_input("!"));
    assert!(empty_shell_input("  !   "));
    assert!(!empty_shell_input("!ls"));
    assert!(!can_send("!", 0, false));
    assert!(can_send("!ls", 0, false));
    // Pressed, the send button says why (`flashError`).
    assert!(can_send("!ls", 1, false));
    assert!(!can_send("!", 1, false));

    // Stop button turns back into Send when attachments exist.
    assert!(is_stop_shown(true, true, "", 0));
    assert!(!is_stop_shown(true, true, "", 1));
    assert!(!is_stop_shown(true, true, "hi", 0));
    assert!(!is_stop_shown(false, true, "", 0));
}

#[test]
fn to_input_files_and_session_input_serialization() {
    let mut q = AttachmentQueue::default();
    q.add_incoming(vec![mk_nodedup("hello.txt", b"foobar".to_vec())], vec![], false);
    let sending = q.clone();
    assert!(std::sync::Arc::ptr_eq(&q.items()[0].bytes, &sending.items()[0].bytes));
    q.clear();
    let files = sending.to_input_files();
    assert_eq!(
        files,
        vec![InputFile {
            name: "hello.txt".into(),
            data: "Zm9vYmFy".into(),
        }]
    );

    let msg = ClientToHub::SessionInput {
        request_id: "req-1".into(),
        machine: "m1".into(),
        session_id: "s1".into(),
        text: String::new(),
        model: None,
        effort: None,
        ultracode: None,
        fast: None,
        agent_model: None,
        agent_effort: None,
        files: Some(files),
        via: None,
    };
    let json = serde_json::to_value(&msg).unwrap();
    assert_eq!(json["type"], "session.input");
    assert_eq!(json["files"][0]["name"], "hello.txt");
    assert_eq!(json["files"][0]["data"], "Zm9vYmFy");
}

#[test]
fn read_local_file_reads_file_and_rejects_directory() {
    let dir: PathBuf = std::env::temp_dir().join(format!("gasho-gpui-attach-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file_path = dir.join("sample.png");
    std::fs::write(&file_path, b"PNGDATA").unwrap();

    let loaded = read_local_file(&file_path).unwrap();
    assert_eq!(loaded.name, "sample.png");
    assert_eq!(loaded.mime.as_deref(), Some("image/png"));
    assert_eq!(loaded.bytes, b"PNGDATA");
    assert!(loaded.dedup.is_some());

    let dir_err = read_local_file(&dir).unwrap_err();
    assert!(dir_err.contains("フォルダー"), "{dir_err}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn clipboard_names_avoid_collisions() {
    let mut q = AttachmentQueue::default();
    assert_eq!(q.next_clipboard_name("png"), "image.png");
    q.add_incoming(vec![mk_nodedup("image.png", b"1".to_vec())], vec![], false);
    assert_eq!(q.next_clipboard_name("png"), "image-2.png");
    q.add_incoming(vec![mk_nodedup("image-2.png", b"2".to_vec())], vec![], false);
    assert_eq!(q.next_clipboard_name("png"), "image-3.png");
}

#[test]
fn remote_file_name_extracts_basename() {
    assert_eq!(remote_file_name("/home/me/report.pdf"), "report.pdf");
    assert_eq!(remote_file_name(r"C:\Users\me\data.csv"), "data.csv");
    assert_eq!(remote_file_name("/tmp/trailing/"), "trailing");
    assert_eq!(remote_file_name("plain.txt"), "plain.txt");
}

#[test]
fn read_local_batch_enforces_count_and_total_byte_limits_while_reading() {
    let dir: PathBuf = std::env::temp_dir().join(format!("gasho-gpui-batch-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let sub = dir.join("sub");
    std::fs::create_dir_all(&sub).unwrap();

    let mut paths = vec![sub];
    for i in 1..=6 {
        let p = dir.join(format!("f{i}.txt"));
        std::fs::write(&p, format!("file-{i}")).unwrap();
        paths.push(p);
    }

    let (accepted, errors) = read_local_batch(&paths, 0, 0, &[]);
    assert_eq!(accepted.len(), MAX_FILES);
    assert!(errors.iter().any(|e| e.contains("フォルダー")));
    assert!(errors.iter().any(|e| e.contains("5 個まで")));

    // Existing total bytes near the cap stops reading before buffering excess bytes.
    let (accepted2, errors2) = read_local_batch(&paths[1..3], 0, MAX_TOTAL_BYTES - 3, &[]);
    assert!(accepted2.is_empty());
    assert!(errors2.iter().any(|e| e.contains("10 MB まで")));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn allows_attachments_checks_machine_feature_and_session_agent() {
    let machine_with_files: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m1",
        "name": "m1",
        "connected": true,
        "features": ["files"],
        "sessions": []
    }))
    .unwrap();
    let machine_without_files: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m2",
        "name": "m2",
        "connected": true,
        "features": ["model"],
        "sessions": []
    }))
    .unwrap();
    let legacy_machine: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m3",
        "name": "m3",
        "connected": true,
        "features": [],
        "sessions": []
    }))
    .unwrap();
    let claude: SessionInfo = serde_json::from_value(serde_json::json!({
        "sessionId": "s1",
        "cwd": "/p",
        "project": "/p",
        "status": "idle",
        "agent": "claude"
    }))
    .unwrap();
    let legacy: SessionInfo = serde_json::from_value(serde_json::json!({
        "sessionId": "s2",
        "cwd": "/p",
        "project": "/p",
        "status": "idle"
    }))
    .unwrap();
    let codex: SessionInfo = serde_json::from_value(serde_json::json!({
        "sessionId": "s3",
        "cwd": "/p",
        "project": "/p",
        "status": "idle",
        "agent": "codex"
    }))
    .unwrap();

    assert!(allows_attachments(&machine_with_files, &claude));
    assert!(allows_attachments(&machine_with_files, &legacy));
    assert!(!allows_attachments(&machine_with_files, &codex));
    assert!(!allows_attachments(&machine_without_files, &claude));
    assert!(allows_attachments(&legacy_machine, &claude));
    assert!(!allows_attachments(&legacy_machine, &codex));

    // A gasho-daemon that lists what Codex can do decides for it.
    let codex_with_files: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m4",
        "name": "m4",
        "connected": true,
        "features": ["files"],
        "agents": {
            "claude": {"status": "available", "operations": ["files"]},
            "codex": {"status": "available", "canLaunch": true, "operations": ["files", "fork"]}
        },
        "sessions": []
    }))
    .unwrap();
    assert!(allows_attachments(&codex_with_files, &codex));
    let codex_without_files: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m5",
        "name": "m5",
        "connected": true,
        "features": ["files"],
        "agents": {"codex": {"status": "available", "canLaunch": true, "operations": ["fork"]}},
        "sessions": []
    }))
    .unwrap();
    assert!(!allows_attachments(&codex_without_files, &codex));
}

#[test]
fn a_chat_takes_files_only_in_gasho_canary() {
    let machine: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m1",
        "name": "m1",
        "connected": true,
        "features": ["files"],
        "sessions": []
    }))
    .unwrap();
    let old_machine: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m2",
        "name": "m2",
        "connected": true,
        "features": ["model"],
        "sessions": []
    }))
    .unwrap();
    let session_of = |id: &str, agent: &str, profile: Option<&str>| -> SessionInfo {
        let mut session = serde_json::json!({
            "sessionId": id,
            "cwd": "/p",
            "project": "/p",
            "status": "idle",
            "agent": agent
        });
        if let Some(profile) = profile {
            session["profile"] = profile.into();
        }
        serde_json::from_value(session).unwrap()
    };
    let chat = session_of("c1", "claude", Some("chat"));
    let codex_chat = session_of("c2", "codex", Some("chat"));
    let session = session_of("s1", "claude", None);

    assert!(allows_attachments(&machine, &session));
    // A chat's box takes files in Gasho Canary only (the trial feature chat-attachments).
    assert_eq!(allows_attachments(&machine, &chat), cfg!(feature = "canary"));
    // The agent and gasho-daemon still decide, as for a session.
    assert!(!allows_attachments(&machine, &codex_chat));
    assert!(!allows_attachments(&old_machine, &chat));
}

#[test]
fn thumbnail_bounds_and_bmp_downsampling() {
    fn png_header(w: u32, h: u32) -> Vec<u8> {
        let mut b = Vec::from(&b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR"[..]);
        b.extend_from_slice(&w.to_be_bytes());
        b.extend_from_slice(&h.to_be_bytes());
        b
    }

    let ok_png = png_header(800, 600);
    assert_eq!(image_dimensions(Some("image/png"), &ok_png), Some((800, 600)));
    assert!(should_decode_thumbnail(Some("image/png"), &ok_png));

    let bomb_png = png_header(20_000, 20_000);
    assert_eq!(image_dimensions(Some("image/png"), &bomb_png), Some((20_000, 20_000)));
    assert!(!should_decode_thumbnail(Some("image/png"), &bomb_png));

    // gasho-web previews every `image/` file: a photo of more than 4 MB, and one longer than 8192px.
    let mut big_png = png_header(100, 100);
    big_png.resize(4 * 1024 * 1024 + 1, 0);
    assert!(should_decode_thumbnail(Some("image/png"), &big_png));
    assert!(should_decode_thumbnail(Some("image/png"), &png_header(16_000, 4_000)));
    assert!(should_decode_thumbnail(Some("image/gif"), b"GIF89a\x01\x00\x02\x00"));
    assert_eq!(
        image_dimensions(Some("image/gif"), b"GIF89a\x01\x00\x02\x00"),
        Some((1, 2))
    );
    // An SVG has no pixels: it is drawn as large as its thumbnail.
    assert!(should_decode_thumbnail(Some("image/svg+xml"), b"<svg/>"));
    assert!(!should_decode_thumbnail(Some("image/svg+xml"), b""));

    // Every frame of an animated WebP is decoded: only a small one is.
    let webp = |flags: u8, side: u32| {
        let mut b = Vec::from(&b"RIFF\x16\x00\x00\x00WEBPVP8X\x0a\x00\x00\x00"[..]);
        b.extend_from_slice(&[flags, 0, 0, 0]);
        b.extend_from_slice(&(side - 1).to_le_bytes()[..3]);
        b.extend_from_slice(&(side - 1).to_le_bytes()[..3]);
        b
    };
    assert_eq!(
        image_dimensions(Some("image/webp"), &webp(0x02, 5_000)),
        Some((5_000, 5_000))
    );
    assert!(should_decode_thumbnail(Some("image/webp"), &webp(0, 5_000)));
    assert!(!should_decode_thumbnail(Some("image/webp"), &webp(0x02, 5_000)));
    assert!(should_decode_thumbnail(Some("image/webp"), &webp(0x02, 500)));

    // Downsampling a 300x150 BGRA frame produces a 96x48 valid 24-bit BMP.
    let bgra = vec![0x80u8; 300 * 150 * 4];
    let bmp = downsample_bgra_to_bmp(&bgra, 300, 150, THUMBNAIL_EDGE_PX, 0x222222).unwrap();
    assert_eq!(image_dimensions(Some("image/bmp"), &bmp), Some((96, 48)));
    assert!(should_decode_thumbnail(Some("image/bmp"), &bmp));
}

#[test]
fn a_tiff_tells_its_size_in_both_byte_orders() {
    let tiff = |little: bool| {
        let short = |n: u16| if little { n.to_le_bytes() } else { n.to_be_bytes() };
        let long = |n: u32| if little { n.to_le_bytes() } else { n.to_be_bytes() };
        let mut b = Vec::from(if little { *b"II" } else { *b"MM" });
        b.extend(short(42));
        b.extend(long(8));
        b.extend(short(2));
        // The width as a LONG, and the height as a SHORT.
        b.extend([short(256), short(4)].concat());
        b.extend([long(1), long(70_000)].concat());
        b.extend([short(257), short(3)].concat());
        b.extend(long(1));
        b.extend([short(300), short(0)].concat());
        b
    };
    for little in [true, false] {
        assert_eq!(image_dimensions(Some("image/tiff"), &tiff(little)), Some((70_000, 300)));
    }
    assert_eq!(image_dimensions(Some("image/tiff"), &tiff(true)[..20]), None);
}

// gpui decodes every frame of a GIF, each as large as the picture: the thumbnail is of the first.
#[test]
fn the_first_frame_of_a_gif_is_a_gif_of_its_own() {
    // 1px square, with a table of 2 colours.
    let head = [&b"GIF89a\x01\x00\x01\x00\x80\x00\x00"[..], &[0xff, 0, 0, 0, 0, 0xff]].concat();
    let looping = b"\x21\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00";
    let control = b"\x21\xf9\x04\x00\x0a\x00\x00\x00";
    let image = b"\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00";
    // The second has a table of its own.
    let local = [
        &b"\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x80"[..],
        &[0; 6],
        b"\x02\x02\x4c\x01\x00",
    ]
    .concat();
    let one = [&head[..], looping, control, image, b"\x3b"].concat();
    let two = [&head[..], looping, control, image, control, &local[..], b"\x3b"].concat();
    assert_eq!(first_gif_frame(&two), Some(one.clone()));
    assert_eq!(first_gif_frame(&one), Some(one.clone()));
    let own_colours = [&head[..], &local[..], b"\x3b"].concat();
    assert_eq!(first_gif_frame(&own_colours), Some(own_colours.clone()));
    // Cut short, or with nothing drawn.
    assert_eq!(first_gif_frame(&one[..one.len() - 4]), None);
    assert_eq!(first_gif_frame(&[&head[..], b"\x3b"].concat()), None);
    // The decoder gives the same error for ever: a control of 3 bytes, an extension of no known label, and codes of 0
    // and of 12 bits.
    let short_control = b"\x21\xf9\x03\x00\x0a\x00\x00";
    let unknown = b"\x21\xce\x01\x00\x00";
    for extension in [&short_control[..], unknown] {
        assert_eq!(first_gif_frame(&[&head[..], extension, image, b"\x3b"].concat()), None);
    }
    for bits in [0, 12] {
        let mut image = image.to_vec();
        image[10] = bits;
        assert_eq!(
            first_gif_frame(&[&head[..], &image[..], b"\x3b"].concat()),
            None,
            "{bits}"
        );
    }
}

// All the frames of an animation are decoded at once.
#[test]
fn the_frames_of_an_image_are_counted() {
    let head = &b"GIF89a\x01\x00\x01\x00\x80\x00\x00\xff\x00\x00\x00\x00\xff"[..];
    let control = b"\x21\xf9\x04\x00\x0a\x00\x00\x00";
    let image = b"\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00";
    let gif = [head, control, image, control, image, control, image, b"\x3b"].concat();
    assert_eq!(image_frames(&gif), 3);
    assert_eq!(image_frames(&gif[..gif.len() - 4]), 2, "cut short");

    let webp = |flags: u8, frames: usize| {
        let mut webp = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0".to_vec();
        webp.extend([flags, 0, 0, 0, 1, 0, 0, 1, 0, 0]);
        webp.extend(b"ANIM\x06\0\0\0\0\0\0\0\0\0");
        webp.extend(b"ANMF\x03\0\0\0abc\0".repeat(frames));
        webp
    };
    assert_eq!(image_frames(&webp(0x02, 5)), 5);
    assert_eq!(image_frames(&webp(0, 5)), 1, "one that does not move");
    assert_eq!(image_frames(b"\x89PNG\r\n\x1a\n"), 1);
}

#[test]
fn a_line_gasho_daemon_wrote_is_a_sent_file_by_the_name_it_was_attached_as() {
    let path = "/home/me/gasho/attachments/s1/20261210T123456-2-画面 の 写し.png";
    assert_eq!(
        sent_attachment(&format!("@{path}")),
        None,
        "a path with spaces is not gasho-daemon's"
    );
    assert_eq!(
        sent_attachment("  @/home/me/gasho/attachments/s1/20261210T123456-2-shot.png  "),
        Some(SentAttachment {
            path: "/home/me/gasho/attachments/s1/20261210T123456-2-shot.png",
            name: "shot.png",
        })
    );
    assert_eq!(
        sent_attachment("@/home/me/.gasho/attachments/s1/plain-name.txt").map(|f| f.name),
        Some("plain-name.txt")
    );
    assert_eq!(
        sent_attachment(r"@C:\Users\me\gasho\attachments\s1\20261210T123456-1-a.jpg").map(|f| f.name),
        Some("a.jpg")
    );
    assert_eq!(sent_attachment("@/home/me/project/shot.png"), None);
    assert_eq!(sent_attachment("見て @/home/me/gasho/attachments/s1/a.png"), None);
}

#[test]
fn a_message_keeps_its_text_and_puts_the_files_sent_together_in_one_place() {
    assert_eq!(
        message_parts("ただの文\n二行目"),
        [MessagePart::Text("ただの文\n二行目".into())]
    );
    let parts = message_parts(
        "これを見て\n\n@/h/gasho/attachments/s/20261210T123456-1-a.png\n\n@/h/gasho/attachments/s/20261210T123456-2-b.txt\n\n続き",
    );
    assert_eq!(
        parts,
        [
            MessagePart::Text("これを見て\n".into()),
            MessagePart::Files(vec![
                SentAttachment {
                    path: "/h/gasho/attachments/s/20261210T123456-1-a.png",
                    name: "a.png",
                },
                SentAttachment {
                    path: "/h/gasho/attachments/s/20261210T123456-2-b.txt",
                    name: "b.txt",
                },
            ]),
            MessagePart::Text("\n続き".into()),
        ]
    );
    assert!(message_parts("  \n").is_empty());
}

// gasho-web's `putBack`: the box takes the files that fit, and the others stay to put back.
#[test]
fn a_queue_takes_the_files_of_another_that_fit_and_leaves_the_others() {
    let mut taking = AttachmentQueue::default();
    let four = (1..=4).map(|i| mk_nodedup(&format!("{i}.txt"), vec![0])).collect();
    taking.add_incoming(four, vec![], false);
    taking.add_incoming(vec![mk("same.txt", None, vec![0])], vec![], false);
    taking.remove(1);
    let mut from = AttachmentQueue::default();
    let files = vec![
        mk("same.txt", None, vec![0]),
        mk_nodedup("a.txt", b"hello".to_vec()),
        mk_nodedup("b.txt", vec![0]),
    ];
    from.add_incoming(files, vec![], false);

    assert_eq!(taking.take_fitting(&mut from), [(2, 6)]);
    assert_eq!(taking.names(), ["2.txt", "3.txt", "4.txt", "same.txt", "a.txt"]);
    assert_eq!(taking.items()[4].bytes.as_slice(), b"hello");
    assert_eq!(from.names(), ["b.txt"], "the one here already is not kept to put back");
    assert!(taking.take_fitting(&mut from).is_empty());

    let mut heavy = AttachmentQueue::default();
    heavy.add_incoming(vec![mk_nodedup("huge.bin", vec![0; MAX_TOTAL_BYTES])], vec![], false);
    taking.clear();
    taking.add_incoming(vec![mk_nodedup("c.txt", vec![0])], vec![], false);
    assert!(taking.take_fitting(&mut heavy).is_empty());
    assert_eq!(heavy.names(), ["huge.bin"]);
}
