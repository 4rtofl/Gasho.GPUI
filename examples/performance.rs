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
