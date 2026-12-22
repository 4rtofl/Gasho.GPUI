// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's own app, started to read one file for the Viewer (`src/ui/file_viewer/reader.rs`): it reads its
//! standard input and answers on its standard output, and opens no window.

#![cfg(feature = "canary")]

use std::io::Write;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const GIB: &str = "1073741824";

fn read(args: &[&str], bytes: &[u8]) -> Output {
    let mut app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
        .arg("--read-file")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // One that ends before it has read all of it closes the pipe.
    let _ = app.stdin.take().unwrap().write_all(bytes);
    app.wait_with_output().unwrap()
}

#[test]
fn answers_a_text_and_that_another_file_is_none() {
    for (bytes, answer) in [
        ("こんにちは \"1\"\n".as_bytes(), r#"{"text":"こんにちは \"1\"\n"}"#),
        (&b"PK\x03\x04\x00\x00"[..], r#""unknown""#),
        (&b""[..], r#"{"text":""}"#),
    ] {
        let read = read(&["text", GIB], bytes);
        assert!(read.status.success(), "{read:?}");
        assert_eq!(String::from_utf8(read.stdout).unwrap(), answer);
    }
}

#[test]
fn answers_where_the_values_of_a_json_and_of_each_line_of_a_jsonl_are() {
    for (format, text, answer) in [
        (
            "json",
            r#"{"a":[1]}"#,
            r#"{"json":{"text":"{\"a\":[1]}","values":[[0,0,0,9],[0,1,5,8],[1,0,6,7]],"broken":[],"lines":false}}"#,
        ),
        (
            "jsonl",
            "[1]\n{\n",
            r#"{"json":{"text":"[1]\n{\n","values":[[0,0,0,3],[0,0,1,2],[2,0,4,5]],"broken":[2],"lines":true}}"#,
        ),
        (
            "json",
            "[1",
            r#"{"onlyText":{"text":"[1","why":"JSON の文法が間違っています（1 行目）。テキストで表示しています。"}}"#,
        ),
    ] {
        let read = read(&[format, GIB], text.as_bytes());
        assert!(read.status.success(), "{read:?}");
        assert_eq!(String::from_utf8(read.stdout).unwrap(), answer);
    }
}

/// What `text`, a Mermaid's, is read into: its text as it was, with the picture it says or with why there is none.
fn mermaid(text: &str) -> serde_json::Value {
    let read = read(&["mermaid", GIB], text.as_bytes());
    assert!(read.status.success(), "{read:?}");
    let answer: serde_json::Value = serde_json::from_slice(&read.stdout).unwrap();
    let kept = answer["mermaid"]["text"]
        .as_str()
        .or(answer["onlyText"]["text"].as_str());
    assert_eq!(kept, Some(text));
    answer
}

// The conditions of 4rtofl/Gasho.GPUI#740, tried in the window in `src/ui/file_viewer/tests.rs`. Condition 1.
#[test]
fn answers_the_picture_a_flowchart_and_a_sequence_diagram_say() {
    for text in [
        "flowchart TD\n  A[受け付ける] --> B{在庫はある？}\n  B -->|はい| C[送る]\n  B -->|いいえ| D[断る]\n",
        "graph LR; A-->B; B-->C",
        "sequenceDiagram\n  participant U as 利用者\n  U->>+S: 送る\n  Note over U,S: 待つ\n  S-->>-U: 返す\n",
        // As they are often written: with a theme, a title, groups, colors, links, lines broken and symbols.
        "%%{init: {\"theme\": \"forest\"}}%%\nflowchart LR\n  A --> B\n",
        "---\ntitle: 流れ\n---\nflowchart LR\n  subgraph G [組]\n    A(開始) -.-> B([終わり])\n  end\n  B ==> C[(DB)]\n",
        "flowchart TD\n  A[\"1 行目<br/>2 行目\"] --> B\n  style A fill:#f9f,stroke:#333\n  classDef x fill:#fff\n  class B x\n",
        "flowchart TD\n  A[\"完了 ✅\"] --> B\n  click B \"https://example.com\"\n",
        "sequenceDiagram\n  autonumber\n  loop 毎分\n    A->>B: 見る\n  end\n  alt ある\n    B-->>A: 返す\n  else ない\n    B--xA: 断る\n  end\n",
    ] {
        let answer = mermaid(text);
        let drawn = &answer["mermaid"];
        let svg = drawn["svg"].as_str().unwrap_or_else(|| panic!("{text}: {answer}"));
        assert!(svg.starts_with("<svg") && svg.contains("<path"), "{text}");
        assert!(
            !svg.contains("<text"),
            "its letters are shapes, which need no font: {text}"
        );
        for side in ["width", "height"] {
            assert!(drawn[side].as_f64().is_some_and(|side| side > 10.), "{text}: {side}");
        }
    }
}

// Condition 3.
#[test]
fn answers_why_a_text_is_no_picture() {
    for (text, why) in [
        (
            "pie\n  \"a\" : 1\n  \"b\" : 2\n",
            "図にできるのは、フローチャートとシーケンス図です。この図（pie）は、テキストで表示しています。",
        ),
        (
            "flowchart TD\n  A --> B\n  B --> --> C\n  C --> D\n",
            "Mermaid の文法が間違っています（3 行目）。テキストで表示しています。",
        ),
        (
            "sequenceDiagram\n  A->>B: 送る\n  loop 毎分\n    B->>A: 返す\n",
            "Mermaid の文法が間違っています（3 行目）。テキストで表示しています。",
        ),
        (
            "買い物の一覧\n- 卵\n",
            "先頭に図の種類（flowchart など）が無いので、図にできません。テキストで表示しています。",
        ),
    ] {
        assert_eq!(mermaid(text)["onlyText"]["why"], why, "{text}");
    }
    for (bytes, answer) in [(&b""[..], r#"{"text":""}"#), (&b"\x82\xb1"[..], r#""unknown""#)] {
        let read = read(&["mermaid", GIB], bytes);
        assert_eq!(String::from_utf8(read.stdout).unwrap(), answer);
    }
}

// Condition 6: whatever its size, there is an answer before the app gives the process up, in 30 seconds.
#[test]
fn a_very_large_diagram_is_answered_in_time() {
    let mut text = String::from("flowchart TD\n");
    let mut node = 0;
    while text.len() < 1000 * 1000 {
        text.push_str(&format!(
            "  N{node}[項目 {node}] --> N{}[項目 {}]\n",
            node + 1,
            node * 7 % 1000
        ));
        node += 1;
    }
    let started = Instant::now();
    let answer = mermaid(&text);
    assert!(started.elapsed() < Duration::from_secs(30), "{:?}", started.elapsed());
    if let Some(why) = answer["onlyText"]["why"].as_str() {
        assert!(why.ends_with("テキストで表示しています。"), "{why}");
    }
}

#[test]
fn a_file_that_takes_more_memory_than_it_may_ends_the_process() {
    let text = vec![b'a'; 8 * 1024 * 1024];
    let read = read(&["text", "4194304"], &text);
    assert!(!read.status.success(), "{:?}", read.status);
    assert!(read.stdout.len() < text.len());
}

#[test]
fn a_format_it_does_not_have_is_an_error_and_opens_no_window() {
    for args in [&["nothing", GIB][..], &["text"], &["text", "much"], &[]] {
        let read = read(args, b"a");
        assert_eq!(read.status.code(), Some(1), "{args:?}");
        assert!(read.stdout.is_empty(), "{args:?}");
    }
}
