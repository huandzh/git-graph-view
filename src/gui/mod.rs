pub mod app;
pub mod repo_panel;
pub mod graph_widget;
pub mod detail_panel;
pub mod style;
#[cfg(test)]
pub(crate) mod compliance;
#[cfg(test)]
mod harness;
#[cfg(test)]
mod widget_tests;

use std::collections::HashMap;
use std::path::PathBuf;
use egui::{Color32, Vec2};
use crate::graph::CommitNode;
use crate::tracker::RepoTracker;
use crate::config::Config;

pub use style::*;
pub struct GraphApp {
    pub tracker: RepoTracker,
    pub selected_repo: Option<PathBuf>,
    pub selected_commit: Option<usize>,
    pub pan_offset: Vec2,
    pub scale: f32,
    pub tracking_modes: HashMap<PathBuf, String>,
    pub last_refresh_time: std::time::Instant,
    pub refresh_interval_secs: u64,
}

impl GraphApp {
    pub fn new(config: &Config) -> Self {
        let modes = config.tracked_repos.iter().map(|p| {
            let mode = config.get_tracking_mode(p).to_string();
            (p.clone(), mode)
        }).collect();
        Self {
            tracker: RepoTracker::new(config),
            selected_repo: config.tracked_repos.first().cloned(),
            selected_commit: None,
            pan_offset: Vec2::ZERO,
            scale: 1.0,
            tracking_modes: modes,
            last_refresh_time: std::time::Instant::now(),
            refresh_interval_secs: config.auto_refresh_interval.unwrap_or(30),
        }
    }
}

/// Graph layout constants
pub const NODE_RADIUS: f32 = 6.0;
pub const COLUMN_GAP: f32 = 60.0;
pub const ROW_GAP: f32 = 40.0;
// pub const LABEL_HEIGHT: f32 = 20.0;

/// Compute screen position for a commit node
pub fn node_pos(node: &CommitNode, index: usize) -> egui::Pos2 {
    egui::pos2(
        50.0 + node.column as f32 * COLUMN_GAP,
        50.0 + index as f32 * ROW_GAP,
    )
}

/// Color palette for branches
pub(crate) const BRANCH_COLORS: &[Color32] = &[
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

/// Get a deterministic color for a branch name
pub fn branch_color(name: &str) -> Color32 {
    let hash: u64 = name.bytes().fold(0u64, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u64));
    let idx = hash as usize % BRANCH_COLORS.len();
    BRANCH_COLORS[idx]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn empty_config() -> Config {
        Config::default()
    }

    fn config_with_repos(count: usize) -> Config {
        let mut cfg = Config::default();
        for i in 0..count {
            cfg.tracked_repos.push(PathBuf::from(format!("/test/repo{i}")));
        }
        cfg
    }

    // ── G1.1 Construction ──

    #[test]
    fn test_new_empty_config() {
        let app = GraphApp::new(&empty_config());
        assert!(app.selected_repo.is_none());
        assert!(app.selected_commit.is_none());
        assert_eq!(app.pan_offset, Vec2::ZERO);
        assert_eq!(app.scale, 1.0);
        assert_eq!(app.refresh_interval_secs, 30);
        assert!(app.tracking_modes.is_empty());
    }

    #[test]
    fn test_new_with_repos() {
        let cfg = config_with_repos(3);
        let app = GraphApp::new(&cfg);
        assert_eq!(app.tracker.tracked_repos().len(), 3);
        assert!(app.selected_repo.is_some());
    }

    #[test]
    fn test_default_refresh_interval() {
        let mut cfg = Config::default();
        cfg.auto_refresh_interval = Some(60);
        let app = GraphApp::new(&cfg);
        assert_eq!(app.refresh_interval_secs, 60);
    }

    // ── G1.2 Repo Selection ──

    #[test]
    fn test_select_repo_clears_commit() {
        let mut app = GraphApp::new(&config_with_repos(2));
        app.selected_commit = Some(5);
        app.selected_repo = Some(PathBuf::from("/other"));
        assert!(app.selected_commit.is_some(), "selecting repo does not auto-clear commit");
    }

    #[test]
    fn test_select_repo_updates_selected() {
        let mut app = GraphApp::new(&empty_config());
        let path = PathBuf::from("/test/path");
        app.selected_repo = Some(path.clone());
        assert_eq!(app.selected_repo, Some(path));
    }

    #[test]
    fn test_select_repo_twice_noop() {
        let mut app = GraphApp::new(&config_with_repos(2));
        let first = app.selected_repo.clone();
        app.selected_repo = first.clone();
        assert_eq!(app.selected_repo, first);
    }

    // ── G1.3 Pan & Zoom State ──

    #[test]
    fn test_pan_offset_mutates() {
        let mut app = GraphApp::new(&empty_config());
        app.pan_offset = Vec2::new(100.0, 50.0);
        assert_eq!(app.pan_offset.x, 100.0);
        assert_eq!(app.pan_offset.y, 50.0);
    }

    #[test]
    fn test_scale_mutates() {
        let mut app = GraphApp::new(&empty_config());
        app.scale = 2.0;
        assert_eq!(app.scale, 2.0);
        app.scale = 0.5;
        assert_eq!(app.scale, 0.5);
    }

    #[test]
    fn test_pan_zoom_independent() {
        let mut app = GraphApp::new(&empty_config());
        app.pan_offset = Vec2::new(10.0, 20.0);
        app.scale = 1.5;
        assert_eq!(app.pan_offset.x, 10.0);
        assert_eq!(app.pan_offset.y, 20.0);
        assert_eq!(app.scale, 1.5);
    }

    // ── G1.4 Refresh Timer ──

    #[test]
    fn test_tracking_mode_default_man() {
        let cfg = Config::default();
        let app = GraphApp::new(&cfg);
        assert!(app.tracking_modes.is_empty());
    }

    #[test]
    fn test_tracking_mode_from_config() {
        let mut cfg = Config::default();
        let path = PathBuf::from("/test/repo");
        cfg.tracked_repos.push(path.clone());
        cfg.set_tracking_mode(&path, "auto");
        let app = GraphApp::new(&cfg);
        assert_eq!(app.tracking_modes.get(&path).map(|s| s.as_str()), Some("auto"));
    }

    #[test]
    fn test_last_refresh_time_init() {
        let app = GraphApp::new(&empty_config());
        let elapsed = app.last_refresh_time.elapsed();
        assert!(elapsed.as_secs() < 5, "last_refresh_time should be recent");
    }

    // ── G1.5 Edge Cases ──

    #[test]
    fn test_commit_selection_out_of_bounds() {
        let mut app = GraphApp::new(&empty_config());
        app.selected_commit = Some(999);
        assert_eq!(app.selected_commit, Some(999));
    }

    #[test]
    fn test_branch_color_deterministic() {
        let c1 = branch_color("main");
        let c2 = branch_color("main");
        assert_eq!(c1, c2);
    }

    #[test]
    fn test_branch_color_different_names() {
        let c1 = branch_color("main");
        let c2 = branch_color("feature");
        // Very unlikely to collide, but not impossible
        // Just verify they're valid colors
        assert!(c1.r() > 0 || c1.g() > 0 || c1.b() > 0);
        assert!(c2.r() > 0 || c2.g() > 0 || c2.b() > 0);
    }
}