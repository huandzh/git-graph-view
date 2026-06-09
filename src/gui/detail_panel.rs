use egui::{Ui, CornerRadius, Frame};
use crate::gui::{PANEL_BG, TEXT_COLOR, DIM_TEXT};

pub fn draw(ui: &mut Ui, state: &mut super::GraphApp) {
    let panel_frame = Frame {
        fill: PANEL_BG,
        corner_radius: CornerRadius::same(6),
        ..Default::default()
    };

    panel_frame.show(ui, |ui| {
        ui.set_min_height(120.0);
        ui.add_space(4.0);
        ui.heading("Commit Details");
        ui.separator();

        if let Some(repo) = &state.selected_repo.clone() {
            if let Some(idx) = state.selected_commit {
                if let Ok(graph) = state.tracker.get_graph(repo) {
                    if idx < graph.nodes.len() {
                        let node = &graph.nodes[idx];
                        ui.colored_label(TEXT_COLOR, &format!("SHA:  {}", &node.hash[..7]));
                        ui.colored_label(TEXT_COLOR, &format!("Author: {}", node.author));
                        ui.colored_label(TEXT_COLOR, &format!("Date:   {}", node.date));
                        ui.separator();
                        ui.colored_label(TEXT_COLOR, &node.message);

                        if !node.refs.is_empty() {
                            ui.separator();
                            ui.colored_label(DIM_TEXT, "Refs:");
                            for r in &node.refs {
                                let label = match r.kind {
                                    crate::graph::RefKind::Head => format!("  HEAD \u{2192} {}", r.name),
                                    crate::graph::RefKind::Branch => format!("  {}", r.name),
                                    crate::graph::RefKind::Tag => format!("  tag: {}", r.name),
                                };
                                ui.colored_label(TEXT_COLOR, &label);
                            }
                        }

                        ui.add_space(4.0);
                        ui.separator();
                        let repo_count = state.tracker.tracked_repos().len();
                        let auto_count = state.tracking_modes.values().filter(|m| *m == "auto").count();
                        ui.colored_label(DIM_TEXT, format!("{repo_count} repos ({auto_count} AUTO)  |  Refresh: every {interval}s", interval = state.refresh_interval_secs));
                        return;
                    }
                }
            }
            ui.colored_label(DIM_TEXT, "Click a commit to see details");
        } else {
            ui.colored_label(DIM_TEXT, "Select a repo to begin");
        }
    });
}