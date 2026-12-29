// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's own app, started to read one file for the Viewer (`src/ui/file_viewer/reader.rs`): it reads its
//! standard input and answers on its standard output, and opens no window.

#![cfg(feature = "canary")]

use std::io::Write;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::json;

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
        let read = read(&["text", GIB, "0"], bytes);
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
            r#"{"onlyText":{"text":"[1","why":{"brokenJson":{"line":1}}}}"#,
        ),
    ] {
        let read = read(&[format, GIB, "0"], text.as_bytes());
        assert!(read.status.success(), "{read:?}");
        assert_eq!(String::from_utf8(read.stdout).unwrap(), answer);
    }
}

/// What `text`, a Mermaid's, is read into: its text as it was, with the picture it says or with why there is none.
fn mermaid(text: &str) -> serde_json::Value {
    let read = read(&["mermaid", GIB, "0"], text.as_bytes());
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
        // Saved by an editor that begins a file with a byte order mark.
        "\u{feff}flowchart TD\n  A --> B\n",
        "\u{feff}sequenceDiagram\n  A->>B: 送る\n",
        // Laid out or drawn in a way there is none of here: as any other.
        "---\nconfig:\n  layout: dagre\n---\nflowchart TD\n  A --> B\n",
        "---\nconfig:\n  layout: elk\n  look: handDrawn\n---\nflowchart TD\n  A --> B\n",
        "%%{init: {\"look\": \"handDrawn\"}}%%\nsequenceDiagram\n  A->>B: 送る\n",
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

// The letters are light on every ground: a light one a sequence diagram asks for is made a tint of the dark.
#[test]
fn the_ground_of_some_messages_or_actors_leaves_what_is_over_it_readable() {
    for (color, painted, light) in [
        ("rgb(240, 248, 255)", "#f0f8ff", true),
        ("Aqua", "#00ffff", true),
        ("rgb(0, 40, 80)", "#002850", false),
    ] {
        for text in [
            format!("sequenceDiagram\n  rect {color}\n    A->>B: 送る\n  end\n"),
            format!("sequenceDiagram\n  box {color} 組\n    participant A\n  end\n  A->>B: 送る\n"),
        ] {
            let answer = mermaid(&text);
            let svg = answer["mermaid"]["svg"]
                .as_str()
                .unwrap_or_else(|| panic!("{text}: {answer}"));
            let ground = svg.split('<').find(|tag| tag.contains(painted));
            let ground = ground.unwrap_or_else(|| panic!("{text}: {svg}"));
            assert_eq!(ground.contains("fill-opacity='0.2'"), light, "{text}: {ground}");
        }
    }
}

// Several of those tints in one another are light all the same.
#[test]
fn the_letters_over_tints_in_one_another_are_dark() {
    let (open, close) = ("  rect rgb(255, 255, 255)\n".repeat(3), "  end\n".repeat(3));
    let answer = mermaid(&format!(
        "sequenceDiagram\n{open}    A->>B: 送る\n    B->>A: 返す\n{close}"
    ));
    let svg = answer["mermaid"]["svg"].as_str().unwrap_or_else(|| panic!("{answer}"));
    assert_eq!(svg.matches("#0f172a").count(), 2, "those of the messages: {svg}");
}

// So are those of a flowchart, but over a light ground, whichever part it is of.
#[test]
fn the_letters_over_a_light_part_of_a_flowchart_are_dark() {
    const LIGHT: &str = "#fafafa";
    const DARK: &str = "#0f172a";
    for (styles, dark) in [
        ("style A fill:#fff", true),
        ("style A fill:#ffffffcc", true),
        ("style A fill:#e1f5fe,fill-opacity:0.8", true),
        ("style A fill:#ffffff33", false),
        ("style A fill:#000000cc", false),
        ("style G fill:#e1f5fe\n  style A fill:none", true),
    ] {
        for label in ["受付", "**受付**と確認"] {
            let answer = mermaid(&format!(
                "flowchart TD\n  subgraph G [\" \"]\n    A[\"`{label}`\"]\n  end\n  {styles}\n"
            ));
            let svg = answer["mermaid"]["svg"]
                .as_str()
                .unwrap_or_else(|| panic!("{styles}: {answer}"));
            assert_eq!(svg.contains(DARK), dark, "{styles}: {label}: {svg}");
            assert_eq!(svg.contains(LIGHT), !dark, "{styles}: {label}: {svg}");
        }
    }
    // Those in a color of its own stay in it.
    let answer = mermaid("flowchart TD\n  A[受付]\n  style A fill:#ffffffcc,color:#c00000\n");
    let svg = answer["mermaid"]["svg"].as_str().unwrap_or_else(|| panic!("{answer}"));
    assert!(svg.contains("#c00000") && !svg.contains(DARK), "{svg}");
}

// Condition 3.
#[test]
fn answers_why_a_text_is_no_picture() {
    let edges: String = (0..5001).map(|i| format!("  A{i} --> A{}\n", i + 1)).collect();
    let edges = format!("flowchart TD\n{edges}");
    // 30000 × 30000 in some 70 bytes: the window would hold all of it to paint it.
    let picture = "iVBORw0KGgoAAAANSUhEUgAAdTAAAHUwCAAAAABDTKdmAAAACElEQVR4nAMAAAAAAUgGidIAAAAASUVORK5CYII=";
    let picture =
        format!("flowchart TD\n  A@{{ img: \"data:image/png;base64,{picture}\", label: \"a\", w: 60, h: 60 }}\n");
    for (text, why) in [
        (&*edges, json!("diagramTooLarge")),
        (&*picture, json!("diagramTooLarge")),
        (
            "erDiagram\n  A ||--o{ B : has\n",
            json!({"otherDiagram": {"kind": "erDiagram"}}),
        ),
        (
            "---\ntitle: 流れ\n---\n%%{init: {\n  \"theme\": \"dark\"\n}}%%\n%% 状態\nstateDiagram-v2\n  a --> b\n",
            json!({"otherDiagram": {"kind": "stateDiagram-v2"}}),
        ),
        (
            "pie\n  \"a\" : 1\n  \"b\" : 2\n",
            json!({"otherDiagram": {"kind": "pie"}}),
        ),
        (
            "flowchart TD\n  A --> B\n  B --> --> C\n  C --> D\n",
            json!({"brokenMermaid": {"line": 3}}),
        ),
        (
            "sequenceDiagram\n  A->>B: 送る\n  loop 毎分\n    B->>A: 返す\n",
            json!({"brokenMermaid": {"line": 3}}),
        ),
        ("買い物の一覧\n- 卵\n", json!("noDiagramKind")),
    ] {
        assert_eq!(mermaid(text)["onlyText"]["why"], why, "{text}");
    }
    for (bytes, answer) in [
        (&b""[..], r#"{"text":""}"#),
        ("\u{feff}\n".as_bytes(), "{\"text\":\"\u{feff}\\n\"}"),
        (&b"\x82\xb1"[..], r#""unknown""#),
    ] {
        let read = read(&["mermaid", GIB, "0"], bytes);
        assert_eq!(String::from_utf8(read.stdout).unwrap(), answer);
    }
}

// Condition 6: whatever its size, the process ends before the app gives it up, in 30 seconds. It has the picture by then,
// or says that there is too much of it, or ends for the memory it takes, of which the app says so.
#[test]
fn a_very_large_diagram_is_answered_in_time() {
    // As many arrows as are read, each to somewhere else.
    let flow: String = (0..4900)
        .map(|i| format!("  N{}[項目 {i}] --> N{}\n", i % 1000, i * 7 % 997))
        .collect();
    let messages: String = (0..)
        .map(|i| format!("  A{}->>A{}: 確認 {i}\n", i % 20, i * 7 % 19))
        .take(20_000)
        .collect();
    for text in [format!("flowchart TD\n{flow}"), format!("sequenceDiagram\n{messages}")] {
        assert!(text.len() < 1024 * 1024, "a text of this size is read");
        let kind = text.lines().next().unwrap();
        let started = Instant::now();
        let read = read(&["mermaid", GIB, "0"], text.as_bytes());
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "{kind}: {:?}",
            started.elapsed()
        );
        if !read.status.success() {
            let said = String::from_utf8_lossy(&read.stderr);
            assert!(said.contains("memory allocation of"), "{kind}: {read:?}");
            continue;
        }
        let answer: serde_json::Value = serde_json::from_slice(&read.stdout).unwrap();
        if let Some(why) = answer["onlyText"]["why"].as_str() {
            assert!(matches!(why, "diagramTooLarge" | "diagramTooLong"), "{kind}: {why}");
        } else {
            assert!(answer["mermaid"]["svg"].is_string(), "{kind}");
        }
    }
}

#[test]
fn answers_the_sheet_asked_for_of_a_workbook_and_why_another_is_refused() {
    for book in [
        &include_bytes!("fixtures/excel/book.xlsx")[..],
        include_bytes!("fixtures/excel/book.xls"),
    ] {
        for (sheet, text) in [("0", "¥1,234,567"), ("1", "2 つめのシート")] {
            let read = read(&["excel", GIB, sheet], book);
            assert!(read.status.success(), "{read:?}");
            let answer = String::from_utf8(read.stdout).unwrap();
            assert!(answer.starts_with(r#"{"sheet":{"names":["売上","内訳""#), "{answer}");
            assert!(answer.contains(text), "{answer}");
        }
    }
    let read = read(&["excel", GIB, "0"], include_bytes!("fixtures/excel/locked.xlsx"));
    assert!(read.status.success(), "{read:?}");
    assert!(
        String::from_utf8(read.stdout)
            .unwrap()
            .starts_with(r#"{"refused":{"id":""#)
    );
}

#[test]
fn a_file_that_takes_more_memory_than_it_may_ends_the_process() {
    let text = vec![b'a'; 8 * 1024 * 1024];
    let read = read(&["text", "4194304", "0"], &text);
    assert!(!read.status.success(), "{:?}", read.status);
    assert!(read.stdout.len() < text.len());
}

#[test]
fn a_format_it_does_not_have_is_an_error_and_opens_no_window() {
    for args in [
        &["nothing", GIB, "0"][..],
        &["text"],
        &["text", GIB],
        &["text", "much", "0"],
        &["text", GIB, "first"],
        &[],
    ] {
        let read = read(args, b"a");
        assert_eq!(read.status.code(), Some(1), "{args:?}");
        assert!(read.stdout.is_empty(), "{args:?}");
    }
}
