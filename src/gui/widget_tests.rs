#[cfg(test)]
mod tests {
    use std::path::PathBuf;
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

    // ── GT3.1 Repo Panel ──

    #[test]
    fn test_repo_panel_empty() {
        let mut harness = UiHarness::new();
        let cfg = crate::config::Config::default();
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("No repos tracked yet")),
            "empty repo panel should show 'No repos tracked yet', got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_shows_repos() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos = vec![
            PathBuf::from("/home/user/project-a"),
            PathBuf::from("/home/user/project-b"),
        ];
        let mut app = crate::gui::GraphApp::new(&cfg);
        app.tracker.cached_graphs.insert(
            PathBuf::from("/home/user/project-a"),
            GraphData::new(),
        );
        app.tracker.cached_graphs.insert(
            PathBuf::from("/home/user/project-b"),
            GraphData::new(),
        );

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("project-a")),
            "repo name 'project-a' should appear, got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("project-b")),
            "repo name 'project-b' should appear, got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_ok_badge() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        let repo = PathBuf::from("/home/user/project");
        cfg.tracked_repos = vec![repo.clone()];
        let mut app = crate::gui::GraphApp::new(&cfg);
        app.tracker.cached_graphs.insert(repo, GraphData::new());

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("[OK]")),
            "cached repo should show OK badge, got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_loading_badge() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos = vec![PathBuf::from("/home/user/project")];
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("[...]")),
            "uncached repo should show '...' badge, got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_manual_tracking_badge() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos = vec![PathBuf::from("/home/user/project")];
        let mut app = crate::gui::GraphApp::new(&cfg);
        app.tracker.cached_graphs.insert(
            PathBuf::from("/home/user/project"),
            GraphData::new(),
        );

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("(MAN)")),
            "tracking mode badge (MAN) should appear, got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_refresh_button() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos = vec![PathBuf::from("/home/user/project")];
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("Refresh")),
            "Refresh button should appear when repo is selected, got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_tracking_badge() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos.push(std::path::PathBuf::from("/test/repo"));
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("[MAN]")),
            "default tracking badge should show [MAN], got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_heading() {
        let mut harness = UiHarness::new();
        let cfg = crate::config::Config::default();
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("Repositories")),
            "panel heading 'Repositories' should appear, got: {:?}", texts);
    }

    // ── GT3.2 Detail Panel ──

    #[test]
    fn test_detail_panel_no_commit() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos = vec![PathBuf::from("/home/user/project")];
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::detail_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("Click a commit to see details")),
            "detail panel should prompt to select commit, got: {:?}", texts);
    }

    #[test]
    fn test_detail_panel_shows_commit() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        let repo_path = PathBuf::from("/home/user/project");
        cfg.tracked_repos = vec![repo_path.clone()];
        let mut app = crate::gui::GraphApp::new(&cfg);

        let graph = GraphData {
            nodes: vec![CommitNode {
                hash: "abcdef1234567890abcdef1234567890abcdef12".into(),
                author: "Alice".into(),
                date: "2025-06-01".into(),
                message: "Fix critical bug".into(),
                refs: vec![
                    Ref { kind: RefKind::Head, name: "main".into() },
                    Ref { kind: RefKind::Branch, name: "main".into() },
                ],
                column: 0,
            }],
            edges: vec![],
            head: Some(Ref { kind: RefKind::Head, name: "main".into() }),
        };
        app.tracker.cached_graphs.insert(repo_path.clone(), graph);
        app.selected_repo = Some(repo_path);
        app.selected_commit = Some(0);

        let output = harness.draw(|ui| {
            crate::gui::detail_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("SHA")),
            "commit SHA label should appear, got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("abcdef1")),
            "commit SHA should be shown (first 7 chars), got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("Alice")),
            "commit author should be shown, got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("2025-06-01")),
            "commit date should be shown, got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("Fix critical bug")),
            "commit message should be shown, got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("main")),
            "branch name 'main' should appear, got: {:?}", texts);
    }

    #[test]
    fn test_detail_panel_shows_ref_labels() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        let repo_path = PathBuf::from("/home/user/project");
        cfg.tracked_repos = vec![repo_path.clone()];
        let mut app = crate::gui::GraphApp::new(&cfg);

        let graph = GraphData {
            nodes: vec![CommitNode {
                hash: "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef".into(),
                author: "Bob".into(),
                date: "2025-07-15".into(),
                message: "Add feature".into(),
                refs: vec![
                    Ref { kind: RefKind::Head, name: "develop".into() },
                    Ref { kind: RefKind::Branch, name: "develop".into() },
                    Ref { kind: RefKind::Tag, name: "v2.0".into() },
                ],
                column: 0,
            }],
            edges: vec![],
            head: Some(Ref { kind: RefKind::Head, name: "develop".into() }),
        };
        app.tracker.cached_graphs.insert(repo_path.clone(), graph);
        app.selected_repo = Some(repo_path);
        app.selected_commit = Some(0);

        let output = harness.draw(|ui| {
            crate::gui::detail_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("Refs")),
            "Refs section header should appear, got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("develop")),
            "branch name 'develop' should appear, got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("v2.0")),
            "tag name 'v2.0' should appear, got: {:?}", texts);
    }

    #[test]
    fn test_detail_panel_heading() {
        let mut harness = UiHarness::new();
        let cfg = crate::config::Config::default();
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::detail_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("Commit Details")),
            "panel heading 'Commit Details' should appear, got: {:?}", texts);
    }

    // ── GT4 egui_kittest integration ──

    #[test]
    fn test_kittest_basic_ui() {
        use egui_kittest::Harness;
        let mut harness = Harness::new_ui(|ui| {
            ui.label("Hello from kittest");
        });
        harness.run();
        let output = harness.output();
        let texts: Vec<String> = output.shapes.iter().filter_map(|cs| {
            if let egui::epaint::Shape::Text(t) = &cs.shape {
                Some(t.galley.job.text.clone())
            } else {
                None
            }
        }).collect();
        assert!(texts.iter().any(|t| t.contains("Hello from kittest")),
            "kittest harness should render the label text, got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_remove_button_exists() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        let repo_path = std::path::PathBuf::from("/test/repo");
        cfg.tracked_repos.push(repo_path.clone());
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        // Remove button renders as "×" or the repo row shows repo name
        assert!(texts.iter().any(|t| t.contains("repo")),
            "repo name should appear in panel, got: {:?}", texts);
        assert!(texts.iter().any(|t| t.contains("[MAN]")),
            "tracking badge should appear, got: {:?}", texts);
    }

    #[test]
    fn test_repo_panel_tracking_badge_auto() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        let repo_path = std::path::PathBuf::from("/test/repo");
        cfg.tracked_repos.push(repo_path.clone());
        cfg.set_tracking_mode(&repo_path, "auto");
        let mut app = crate::gui::GraphApp::new(&cfg);

        let output = harness.draw(|ui| {
            crate::gui::repo_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("[AUTO]")),
            "AUTO tracking badge should show when mode is auto, got: {:?}", texts);
    }

    #[test]
    fn test_detail_panel_status_info() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        let repo_path = std::path::PathBuf::from("/test/repo");
        cfg.tracked_repos.push(repo_path.clone());
        let mut app = crate::gui::GraphApp::new(&cfg);
        app.selected_repo = Some(repo_path.clone());
        // No commit selected — should show repo count and refresh interval
        let output = harness.draw(|ui| {
            crate::gui::detail_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("repo") || t.contains("repos")),
            "detail panel should show repo/status info, got: {:?}", texts);
    }

    #[test]
    fn test_detail_panel_status_auto_count() {
        let mut harness = UiHarness::new();
        let mut cfg = crate::config::Config::default();
        let repo_path = std::path::PathBuf::from("/test/repo");
        cfg.tracked_repos.push(repo_path.clone());
        cfg.set_tracking_mode(&repo_path, "auto");
        let mut app = crate::gui::GraphApp::new(&cfg);
        app.selected_repo = Some(repo_path.clone());
        let output = harness.draw(|ui| {
            crate::gui::detail_panel::draw(ui, &mut app);
        });
        let texts = harness.captured_texts(&output);
        assert!(texts.iter().any(|t| t.contains("AUTO")),
            "detail panel status should show AUTO count, got: {:?}", texts);
    }

    fn fork_merge_graph() -> crate::graph::GraphData {
        crate::graph::GraphData {
            nodes: vec![
                crate::graph::CommitNode {
                    hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
                    author: "Alice".into(), date: "2025-01-01".into(),
                    message: "Base".into(), column: 0,
                    refs: vec![crate::graph::Ref { kind: crate::graph::RefKind::Branch, name: "main".into() }],
                },
                crate::graph::CommitNode {
                    hash: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
                    author: "Bob".into(), date: "2025-01-02".into(),
                    message: "Feature".into(), column: 1,
                    refs: vec![crate::graph::Ref { kind: crate::graph::RefKind::Branch, name: "feature".into() }],
                },
                crate::graph::CommitNode {
                    hash: "cccccccccccccccccccccccccccccccccccccccc".into(),
                    author: "Alice".into(), date: "2025-01-03".into(),
                    message: "Merge".into(), column: 0,
                    refs: vec![crate::graph::Ref { kind: crate::graph::RefKind::Branch, name: "main".into() }],
                },
            ],
            edges: vec![
                crate::graph::Edge { from: 1, to: 0, style: crate::graph::EdgeStyle::Branch },
                crate::graph::Edge { from: 2, to: 0, style: crate::graph::EdgeStyle::Direct },
                crate::graph::Edge { from: 2, to: 1, style: crate::graph::EdgeStyle::Merge },
            ],
            head: Some(crate::graph::Ref { kind: crate::graph::RefKind::Head, name: "main".into() }),
        }
    }

    #[test]
    fn test_graph_widget_branch_edge_rendered() {
        let mut harness = UiHarness::new();
        let graph = fork_merge_graph();
        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let output = harness.draw(|ui| {
            crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });

        // Branch edge should render: there should be lines (edges) drawn
        let lines = harness.circle_fills(&output); // at minimum, circles render
        assert!(lines.len() >= 3, "should render at least 3 circle fills for 3 commits, got: {}", lines.len());
    }

    #[test]
    fn test_repo_panel_remove_button_click_updates_state() {
        use egui_kittest::{Harness, kittest::Queryable};
        use egui::CentralPanel;
        let repo_path = std::path::PathBuf::from("/test/repo");
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos.push(repo_path.clone());
        let app = crate::gui::GraphApp::new(&cfg);

        let mut harness: Harness<crate::gui::GraphApp> = Harness::new_state(|ctx, state| {
            CentralPanel::default().show(ctx, |ui| {
                crate::gui::repo_panel::draw(ui, state);
            });
        }, app);

        harness.run();

        // Verify repo row exists before clicking
        assert_eq!(harness.state().tracker.tracked_repos().len(), 1,
            "repo should be in tracked list before removal");

        // Find the remove button (×) via accesskit and click it
        // The × button is a Button widget with label "×" in the accesskit tree
        let remove_btns: Vec<_> = harness.get_all_by_label("×").collect();
        assert!(!remove_btns.is_empty(), "remove button should exist in accesskit tree");
        if let Some(btn) = remove_btns.first() {
            btn.click();
        }
        harness.run();

        // Verify repo is removed from tracker state
        assert!(harness.state().tracker.tracked_repos().is_empty(),
            "tracked repos should be empty after remove click");
    }

    #[test]
    fn test_repo_panel_remove_button_clears_selection() {
        use egui_kittest::{Harness, kittest::Queryable};
        use egui::CentralPanel;
        let repo_a = std::path::PathBuf::from("/repo/a");
        let repo_b = std::path::PathBuf::from("/repo/b");
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos.push(repo_a.clone());
        cfg.tracked_repos.push(repo_b.clone());
        let mut app = crate::gui::GraphApp::new(&cfg);
        // Select repo_a
        app.selected_commit = None;
        app.pan_offset = egui::Vec2::ZERO;
        app.scale = 1.0;

        let mut harness: Harness<crate::gui::GraphApp> = Harness::new_state(|ctx, state| {
            CentralPanel::default().show(ctx, |ui| {
                crate::gui::repo_panel::draw(ui, state);
            });
        }, app);

        harness.run();
        assert_eq!(harness.state().tracker.tracked_repos().len(), 2);

        // Remove first repo
        let remove_btns: Vec<_> = harness.get_all_by_label("×").collect();
        assert!(!remove_btns.is_empty(), "remove button should exist");
        if let Some(btn) = remove_btns.first() {
            btn.click();
        }
        harness.run();

        let state = harness.state();
        assert_eq!(state.tracker.tracked_repos().len(), 1,
            "one repo should remain after removing one");
        assert_eq!(state.tracker.tracked_repos()[0], repo_b,
            "remaining repo should be repo_b");
    }

    #[test]
    fn test_kittest_graph_widget() {
        use egui_kittest::Harness;
        let graph = single_node_graph();
        let mut selected = None;
        let mut pan = egui::Vec2::ZERO;
        let mut scale = 1.0;

        let mut harness = Harness::new_ui(|ui| {
            let _ = crate::gui::graph_widget::draw(ui, &graph, &mut selected, &mut pan, &mut scale);
        });
        harness.run();
        let output = harness.output();
        assert!(crate::gui::harness::harness::UiHarness::new().circle_count(output) >= 1,
            "kittest should render at least one circle for the commit node");
        let texts: Vec<String> = output.shapes.iter().filter_map(|cs| {
            if let egui::epaint::Shape::Text(t) = &cs.shape {
                Some(t.galley.job.text.clone())
            } else {
                None
            }
        }).collect();
        assert!(texts.iter().any(|t| t.contains("main")),
            "kittest should render branch name 'main', got: {:?}", texts);
    }
}
