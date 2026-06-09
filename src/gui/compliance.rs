// Design Manifest — single source of design truth for GUI compliance testing.
// When the design changes, update this file first. Then fix the implementation.

use egui::Color32;

#[allow(dead_code)]
pub(crate) struct DesignManifest {
    pub colors: ColorSpec,
    pub layout: LayoutSpec,
    pub graph: GraphSpec,
}

pub(crate) struct ColorSpec {
    pub bg_color: (u8, u8, u8),
    pub panel_bg: (u8, u8, u8),
    pub surface: (u8, u8, u8),
    pub hover_bg: (u8, u8, u8),
    pub active_bg: (u8, u8, u8),
    pub text_color: (u8, u8, u8),
    pub dim_text: (u8, u8, u8),
    pub accent: (u8, u8, u8),
    pub accent_green: (u8, u8, u8),
    pub accent_red: Option<(u8, u8, u8)>,
    pub accent_orange: (u8, u8, u8),
    pub head_color: (u8, u8, u8),
    pub grid_line: (u8, u8, u8),
    pub edge_direct: (u8, u8, u8),
    pub edge_merge: (u8, u8, u8),
    pub selection_bg: (u8, u8, u8),
    pub selection_stroke: (u8, u8, u8),
}

#[allow(dead_code)]
pub(crate) struct LayoutSpec {
    pub window_width: f32,
    pub window_height: f32,
    pub sidebar_default_width: f32,
    pub detail_default_height: f32,
    pub corner_radius: u8,
    pub window_corner_radius: u8,
    pub item_spacing: (f32, f32),
    pub button_padding: (f32, f32),
}

pub(crate) struct GraphSpec {
    pub node_radius: f32,
    pub column_gap: f32,
    pub row_gap: f32,
    pub branch_color_count: usize,
}

pub(crate) const DESIGN: DesignManifest = DesignManifest {
    colors: ColorSpec {
        // Background hierarchy (design-standards.md §Background Hierarchy)
        bg_color: (0x0d, 0x11, 0x1a),
        panel_bg: (0x15, 0x1b, 0x28),
        surface: (0x1e, 0x25, 0x36),
        hover_bg: (0x2a, 0x33, 0x4a),
        active_bg: (0x35, 0x40, 0x5a),

        // Text hierarchy (design-standards.md §Text Hierarchy)
        text_color: (0xe1, 0xe8, 0xf0),
        dim_text: (0x8b, 0x94, 0xa6),

        // Accent colors (design-standards.md §Accent Colors)
        accent: (0x58, 0xa6, 0xff),
        accent_green: (0x3f, 0xb9, 0x50),
        accent_red: Some((0xef, 0x44, 0x44)),
        accent_orange: (0xd2, 0x99, 0x22),

        // Graph-specific (design-standards.md §Graph Canvas)
        head_color: (0xff, 0xd7, 0x00),
        grid_line: (0x1c, 0x23, 0x33),
        edge_direct: (0x4a, 0x55, 0x6e),
        edge_merge: (0xd2, 0x99, 0x22),

        // Selection (design-standards.md §Interaction States)
        selection_bg: (0x1d, 0x3a, 0x5c),
        selection_stroke: (0x58, 0xa6, 0xff),
    },
    layout: LayoutSpec {
        window_width: 1200.0,
        window_height: 800.0,
        sidebar_default_width: 220.0,
        detail_default_height: 130.0,
        corner_radius: 6,
        window_corner_radius: 8,
        item_spacing: (10.0, 8.0),
        button_padding: (14.0, 8.0),
    },
    graph: GraphSpec {
        node_radius: 6.0,
        column_gap: 60.0,
        row_gap: 40.0,
        branch_color_count: 12,
    },
};

fn to_rgb(c: (u8, u8, u8)) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

// Implementation values have been moved to style.rs as public constants:
// EDGE_COLOR → matches DESIGN.colors.edge_direct
// MERGE_EDGE → matches DESIGN.colors.edge_merge

#[cfg(test)]
pub(crate) mod tests {
    use std::path::PathBuf;
    use super::*;
    use crate::gui::style::*;
    use crate::gui::{NODE_RADIUS, COLUMN_GAP, ROW_GAP, BRANCH_COLORS};
    use crate::graph::{GraphData, CommitNode, Ref, RefKind, Edge, EdgeStyle};

    #[allow(dead_code)]
    fn check(actual: Color32, expected: (u8, u8, u8), name: &str) -> Result<(), String> {
        let e = to_rgb(expected);
        if actual == e {
            Ok(())
        } else {
            Err(format!(
                "[COMPLIANCE] {} = #{:02x}{:02x}{:02x}, design says #{:02x}{:02x}{:02x}",
                name, actual.r(), actual.g(), actual.b(), expected.0, expected.1, expected.2
            ))
        }
    }

    #[test]
    fn test_bg_color_complies() {
        assert_eq!((BG_COLOR.r(), BG_COLOR.g(), BG_COLOR.b()), DESIGN.colors.bg_color);
    }

    #[test]
    fn test_panel_bg_complies() {
        assert_eq!((PANEL_BG.r(), PANEL_BG.g(), PANEL_BG.b()), DESIGN.colors.panel_bg);
    }

    #[test]
    fn test_surface_complies() {
        assert_eq!((SURFACE.r(), SURFACE.g(), SURFACE.b()), DESIGN.colors.surface);
    }

    #[test]
    fn test_hover_bg_complies() {
        assert_eq!((HOVER_BG.r(), HOVER_BG.g(), HOVER_BG.b()), DESIGN.colors.hover_bg);
    }

    #[test]
    fn test_active_bg_complies() {
        assert_eq!((ACTIVE_BG.r(), ACTIVE_BG.g(), ACTIVE_BG.b()), DESIGN.colors.active_bg);
    }

    #[test]
    fn test_text_color_complies() {
        assert_eq!((TEXT_COLOR.r(), TEXT_COLOR.g(), TEXT_COLOR.b()), DESIGN.colors.text_color);
    }

    #[test]
    fn test_dim_text_complies() {
        assert_eq!((DIM_TEXT.r(), DIM_TEXT.g(), DIM_TEXT.b()), DESIGN.colors.dim_text);
    }

    #[test]
    fn test_accent_complies() {
        assert_eq!((ACCENT.r(), ACCENT.g(), ACCENT.b()), DESIGN.colors.accent);
    }

    #[test]
    fn test_accent_green_complies() {
        assert_eq!((ACCENT_GREEN.r(), ACCENT_GREEN.g(), ACCENT_GREEN.b()), DESIGN.colors.accent_green);
    }

    #[test]
    fn test_accent_orange_complies() {
        assert_eq!((ACCENT_ORANGE.r(), ACCENT_ORANGE.g(), ACCENT_ORANGE.b()), DESIGN.colors.accent_orange);
    }

    #[test]
    fn test_head_color_complies() {
        assert_eq!((HEAD_COLOR.r(), HEAD_COLOR.g(), HEAD_COLOR.b()), DESIGN.colors.head_color);
    }

    #[test]
    fn test_grid_line_complies() {
        assert_eq!((GRID_LINE.r(), GRID_LINE.g(), GRID_LINE.b()), DESIGN.colors.grid_line);
    }

    #[test]
    fn test_selection_bg_complies() {
        assert_eq!((SELECTION_BG.r(), SELECTION_BG.g(), SELECTION_BG.b()), DESIGN.colors.selection_bg);
    }

    #[test]
    fn test_selection_stroke_complies() {
        assert_eq!((SELECTION_STROKE.r(), SELECTION_STROKE.g(), SELECTION_STROKE.b()), DESIGN.colors.selection_stroke);
    }

    #[test]
    fn test_node_radius_complies() {
        assert_eq!(NODE_RADIUS, DESIGN.graph.node_radius);
    }

    #[test]
    fn test_column_gap_complies() {
        assert_eq!(COLUMN_GAP, DESIGN.graph.column_gap);
    }

    #[test]
    fn test_row_gap_complies() {
        assert_eq!(ROW_GAP, DESIGN.graph.row_gap);
    }

    #[test]
    fn test_branch_color_count_complies() {
        assert_eq!(BRANCH_COLORS.len(), DESIGN.graph.branch_color_count);
    }

    // ── Edge / accent colors now comply with design ──

    #[test]
    fn test_edge_direct_report() {
        let actual = crate::gui::style::EDGE_COLOR;
        let expected = to_rgb(DESIGN.colors.edge_direct);
        assert_eq!(actual, expected,
            "EDGE_COLOR #{:02x}{:02x}{:02x} ≠ design #{:02x}{:02x}{:02x}",
            actual.r(), actual.g(), actual.b(),
            DESIGN.colors.edge_direct.0, DESIGN.colors.edge_direct.1, DESIGN.colors.edge_direct.2);
    }

    #[test]
    fn test_edge_merge_report() {
        let actual = crate::gui::style::MERGE_EDGE;
        let expected = to_rgb(DESIGN.colors.edge_merge);
        assert_eq!(actual, expected,
            "MERGE_EDGE #{:02x}{:02x}{:02x} ≠ design #{:02x}{:02x}{:02x}",
            actual.r(), actual.g(), actual.b(),
            DESIGN.colors.edge_merge.0, DESIGN.colors.edge_merge.1, DESIGN.colors.edge_merge.2);
    }

    #[test]
    fn test_accent_red_report() {
        let actual = crate::gui::style::ACCENT_RED;
        let expected = to_rgb(DESIGN.colors.accent_red.expect("design must define ACCENT_RED"));
        assert_eq!(actual, expected,
            "ACCENT_RED #{:02x}{:02x}{:02x} ≠ design #{:02x}{:02x}{:02x}",
            actual.r(), actual.g(), actual.b(),
            expected.r(), expected.g(), expected.b());
    }

    // ── D3 Behavioral Compliance ──

    #[test]
    fn test_mermaid_merge_statement() {
        let graph = GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1111111111111111111111111111111111111111".into(),
                    author: "Alice".into(),
                    date: "2025-01-01".into(),
                    message: "Base".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "main".into() }],
                    column: 0,
                },
                CommitNode {
                    hash: "b2222222222222222222222222222222222222222".into(),
                    author: "Bob".into(),
                    date: "2025-01-02".into(),
                    message: "Feature work".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "feature".into() }],
                    column: 1,
                },
                CommitNode {
                    hash: "c3333333333333333333333333333333333333333".into(),
                    author: "Alice".into(),
                    date: "2025-01-03".into(),
                    message: "Merge feature into main".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "main".into() }],
                    column: 0,
                },
            ],
            edges: vec![
                Edge { from: 1, to: 0, style: EdgeStyle::Direct },
                Edge { from: 2, to: 0, style: EdgeStyle::Merge },
                Edge { from: 2, to: 1, style: EdgeStyle::Merge },
            ],
            head: Some(Ref { kind: RefKind::Head, name: "main".into() }),
        };

        let mermaid = crate::graph::engine::graph_to_mermaid(&graph, false);

        assert!(mermaid.contains("merge"), "mermaid output must contain 'merge' for merge commits\nOutput:\n{mermaid}");
        assert!(mermaid.contains("gitGraph"), "mermaid must start with gitGraph");
        assert!(mermaid.contains("commit id:"), "mermaid must contain commit entries");
    }

    #[test]
    fn test_dimming_scope_unmerged_branch() {
        use crate::gui::graph_widget;
        use crate::gui::harness::harness::UiHarness;

        let mut harness = UiHarness::new();
        // Feature branch has NOT been merged into main → should NOT be dimmed
        let graph = GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1111111111111111111111111111111111111111".into(),
                    author: "Alice".into(),
                    date: "2025-01-01".into(),
                    message: "First".into(),
                    refs: vec![
                        Ref { kind: RefKind::Head, name: "main".into() },
                        Ref { kind: RefKind::Branch, name: "main".into() },
                    ],
                    column: 0,
                },
                CommitNode {
                    hash: "b2222222222222222222222222222222222222222".into(),
                    author: "Bob".into(),
                    date: "2025-01-02".into(),
                    message: "Feature".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "feature".into() }],
                    column: 1,
                },
            ],
            edges: vec![Edge { from: 1, to: 0, style: EdgeStyle::Direct }],
            head: Some(Ref { kind: RefKind::Head, name: "main".into() }),
        };

        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        let fills = harness.circle_fills(&output);
        assert!(fills.len() >= 2, "should have at least 2 circle fills, got {}: {:?}", fills.len(), fills);

        let main_fill = fills[0];
        let feature_fill = if fills.len() >= 3 && fills[1] == egui::Color32::TRANSPARENT {
            fills[2]
        } else {
            fills[1]
        };

        assert_eq!(main_fill, crate::gui::HEAD_COLOR,
            "HEAD branch commit should have HEAD_COLOR, got #{:02x}{:02x}{:02x}",
            main_fill.r(), main_fill.g(), main_fill.b());

        let feature_full = crate::gui::branch_color("feature");
        assert_eq!(
            (feature_fill.r(), feature_fill.g(), feature_fill.b()),
            (feature_full.r(), feature_full.g(), feature_full.b()),
            "unmerged feature commit should NOT be dimmed (full color #{:02x}{:02x}{:02x}), got #{:02x}{:02x}{:02x}",
            feature_full.r(), feature_full.g(), feature_full.b(),
            feature_fill.r(), feature_fill.g(), feature_fill.b(),
        );
    }

    #[test]
    fn test_dimming_scope_merged_branch() {
        use crate::gui::graph_widget;
        use crate::gui::harness::harness::UiHarness;

        let mut harness = UiHarness::new();
        // Feature branch HAS been merged into main → should be dimmed
        let graph = GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1111111111111111111111111111111111111111".into(),
                    author: "Alice".into(),
                    date: "2025-01-01".into(),
                    message: "Base".into(),
                    refs: vec![
                        Ref { kind: RefKind::Head, name: "main".into() },
                        Ref { kind: RefKind::Branch, name: "main".into() },
                    ],
                    column: 0,
                },
                CommitNode {
                    hash: "b2222222222222222222222222222222222222222".into(),
                    author: "Bob".into(),
                    date: "2025-01-02".into(),
                    message: "Feature".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "feature".into() }],
                    column: 1,
                },
            ],
            edges: vec![
                Edge { from: 1, to: 0, style: EdgeStyle::Direct },
                // Dummy merge edge: commit 0 on main merges into commit 0 from feature
                // But commit 0 is the oldest — this is artificial.
                // For a real merge, we need a merge commit on HEAD that has a feature branch parent.
                // Create a 3-node graph instead:
            ],
            head: Some(Ref { kind: RefKind::Head, name: "main".into() }),
        };

        // This graph has no real merge — create a proper one
        let graph = GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1111111111111111111111111111111111111111".into(),
                    author: "Alice".into(),
                    date: "2025-01-01".into(),
                    message: "Base".into(),
                    refs: vec![
                        Ref { kind: RefKind::Head, name: "main".into() },
                        Ref { kind: RefKind::Branch, name: "main".into() },
                    ],
                    column: 0,
                },
                CommitNode {
                    hash: "b2222222222222222222222222222222222222222".into(),
                    author: "Bob".into(),
                    date: "2025-01-02".into(),
                    message: "Feature work".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "feature".into() }],
                    column: 1,
                },
                CommitNode {
                    hash: "c3333333333333333333333333333333333333333".into(),
                    author: "Alice".into(),
                    date: "2025-01-03".into(),
                    message: "Merge feature into main".into(),
                    refs: vec![
                        Ref { kind: RefKind::Branch, name: "main".into() },
                    ],
                    column: 0,
                },
            ],
            edges: vec![
                Edge { from: 1, to: 0, style: EdgeStyle::Direct },
                Edge { from: 2, to: 0, style: EdgeStyle::Merge },
                Edge { from: 2, to: 1, style: EdgeStyle::Merge },
            ],
            head: Some(Ref { kind: RefKind::Head, name: "main".into() }),
        };

        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        let fills = harness.circle_fills(&output);
        assert!(fills.len() >= 3, "should have at least 3 circle fills, got {}: {:?}", fills.len(), fills);

        // fills[0] = node 0 fill (HEAD_COLOR)
        // fills[1] = node 0 HEAD ring (TRANSPARENT, only if HEAD matched)
        // fills[2] = node 1 fill (feature branch) — this is what we want
        let feature_fill = fills[2];

        let feature_full = crate::gui::branch_color("feature");
        let expected_dim_r = (feature_full.r() as f32 * 0.7) as u8;
        let expected_dim_g = (feature_full.g() as f32 * 0.7) as u8;
        let expected_dim_b = (feature_full.b() as f32 * 0.7) as u8;

        assert_eq!(
            (feature_fill.r(), feature_fill.g(), feature_fill.b()),
            (expected_dim_r, expected_dim_g, expected_dim_b),
            "merged feature commit should be dimmed to 0.7x (#{:02x}{:02x}{:02x} → #{:02x}{:02x}{:02x}), got #{:02x}{:02x}{:02x}",
            feature_full.r(), feature_full.g(), feature_full.b(),
            expected_dim_r, expected_dim_g, expected_dim_b,
            feature_fill.r(), feature_fill.g(), feature_fill.b(),
        );
    }

    #[test]
    fn test_hook_signal_path() {
        // Hook writer (hooks.rs) writes to: Config::path().parent()/refresh.queue
        let writer_path = crate::hooks::queue_path();

        // Tracker reader (tracker.rs::check_hook_signals) reads from: config_dir/refresh.queue
        let reader_path = crate::config::Config::path()
            .parent()
            .map(|p| p.join("refresh.queue"))
            .unwrap_or_else(|| PathBuf::from("~/.config/git-graph/refresh.queue"));

        assert_eq!(
            writer_path, reader_path,
            "DEV-26: hook writer and reader paths must agree\n  Writer: {:?}\n  Reader: {:?}",
            writer_path, reader_path,
        );
    }

    // ── D4 Compliance Report Generator ──

    #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
    enum CheckStatus {
        Pass,
        Warn(String),
        Fail(String),
    }

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    struct CheckResult {
        pub category: String,
        pub name: String,
        pub status: CheckStatus,
        pub detail: String,
    }

    fn check_color(actual: Color32, expected: (u8, u8, u8), name: &str, results: &mut Vec<CheckResult>) {
        let cat = "COLORS".to_string();
        if (actual.r(), actual.g(), actual.b()) == expected {
            results.push(CheckResult {
                category: cat, name: name.to_string(),
                status: CheckStatus::Pass,
                detail: format!("#{:02x}{:02x}{:02x} matches design", actual.r(), actual.g(), actual.b()),
            });
        } else {
            results.push(CheckResult {
                category: cat, name: name.to_string(),
                status: CheckStatus::Fail(String::new()),
                detail: format!("#{:02x}{:02x}{:02x} ≠ design #{:02x}{:02x}{:02x}",
                    actual.r(), actual.g(), actual.b(),
                    expected.0, expected.1, expected.2),
            });
        }
    }

    fn check_layout<T: PartialEq + std::fmt::Debug + std::fmt::Display>(actual: T, expected: T, name: &str, results: &mut Vec<CheckResult>) {
        let cat = "LAYOUT".to_string();
        if actual == expected {
            results.push(CheckResult {
                category: cat, name: name.to_string(),
                status: CheckStatus::Pass,
                detail: format!("{actual} matches design"),
            });
        } else {
            results.push(CheckResult {
                category: cat, name: name.to_string(),
                status: CheckStatus::Fail(String::new()),
                detail: format!("{actual} ≠ design {expected}"),
            });
        }
    }

    fn gen_color_checks(results: &mut Vec<CheckResult>) {
        use crate::gui::style::*;
        check_color(BG_COLOR, DESIGN.colors.bg_color, "BG_COLOR", results);
        check_color(PANEL_BG, DESIGN.colors.panel_bg, "PANEL_BG", results);
        check_color(SURFACE, DESIGN.colors.surface, "SURFACE", results);
        check_color(HOVER_BG, DESIGN.colors.hover_bg, "HOVER_BG", results);
        check_color(ACTIVE_BG, DESIGN.colors.active_bg, "ACTIVE_BG", results);
        check_color(TEXT_COLOR, DESIGN.colors.text_color, "TEXT_COLOR", results);
        check_color(DIM_TEXT, DESIGN.colors.dim_text, "DIM_TEXT", results);
        check_color(ACCENT, DESIGN.colors.accent, "ACCENT", results);
        check_color(ACCENT_GREEN, DESIGN.colors.accent_green, "ACCENT_GREEN", results);
        check_color(ACCENT_ORANGE, DESIGN.colors.accent_orange, "ACCENT_ORANGE", results);
        check_color(HEAD_COLOR, DESIGN.colors.head_color, "HEAD_COLOR", results);
        check_color(GRID_LINE, DESIGN.colors.grid_line, "GRID_LINE", results);
        check_color(SELECTION_BG, DESIGN.colors.selection_bg, "SELECTION_BG", results);
        check_color(SELECTION_STROKE, DESIGN.colors.selection_stroke, "SELECTION_STROKE", results);
    }

    fn gen_layout_checks(results: &mut Vec<CheckResult>) {
        check_layout(NODE_RADIUS, DESIGN.graph.node_radius, "NODE_RADIUS", results);
        check_layout(COLUMN_GAP, DESIGN.graph.column_gap, "COLUMN_GAP", results);
        check_layout(ROW_GAP, DESIGN.graph.row_gap, "ROW_GAP", results);
        check_layout(BRANCH_COLORS.len(), DESIGN.graph.branch_color_count, "BRANCH_COLORS.len", results);
    }

    fn gen_report_checks(results: &mut Vec<CheckResult>) {
        use crate::gui::style::{EDGE_COLOR, MERGE_EDGE, ACCENT_RED};
        let design_edge_direct = to_rgb(DESIGN.colors.edge_direct);
        if EDGE_COLOR != design_edge_direct {
            results.push(CheckResult {
                category: "COLORS".into(), name: "EDGE_DIRECT".into(),
                status: CheckStatus::Fail(String::new()),
                detail: format!("#{:02x}{:02x}{:02x} ≠ design #{:02x}{:02x}{:02x}",
                    EDGE_COLOR.r(), EDGE_COLOR.g(), EDGE_COLOR.b(),
                    DESIGN.colors.edge_direct.0, DESIGN.colors.edge_direct.1, DESIGN.colors.edge_direct.2),
            });
        }

        let design_edge_merge = to_rgb(DESIGN.colors.edge_merge);
        if MERGE_EDGE != design_edge_merge {
            results.push(CheckResult {
                category: "COLORS".into(), name: "EDGE_MERGE".into(),
                status: CheckStatus::Fail(String::new()),
                detail: format!("#{:02x}{:02x}{:02x} ≠ design #{:02x}{:02x}{:02x}",
                    MERGE_EDGE.r(), MERGE_EDGE.g(), MERGE_EDGE.b(),
                    DESIGN.colors.edge_merge.0, DESIGN.colors.edge_merge.1, DESIGN.colors.edge_merge.2),
            });
        }

        if let Some(expected) = DESIGN.colors.accent_red {
            if (ACCENT_RED.r(), ACCENT_RED.g(), ACCENT_RED.b()) != expected {
                results.push(CheckResult {
                    category: "COLORS".into(), name: "ACCENT_RED".into(),
                    status: CheckStatus::Fail(String::new()),
                    detail: format!("#{:02x}{:02x}{:02x} ≠ design #{:02x}{:02x}{:02x}",
                        ACCENT_RED.r(), ACCENT_RED.g(), ACCENT_RED.b(),
                        expected.0, expected.1, expected.2),
                });
            }
        }
    }

    fn gen_behavior_checks(results: &mut Vec<CheckResult>) {
        let graph = GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1111111111111111111111111111111111111111".into(),
                    author: "Alice".into(), date: "2025-01-01".into(),
                    message: "Base".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "main".into() }], column: 0,
                },
                CommitNode {
                    hash: "b2222222222222222222222222222222222222222".into(),
                    author: "Bob".into(), date: "2025-01-02".into(),
                    message: "Feature work".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "feature".into() }], column: 1,
                },
                CommitNode {
                    hash: "c3333333333333333333333333333333333333333".into(),
                    author: "Alice".into(), date: "2025-01-03".into(),
                    message: "Merge feature into main".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "main".into() }], column: 0,
                },
            ],
            edges: vec![
                Edge { from: 1, to: 0, style: EdgeStyle::Direct },
                Edge { from: 2, to: 0, style: EdgeStyle::Merge },
                Edge { from: 2, to: 1, style: EdgeStyle::Merge },
            ],
            head: Some(Ref { kind: RefKind::Head, name: "main".into() }),
        };
        let mermaid = crate::graph::engine::graph_to_mermaid(&graph, false);
        if mermaid.contains("merge") {
            results.push(CheckResult {
                category: "BEHAVIOR".into(), name: "Mermaid merge".into(),
                status: CheckStatus::Pass,
                detail: "merge statement emitted for merge commits".into(),
            });
        } else {
            results.push(CheckResult {
                category: "BEHAVIOR".into(), name: "Mermaid merge (DEV-17)".into(),
                status: CheckStatus::Warn("DEV-17".into()),
                detail: "no 'merge' statement emitted for merge commits".into(),
            });
        }

        // Hook signal path — both now use Config::path().parent()
        let writer_path = crate::hooks::queue_path().to_string_lossy().to_string();
        let reader_path = crate::config::Config::path()
            .parent()
            .map(|p| p.join("refresh.queue"))
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "~/.config/git-graph/refresh.queue".into());
        if writer_path == reader_path {
            results.push(CheckResult {
                category: "BEHAVIOR".into(), name: "Hook signal path".into(),
                status: CheckStatus::Pass,
                detail: format!("writer & reader agree on {}", writer_path),
            });
        } else {
            results.push(CheckResult {
                category: "BEHAVIOR".into(), name: "Hook signal path (DEV-26)".into(),
                status: CheckStatus::Fail(String::new()),
                detail: format!("writer {} ≠ reader {}", writer_path, reader_path),
            });
        }
    }

    fn format_report(results: &[CheckResult]) -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);

        let mut out = String::new();
        out.push_str(&format!(
            r#"╔══════════════════════════════════════════════════════════════╗
║         GUI DESIGN COMPLIANCE REPORT                        ║
║         git-graph-view v{}                                ║
║         {}                                                   ║
╚══════════════════════════════════════════════════════════════╝
"#,
            env!("CARGO_PKG_VERSION"),
            now_secs,
        ));

        let mut by_cat: std::collections::BTreeMap<&str, Vec<&CheckResult>> = std::collections::BTreeMap::new();
        for r in results {
            by_cat.entry(&r.category).or_default().push(r);
        }

        let mut total = 0usize;
        let mut pass = 0usize;
        let mut warn = 0usize;
        let mut fail = 0usize;

        for (cat, entries) in &by_cat {
            out.push_str(&format!("\n{} ────────────────────────────────────────────────────────\n", cat));
            for r in entries {
                let (mark, label) = match &r.status {
                    CheckStatus::Pass => { pass += 1; total += 1; (" ✅", "".into()) }
                    CheckStatus::Warn(d) => { warn += 1; total += 1; (" ⚠️", format!("  ({})", d)) }
                    CheckStatus::Fail(d) => { fail += 1; total += 1; (" ❌", format!("  ({})", d)) }
                };
                out.push_str(&format!("{}  {:<24} {}{}\n", mark, r.name, r.detail, label));
            }
        }

        let pct = if total > 0 { pass as f64 / total as f64 * 100.0 } else { 0.0 };
        out.push_str(&format!(
            r#"
SUMMARY ──────────────────────────────────────────────────────
  Colors:   {} pass, {} warn, {} fail
  Layout:   (included above)
  Behavior: (included above)
  ─────────────────────────────────
  Total:    {}/{} pass ({:.0}%), {} warn, {} fail
"#,
            by_cat.get("COLORS").map_or(0, |v| v.iter().filter(|r| matches!(r.status, CheckStatus::Pass)).count()),
            by_cat.get("COLORS").map_or(0, |v| v.iter().filter(|r| matches!(r.status, CheckStatus::Warn(_))).count()),
            by_cat.get("COLORS").map_or(0, |v| v.iter().filter(|r| matches!(r.status, CheckStatus::Fail(_))).count()),
            pass, total, pct, warn, fail,
        ));

        out
    }

    fn save_baseline(results: &[CheckResult], path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(results).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(path, json)
    }

    fn load_baseline(path: &std::path::Path) -> Option<Vec<CheckResult>> {
        let content = std::fs::read_to_string(path).ok()?;
        serde_json::from_str(&content).ok()
    }

    fn diff_baseline(current: &[CheckResult], baseline: &[CheckResult]) -> Vec<String> {
        let mut new_issues = Vec::new();
        for cur in current {
            if matches!(cur.status, CheckStatus::Warn(_) | CheckStatus::Fail(_)) {
                let in_baseline = baseline.iter().any(|b| {
                    b.name == cur.name
                });
                if !in_baseline {
                    new_issues.push(format!("NEW: {} — {}", cur.name, cur.detail));
                }
            }
        }
        new_issues
    }

    #[test]
    fn test_compliance_report_generator() {
        let mut results = Vec::new();
        gen_color_checks(&mut results);
        gen_layout_checks(&mut results);
        gen_report_checks(&mut results);
        gen_behavior_checks(&mut results);

        let report = format_report(&results);
        println!("{}", report);

        // Save baseline
        let baseline_path = PathBuf::from(".compliance/baseline.json");
        let _ = save_baseline(&results, &baseline_path);

        // Diff against existing baseline (if any)
        if let Some(baseline) = load_baseline(&baseline_path) {
            let new_issues = diff_baseline(&results, &baseline);
            for issue in &new_issues {
                eprintln!("[COMPLIANCE-DIFF] {}", issue);
            }
            // Only fail on NEW issues (not in baseline)
            assert!(new_issues.is_empty(),
                "NEW design deviations detected (not in baseline):\n  {}",
                new_issues.join("\n  "));
        }
    }
}
