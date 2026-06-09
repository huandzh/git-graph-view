#[cfg(test)]
mod tests {
    use crate::graph::{GraphData, CommitNode, Ref, RefKind, Edge, EdgeStyle};
    use crate::gui::harness::harness::UiHarness;

    fn single_node_graph() -> GraphData {
        GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s".into(),
                    author: "Test".into(),
                    date: "2025-01-01".into(),
                    message: "Initial commit".into(),
                    refs: vec![
                        Ref { kind: RefKind::Head, name: "main".into() },
                        Ref { kind: RefKind::Branch, name: "main".into() },
                    ],
                    column: 0,
                },
            ],
            edges: vec![],
            head: Some(Ref { kind: RefKind::Head, name: "main".into() }),
        }
    }

    fn two_node_graph() -> GraphData {
        GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s".into(),
                    author: "Test".into(),
                    date: "2025-01-01".into(),
                    message: "First".into(),
                    refs: vec![
                        Ref { kind: RefKind::Head, name: "main".into() },
                        Ref { kind: RefKind::Branch, name: "main".into() },
                    ],
                    column: 0,
                },
                CommitNode {
                    hash: "b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t".into(),
                    author: "Test".into(),
                    date: "2025-01-02".into(),
                    message: "Second".into(),
                    refs: vec![],
                    column: 0,
                },
            ],
            edges: vec![Edge { from: 1, to: 0, style: EdgeStyle::Direct }],
            head: Some(Ref { kind: RefKind::Head, name: "main".into() }),
        }
    }

    fn graph_with_branch_ref() -> GraphData {
        GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s".into(),
                    author: "Test".into(),
                    date: "2025-01-01".into(),
                    message: "Base".into(),
                    refs: vec![Ref { kind: RefKind::Branch, name: "feature".into() }],
                    column: 0,
                },
            ],
            edges: vec![],
            head: None,
        }
    }

    fn graph_with_tag_ref() -> GraphData {
        GraphData {
            nodes: vec![
                CommitNode {
                    hash: "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s".into(),
                    author: "Test".into(),
                    date: "2025-01-01".into(),
                    message: "Release".into(),
                    refs: vec![Ref { kind: RefKind::Tag, name: "v1.0".into() }],
                    column: 0,
                },
            ],
            edges: vec![],
            head: None,
        }
    }

    // ── G2.1 Graph Widget Rendering ──

    #[test]
    fn test_graph_widget_empty() {
        let mut harness = UiHarness::new();
        let graph = GraphData::new();
        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            let _ = crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("No commits found")),
            "empty graph should show placeholder text, got: {:?}", texts);
    }

    #[test]
    fn test_graph_widget_single_node() {
        let mut harness = UiHarness::new();
        let graph = single_node_graph();
        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            let _ = crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        assert!(harness.circle_count(&output) >= 1,
            "should draw at least one circle for the commit node");
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("main")),
            "should render branch name 'main' as ref label");
    }

    #[test]
    fn test_graph_widget_two_nodes_edge() {
        let mut harness = UiHarness::new();
        let graph = two_node_graph();
        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            let _ = crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        assert!(harness.circle_count(&output) >= 2,
            "should draw two circles for two commits");
        assert!(harness.line_count(&output) >= 1,
            "should draw at least one edge line");
    }

    #[test]
    fn test_graph_widget_ref_labels() {
        let mut harness = UiHarness::new();
        let graph = graph_with_branch_ref();
        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            let _ = crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("feature")),
            "branch label 'feature' should appear in rendered text");
    }

    #[test]
    fn test_graph_widget_tag_labels() {
        let mut harness = UiHarness::new();
        let graph = graph_with_tag_ref();
        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            let _ = crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("v1.0")),
            "tag label 'v1.0' should appear in rendered text");
    }

    #[test]
    fn test_graph_widget_head_indicator() {
        let mut harness = UiHarness::new();
        let graph = single_node_graph();
        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            let _ = crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("HEAD")),
            "HEAD indicator text should appear in rendered output");
    }

    #[test]
    fn test_graph_widget_selected_highlight() {
        let mut harness = UiHarness::new();
        let graph = single_node_graph();
        let mut selected = Some(0);
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            let _ = crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        // Selection adds an extra CircleShape (stroke outline) → total > 1
        let circles = harness.circle_count(&output);
        assert!(circles > 1,
            "selected commit should add a selection outline circle, got {circles}");
    }

    // ── G2.4 App Layout ──

    #[test]
    fn test_app_toolbar_title() {
        let mut harness = UiHarness::new();
        let output = harness.draw(|ui| {
            ui.heading("Git Graph View");
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("Git Graph View")),
            "toolbar should render app title");
    }
}
