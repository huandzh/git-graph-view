use egui::{Ui, CornerRadius, Frame};
use crate::gui::{PANEL_BG, DIM_TEXT, SURFACE, TEXT_COLOR, SELECTION_BG, ACCENT, ACCENT_GREEN, ACCENT_ORANGE};

pub fn draw(ui: &mut Ui, state: &mut super::GraphApp) {
    let panel_frame = Frame {
        fill: PANEL_BG,
        corner_radius: CornerRadius::same(6),
        ..Default::default()
    };

    panel_frame.show(ui, |ui| {
        ui.set_min_width(200.0);
        ui.vertical(|ui| {
            ui.add_space(4.0);
            ui.heading("Repositories");
            ui.separator();

            // Show repos from config's tracked_repos, not just cached_graphs
            let repos = state.tracker.tracked_repos().to_vec();
            let empty = repos.is_empty();

            if empty {
                ui.add_space(12.0);
                ui.colored_label(DIM_TEXT, "No repos tracked yet.");
                ui.colored_label(DIM_TEXT, "Click 'Add Repo' or use:");
                ui.colored_label(DIM_TEXT, "  git-graph repo add <path>");
                ui.add_space(8.0);
            }

            for (_idx, repo_path) in repos.iter().enumerate() {
                let repo_name = repo_path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| repo_path.to_string_lossy().to_string());

                let is_selected = state.selected_repo.as_ref() == Some(repo_path);

                // Status badge: OK / NEW / ... / ERR
                let (badge, _badge_color) = if state.tracker.cached_graphs.contains_key(repo_path) {
                    ("OK", ACCENT_GREEN)
                } else {
                    ("...", ACCENT_ORANGE)
                };

                // Tracking mode badge
                let tracking = "MAN";

                let label = format!("{}  [{}] ({})", repo_name, badge, tracking);

                if is_selected {
                    Frame {
                        fill: SELECTION_BG,
                        corner_radius: CornerRadius::same(4),
                        stroke: egui::Stroke::new(1.0, ACCENT),
                        ..Default::default()
                    }
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        let resp = ui.selectable_label(true, &label);
                        if resp.clicked() {
                            state.selected_repo = Some(repo_path.clone());
                            state.selected_commit = None;
                        }
                    });
                } else {
                    let resp = ui.selectable_label(false, &label);
                    if resp.clicked() {
                        state.selected_repo = Some(repo_path.clone());
                        state.selected_commit = None;
                    }
                }
            }

            ui.add_space(8.0);
            ui.separator();

            // Add Repo button
            let add_btn = egui::Button::new(egui::RichText::new("+ Add Repo").color(TEXT_COLOR))
                .fill(SURFACE)
                .min_size(egui::vec2(ui.available_width(), 32.0));
            if ui.add(add_btn).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_title("Select a Git Repository")
                    .pick_folder()
                {
                    let path_str = path.to_string_lossy().to_string();
                    let git_dir = path.join(".git");
                    if git_dir.exists() {
                        state.tracker.cached_graphs.entry(path.clone()).or_insert_with(|| {
                            crate::graph::engine::run_git_log(&path).unwrap_or_default()
                        });
                        state.selected_repo = Some(path);
                        let mut cfg = crate::config::Config::load();
                        cfg.add_repo(&path_str);
                        let _ = cfg.save();
                    }
                }
            }

            ui.add_space(4.0);

            // Refresh button
            if let Some(repo) = &state.selected_repo.clone() {
                let refresh_btn = egui::Button::new(egui::RichText::new("\u{27F3} Refresh").color(TEXT_COLOR))
                    .fill(SURFACE)
                    .min_size(egui::vec2(ui.available_width(), 32.0));
                if ui.add(refresh_btn).clicked() {
                    let _ = state.tracker.refresh_repo(repo);
                }
            }

            ui.add_space(8.0);
            ui.separator();
            ui.checkbox(&mut state.auto_refresh, "Auto-refresh");
        });
    });
}