pub mod app;
pub mod repo_panel;
pub mod graph_widget;
pub mod detail_panel;
pub mod style;

use std::path::PathBuf;
use egui::{Color32, Vec2};
use crate::graph::CommitNode;
use crate::tracker::RepoTracker;

pub struct GraphApp {
    pub tracker: RepoTracker,
    pub selected_repo: Option<PathBuf>,
    pub selected_commit: Option<usize>,
    pub pan_offset: Vec2,
    pub scale: f32,
    pub auto_refresh: bool,
}

impl GraphApp {
    pub fn new(config: &crate::config::Config) -> Self {
        Self {
            tracker: RepoTracker::new(config),
            selected_repo: config.tracked_repos.first().cloned(),
            selected_commit: None,
            pan_offset: Vec2::ZERO,
            scale: 1.0,
            auto_refresh: true,
        }
    }
}

/// Graph layout constants
pub const NODE_RADIUS: f32 = 6.0;
pub const COLUMN_GAP: f32 = 60.0;
pub const ROW_GAP: f32 = 40.0;
pub const LABEL_HEIGHT: f32 = 20.0;

/// Compute screen position for a commit node
pub fn node_pos(node: &CommitNode, index: usize) -> egui::Pos2 {
    egui::pos2(
        50.0 + node.column as f32 * COLUMN_GAP,
        50.0 + index as f32 * ROW_GAP,
    )
}

/// Color palette for branches
const BRANCH_COLORS: &[Color32] = &[
    Color32::from_rgb(0x4e, 0xc9, 0xb0),  // teal
    Color32::from_rgb(0xe0, 0x6c, 0x75),  // red
    Color32::from_rgb(0xd4, 0x9b, 0x4a),  // yellow
    Color32::from_rgb(0x81, 0x8b, 0xd6),  // blue
    Color32::from_rgb(0x8d, 0xd3, 0x8d),  // green
    Color32::from_rgb(0xf0, 0x7e, 0xb3),  // pink
    Color32::from_rgb(0x7e, 0xc8, 0xe3),  // light blue
    Color32::from_rgb(0xc9, 0x9e, 0xd0),  // purple
    Color32::from_rgb(0xff, 0xd4, 0x6a),  // orange
    Color32::from_rgb(0x8e, 0xcd, 0xcd),  // aqua
    Color32::from_rgb(0xf0, 0xa0, 0x8a),  // salmon
    Color32::from_rgb(0xb0, 0xa0, 0xd0),  // lavender
];

const HEAD_COLOR: Color32 = Color32::from_rgb(0xff, 0xd7, 0x00); // gold
const MERGED_DIM: Color32 = Color32::from_rgb(0x60, 0x60, 0x60);
const BG_COLOR: Color32 = Color32::from_rgb(0x1e, 0x1e, 0x2e);
const PANEL_BG: Color32 = Color32::from_rgb(0x28, 0x28, 0x3a);
const TEXT_COLOR: Color32 = Color32::from_rgb(0xcd, 0xd6, 0xf4);
const DIM_TEXT: Color32 = Color32::from_rgb(0x70, 0x70, 0x90);

/// Get a deterministic color for a branch name
pub fn branch_color(name: &str) -> Color32 {
    let hash: u64 = name.bytes().fold(0u64, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u64));
    let idx = hash as usize % BRANCH_COLORS.len();
    BRANCH_COLORS[idx]
}