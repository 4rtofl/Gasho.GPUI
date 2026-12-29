// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::file_text::{
    EditableText, base_name, decode_base64, format_bytes, is_markdown, is_svg, join_path, line_count,
    new_file_name_problem, parent_path, path_steps,
};
use gasho_gpui_core::graph_layout::{LANE_COLORS, LaneEdge, layout_graph};
use gasho_gpui_core::state::GitCommit;

fn commit(hash: &str, parents: &[&str]) -> GitCommit {
    GitCommit {
        hash: hash.into(),
        parents: parents.iter().map(|parent| (*parent).into()).collect(),
        subject: String::new(),
        author: String::new(),
        at: 0.,
        refs: Vec::new(),
    }
}

#[test]
fn linear_history_stays_on_one_lane() {
    let layout = layout_graph(&[
        commit("tip", &["middle"]),
        commit("middle", &["root"]),
        commit("root", &[]),
    ]);
    assert_eq!(layout.lane_count, 1);
    assert!(
        layout
            .rows
            .iter()
            .all(|row| row.lane == 0 && !row.merge && row.through.is_empty())
    );
    assert_eq!(
        layout.rows[0].edges,
        [LaneEdge {
            from: 0,
            to: 0,
            color: 0
        }]
    );
    assert!(layout.rows[0].incoming.is_empty());
    assert_eq!(layout.rows[1].incoming, [0]);
    assert_eq!(layout.rows[2].incoming, [0]);
    assert!(layout.rows[2].edges.is_empty());
}

#[test]
fn branches_split_at_a_merge_and_rejoin_at_their_common_parent() {
    let layout = layout_graph(&[
        commit("merge", &["main", "topic"]),
        commit("topic", &["root"]),
        commit("main", &["root"]),
        commit("root", &[]),
    ]);
    assert_eq!(layout.lane_count, 2);
    assert!(layout.rows[0].merge);
    assert_eq!(
        layout.rows[0].edges,
        [
            LaneEdge {
                from: 0,
                to: 0,
                color: 0
            },
            LaneEdge {
                from: 0,
                to: 1,
                color: 1
            }
        ]
    );
    assert_eq!(layout.rows[1].lane, 1);
    assert_eq!(layout.rows[1].through, [0]);
    assert_eq!(layout.rows[2].through, [1]);
    assert_eq!(layout.rows[3].incoming, [0, 1]);
    assert_eq!(layout.rows[3].lane, 0);
}

#[test]
fn secondary_merge_parent_reuses_the_lane_already_waiting_for_it() {
    let layout = layout_graph(&[
        commit("other", &["common"]),
        commit("merge", &["main", "common"]),
        commit("main", &[]),
        commit("common", &[]),
    ]);
    assert_eq!(layout.lane_count, 2);
    assert_eq!(
        layout.rows[1].edges,
        [
            LaneEdge {
                from: 1,
                to: 1,
                color: 1
            },
            LaneEdge {
                from: 1,
                to: 0,
                color: 0
            }
        ]
    );
}

#[test]
fn multiple_roots_reuse_free_columns_and_missing_parents_keep_their_edges() {
    let layout = layout_graph(&[
        commit("tip", &["outside"]),
        commit("root-one", &[]),
        commit("root-two", &[]),
    ]);
    assert_eq!(layout.lane_count, 2);
    assert_eq!(
        layout.rows[0].edges,
        [LaneEdge {
            from: 0,
            to: 0,
            color: 0
        }]
    );
    for row in &layout.rows[1..] {
        assert_eq!(row.lane, 1);
        assert_eq!(row.through, [0]);
        assert!(row.edges.is_empty());
    }
    let layout = layout_graph(&[]);
    assert!(layout.rows.is_empty());
    assert_eq!(layout.lane_count, 1);
}

#[test]
fn lane_colors_cycle_without_changing_the_width() {
    let parents = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    let layout = layout_graph(&[commit("merge", &parents), commit("i", &[])]);
    assert_eq!(layout.lane_count, 9);
    assert_eq!(layout.rows[1].lane, 8);
    assert_eq!(layout.rows[1].color, 0);
    let colors: Vec<_> = layout.rows[0]
        .edges
        .iter()
        .map(|edge| LANE_COLORS[edge.color])
        .collect();
    assert_eq!(colors[..8], LANE_COLORS);
    assert_eq!(colors[8], LANE_COLORS[0]);
}

#[test]
fn breadcrumbs_return_the_path_at_each_step() {
    assert!(path_steps("").is_empty());
    assert_eq!(
        path_steps("src/ui/mod.rs"),
        vec![("src", "src"), ("ui", "src/ui"), ("mod.rs", "src/ui/mod.rs")]
    );
    assert_eq!(path_steps("資料/メモ.md")[0], ("資料", "資料"));
    assert_eq!(parent_path("src/ui/mod.rs"), "src/ui");
    assert_eq!(parent_path("README.md"), "");
    assert_eq!(base_name("src/ui/mod.rs"), "mod.rs");
    assert_eq!(join_path("", "README.md"), "README.md");
    assert_eq!(join_path("src/ui", "mod.rs"), "src/ui/mod.rs");
}

#[test]
fn new_files_need_one_valid_name() {
    for invalid in ["", " ", " note", "note ", ".", "..", "src/new", "x\0y", "a\nb"] {
        assert!(new_file_name_problem(invalid).is_some(), "{invalid:?}");
    }
    for valid in [".env", "a..b", "my note.md", "資料.md"] {
        assert_eq!(new_file_name_problem(valid), None, "{valid:?}");
    }
    assert!(new_file_name_problem(&"あ".repeat(86)).is_some());
    assert_eq!(new_file_name_problem(&"あ".repeat(85)), None);
}

#[test]
fn text_counts_lines_and_preserves_dominant_line_endings_and_bom() {
    assert_eq!(line_count(""), 0);
    assert_eq!(line_count("\n"), 1);
    assert_eq!(line_count("a\r\nb\rc\n"), 3);
    assert_eq!(line_count("a\r\nb\rc"), 3);

    let original = EditableText::new("\u{feff}一\r\n二\n三\r\n");
    assert_eq!(original.value, "一\n二\n三\n");
    assert!(original.crlf);
    assert_eq!(original.encode("変\r更\n"), "\u{feff}変\r\n更\r\n");

    let tie = EditableText::new("a\r\nb\n");
    assert!(!tie.crlf);
    assert!(!tie.bom);
    assert_eq!(tie.encode(&tie.value), "a\nb\n");
    assert!(is_markdown("README.MDX"));
    assert!(!is_markdown("README.md.bak"));
    assert!(is_svg("logo.SVG"));
    assert!(!is_svg("logo.svg.png"));
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(1025), "1.1 KB");
    assert_eq!(format_bytes(1_048_577), "1.1 MB");
}

#[test]
fn base64_decodes_image_bytes_and_rejects_malformed_data() {
    assert_eq!(decode_base64(""), Some(Vec::new()));
    assert_eq!(decode_base64("AA=="), Some(vec![0]));
    assert_eq!(decode_base64("AP8="), Some(vec![0, 255]));
    assert_eq!(decode_base64("AP8"), Some(vec![0, 255]));
    assert_eq!(decode_base64("iVBORw0KGgo="), Some(b"\x89PNG\r\n\x1a\n".to_vec()));
    for invalid in ["=", "A", "AB==", "AA=A", "AA===", "AAAA=", "AA/!", "AA\n="] {
        assert_eq!(decode_base64(invalid), None, "{invalid:?}");
    }
}
