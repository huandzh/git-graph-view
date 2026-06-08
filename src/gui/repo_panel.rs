use egui::{Ui, CornerRadius, Frame};
use crate::gui::{PANEL_BG, DIM_TEXT};

pub fn draw(ui: &mut Ui, state: &mut super::GraphApp) {
    let panel_frame = Frame {
        fill: PANEL_BG,
        corner_radius: CornerRadius::same(4),
        ..Default::default()
    };

    panel_frame.show(ui, |ui| {
        ui.set_min_width(200.0);
        ui.vertical(|ui| {
            ui.heading("Repositories");
            ui.separator();

            let repos = state.tracker.cached_graphs.keys().cloned().collect::<Vec<_>>();
            let empty = repos.is_empty();

            if empty {
                ui.add_space(12.0);
                ui.colored_label(DIM_TEXT, "No repos tracked yet.");
                ui.colored_label(DIM_TEXT, "Click 'Add Repo' or use CLI:");
                ui.colored_label(DIM_TEXT, "  git-graph repo add <path>");
                ui.add_space(8.0);
            }

            for (_idx, repo_path) in repos.iter().enumerate() {
                let repo_name = repo_path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| repo_path.to_string_lossy().to_string());

                let is_selected = state.selected_repo.as_ref() == Some(repo_path);

                let badge = if state.tracker.cached_graphs.contains_key(repo_path) {
                    "OK"
                } else {
                    "..."
                };

                let label = format!("{}  [{}]", repo_name, badge);
                let resp = ui.selectable_label(is_selected, &label);
                if resp.clicked() {
                    state.selected_repo = Some(repo_path.clone());
                    state.selected_commit = None;
                }
            }

            ui.add_space(8.0);
            ui.separator();

            // Add Repo button with file dialog
            if ui.button("+ Add Repo").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Select a Git Repository")
                    .pick_folder()
                {
                    let path_str = path.to_string_lossy().to_string();
                    // Verify it's a git repo
                    let git_dir = path.join(".git");
                    if git_dir.exists() {
                        state.tracker.cached_graphs.entry(path.clone()).or_insert_with(|| {
                            crate::graph::engine::run_git_log(&path).unwrap_or_default()
                        });
                        state.selected_repo = Some(path);
                        // Persist to config
                        let mut cfg = crate::config::Config::load();
                        cfg.add_repo(&path_str);
                        let _ = cfg.save();
                    }
                }
            }

            ui.add_space(4.0);

            // Refresh button for selected repo
            if let Some(repo) = &state.selected_repo.clone() {
                if ui.button("⟳ Refresh").clicked() {
                    let _ = state.tracker.refresh_repo(repo);
                }
            }

            ui.add_space(8.0);
            ui.separator();
            ui.checkbox(&mut state.auto_refresh, "Auto-refresh");
        });
    });
}