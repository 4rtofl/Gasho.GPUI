// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Lane placement for git log order (newest first, with children before their parents).

use crate::state::GitCommit;

pub const LANE_COLORS: [u32; 8] = [
    0x60a5fa, 0x34d399, 0xf472b6, 0xfbbf24, 0xa78bfa, 0x22d3ee, 0xfb923c, 0xa3e635,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaneEdge {
    pub from: usize,
    pub to: usize,
    pub color: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphRow {
    pub lane: usize,
    pub color: usize,
    pub merge: bool,
    pub through: Vec<usize>,
    pub incoming: Vec<usize>,
    pub edges: Vec<LaneEdge>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphLayout {
    pub rows: Vec<GraphRow>,
    pub lane_count: usize,
}

pub fn layout_graph(commits: &[GitCommit]) -> GraphLayout {
    let mut lanes = Vec::<Option<&str>>::new();
    let mut rows = Vec::with_capacity(commits.len());
    let mut lane_count = 1;

    for commit in commits {
        let mut incoming = Vec::new();
        let mut through = Vec::new();
        for (lane, waiting) in lanes.iter().enumerate() {
            match waiting {
                Some(hash) if *hash == commit.hash => incoming.push(lane),
                Some(_) => through.push(lane),
                None => {}
            }
        }
        let lane = incoming.first().copied().unwrap_or_else(|| free_lane(&lanes));
        for &index in &incoming {
            lanes[index] = None;
        }

        let mut edges = Vec::<LaneEdge>::new();
        for (index, parent) in commit.parents.iter().enumerate() {
            let to = if index == 0 {
                lane
            } else {
                lanes
                    .iter()
                    .position(|waiting| *waiting == Some(parent))
                    .unwrap_or_else(|| free_lane(&lanes))
            };
            if to == lanes.len() {
                lanes.push(Some(parent));
            } else {
                lanes[to] = Some(parent);
            }
            if !edges.iter().any(|edge| edge.to == to) {
                edges.push(LaneEdge {
                    from: lane,
                    to,
                    color: to % LANE_COLORS.len(),
                });
            }
        }
        while lanes.last() == Some(&None) {
            lanes.pop();
        }

        lane_count = lane_count.max(lane + 1).max(lanes.len());
        rows.push(GraphRow {
            lane,
            color: lane % LANE_COLORS.len(),
            merge: commit.parents.len() > 1,
            through,
            incoming,
            edges,
        });
    }

    GraphLayout { rows, lane_count }
}

fn free_lane(lanes: &[Option<&str>]) -> usize {
    lanes.iter().position(Option::is_none).unwrap_or(lanes.len())
}
