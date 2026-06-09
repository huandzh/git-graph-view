use egui::{Ui, CornerRadius, Frame};
use crate::gui::{PANEL_BG, DIM_TEXT, SURFACE, TEXT_COLOR, SELECTION_BG, ACCENT, ACCENT_GREEN, ACCENT_ORANGE};
use crate::config::Config;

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

                // Tracking mode badge (clickable toggle)
                let tracking = state.tracking_modes.get(repo_path)
                    .map(|s| s.as_str()).unwrap_or("man")
                    .to_string();
                let label = format!("{}  [{}] ({})", repo_name, badge, if tracking == "auto" { "AUTO" } else { "MAN" });

                let repo_path_clone = repo_path.clone();
                ui.horizontal(|ui| {
                    ui.set_min_width(ui.available_width());

                    // Remove repo button (small X)
                    let remove_btn = egui::Button::new(egui::RichText::new("×").color(egui::Color32::from_rgb(0xef, 0x44, 0x44)))
                        .fill(egui::Color32::TRANSPARENT)
                        .min_size(egui::vec2(20.0, 20.0));
                    if ui.add(remove_btn).clicked() {
                        let mut cfg = Config::load();
                        cfg.remove_repo(&repo_path_clone.to_string_lossy());
                        let _ = cfg.save();
                        state.tracker.remove_repo(&repo_path_clone);
                        state.tracking_modes.remove(&repo_path_clone);
                        if state.selected_repo.as_ref() == Some(&repo_path_clone) {
                            state.selected_repo = state.tracker.tracked_repos().first().cloned();
                        }
                        return;
                    }

                    // Repo selectable label
                    let label2 = label.clone();
                    if is_selected {
                        Frame {
                            fill: SELECTION_BG,
                            corner_radius: CornerRadius::same(4),
                            stroke: egui::Stroke::new(1.0, ACCENT),
                            ..Default::default()
                        }
                        .show(ui, |ui| {
                            let resp = ui.selectable_label(true, &label2);
                            if resp.clicked() {
                                state.selected_repo = Some(repo_path_clone.clone());
                                state.selected_commit = None;
                            }
                        });
                    } else {
                        let resp = ui.selectable_label(false, &label2);
                        if resp.clicked() {
                            state.selected_repo = Some(repo_path_clone.clone());
                            state.selected_commit = None;
                        }
                    }

                    // Click tracking badge to toggle mode
                    let badge_resp = if tracking == "auto" {
                        ui.colored_label(ACCENT_GREEN, "[AUTO]")
                    } else {
                        ui.colored_label(DIM_TEXT, "[MAN]")
                    };
                    if badge_resp.clicked() {
                        let new_mode = if tracking == "auto" { "man" } else { "auto" };
                        let mut cfg = Config::load();
                        cfg.set_tracking_mode(&repo_path_clone, new_mode);
                        let _ = cfg.save();
                        state.tracking_modes.insert(repo_path_clone.clone(), new_mode.to_string());
                    }
                });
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
                        state.tracker.add_repo(path.clone());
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

        });
    });
}