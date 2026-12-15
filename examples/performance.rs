// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::{
    markdown::{Html, parse},
    state::{HubToClient, MachineInfo, Machines, SessionInfo},
    text_edit::TextBuffer,
};
use std::{hint::black_box, time::Instant};

fn measure(name: &str, mut run: impl FnMut()) {
    run();
    let mut times = [0; 11];
    for t in &mut times {
        let start = Instant::now();
        run();
        *t = start.elapsed().as_nanos();
    }
    times.sort_unstable();
    println!("{name}: {:.3} µs (median)", times[5] as f64 / 1000.);
}

fn main() {
    lists();
    let ids: Vec<_> = (0..2000).map(|i| format!("session-{i}")).collect();
    let session = |id: &String| SessionInfo {
        session_id: id.clone(),
        ..Default::default()
    };
    let mut machines = Machines::default();
    machines.list.push(MachineInfo {
        id: "m".into(),
        sessions_seq: Some(0),
        sessions: ids.iter().map(session).collect(),
        ..Default::default()
    });
    let mut seq = 0;
    measure("100 single updates / 2000 sessions", || {
        for i in 0..100 {
            seq += 1;
            black_box(machines.apply(HubToClient::MachineSessions {
                machine: "m".into(),
                seq,
                ids: ids.clone(),
                sessions: vec![session(&ids[i * 17])],
            }));
        }
    });
    let mut input = TextBuffer::new(true);
    input.set_text(&"日本語と絵文字🦀".repeat(2000));
    let end = input.text().len();
    measure("100 IME cursor queries", || {
        for _ in 0..100 {
            black_box(input.range_to_utf16(black_box(&(end..end))));
        }
    });
    measure("100 IME cursor queries before the last emoji", || {
        for _ in 0..100 {
            black_box(input.range_to_utf16(black_box(&(end - 4..end))));
        }
    });
    measure("10000 single character inserts", || {
        let mut input = TextBuffer::new(true);
        for _ in 0..10000 {
            input.insert(black_box("字"));
        }
        black_box(input);
    });
    for (label, text) in [
        ("plain", "日本語のメッセージです。".repeat(1000)),
        ("code", format!("```rust\n{}```", "let x = 12;\n".repeat(2000))),
        ("mixed", "## 見出し\n\n説明 **強調** と `code`。\n\n".repeat(100)),
    ] {
        measure(label, || {
            for _ in 0..20 {
                black_box(parse(black_box(&text), Html::Skip));
            }
        });
    }
}

fn lists() {
    use gasho_gpui::{
        dashboard::{home_sessions, summary_of},
        palette::{PaletteIndex, PaletteItem},
        state::{SessionParent, SessionStatus, SessionWorktree},
        worktree::{
            Kept,
            grouping::{Grouping, Order, groups},
            worktrees,
        },
    };
    let mut machines = Machines::default();
    let sessions: Vec<_> = (0..2000)
        .map(|i| {
            let tree = i % 500;
            let path = format!("/home/user/projects/feature-{tree}");
            SessionInfo {
                session_id: format!("session-{i}"),
                cwd: path.clone(),
                managed: true,
                name: Some(format!("セッション #{i}")),
                last_activity_at: Some(f64::from(i * 17 % 2000)),
                status: SessionStatus::Idle,
                worktree: Some(SessionWorktree {
                    path,
                    repo: format!("/home/user/projects/repo-{}", tree / 10),
                    branch: None,
                }),
                launched_by: (tree % 10 != 0).then(|| SessionParent {
                    session_id: String::new(),
                    cwd: format!("/home/user/projects/feature-{}/src", tree / 10 * 10),
                }),
                ..Default::default()
            }
        })
        .collect();
    let items: Vec<_> = sessions
        .iter()
        .map(|s| PaletteItem {
            label: s.name.clone().unwrap(),
            group: "セッション".into(),
            description: s.cwd.clone(),
        })
        .collect();
    let mut ids: Vec<_> = sessions.iter().map(|s| s.session_id.clone()).collect();
    machines.list.push(MachineInfo {
        id: "m".into(),
        sessions_seq: Some(0),
        sessions,
        connected: true,
        ..Default::default()
    });
    let mut seq = 0;
    for rotate in [false, true] {
        measure(
            if rotate {
                "20 reorders / 2000 sessions"
            } else {
                "20 batches of 10 / 2000 sessions"
            },
            || {
                for _ in 0..20 {
                    seq += 1;
                    if rotate {
                        ids.rotate_right(1);
                    }
                    let sessions = machines.list[0].sessions[..10].to_vec();
                    black_box(machines.apply(HubToClient::MachineSessions {
                        machine: "m".into(),
                        seq,
                        ids: ids.clone(),
                        sessions,
                    }));
                }
            },
        );
    }
    let entries = worktrees(&machines.list);
    let kept = Kept::default().with(&entries).unwrap();
    measure("remember 500 worktrees", || {
        black_box(kept.with(black_box(&entries)));
    });
    measure("group 500 worktrees", || {
        black_box(groups(
            Grouping::Repo,
            black_box(&entries),
            false,
            &[],
            &Default::default(),
            None,
            Order {
                headings: &[],
                categories: &[],
                rows: &Default::default(),
                held: None,
            },
        ));
    });
    measure("home / 2000 sessions", || {
        let rows = black_box(home_sessions(&machines.list));
        black_box(summary_of(rows.iter().copied()));
    });
    measure("palette / 2000 sessions", || {
        let index = PaletteIndex::new(&items);
        for q in ["", "Ｐ", "ＰＲ", "ｐｒｏ", "project 123"] {
            black_box(index.shown(black_box(q)));
        }
    });
    let text = "ツールの出力です。\n".repeat(2000);
    let page = serde_json::json!({
        "type":"transcript.page","machine":"m","sessionId":"s","entries": (0..50).map(|i| serde_json::json!({
            "uuid":i.to_string(),"role":"assistant","blocks":[{"type":"text","text":text}]
        })).collect::<Vec<_>>()
    })
    .to_string();
    measure("decode 50 long messages", || {
        black_box(serde_json::from_str::<HubToClient>(black_box(&page)).unwrap());
    });
}
