use egui::{Ui, Color32, CornerRadius, Frame};
use crate::gui::{PANEL_BG, DIM_TEXT};

const GREEN: Color32 = Color32::from_rgb(0x8d, 0xd3, 0x8d);
const BLUE: Color32 = Color32::from_rgb(0x81, 0x8b, 0xd6);

pub fn draw(ui: &mut Ui, state: &mut super::GraphApp) {
    let panel_frame = Frame {
        fill: PANEL_BG,
        corner_radius: CornerRadius::same(4),
        ..Default::default()
    };

    panel_frame.show(ui, |ui| {
        ui.set_min_width(180.0);
        ui.vertical(|ui| {
            ui.heading("Repos");
            ui.separator();

            let repos = state.tracker.cached_graphs.keys().cloned().collect::<Vec<_>>();
            let empty = repos.is_empty();

            if empty {
                ui.add_space(8.0);
                ui.colored_label(DIM_TEXT, "No repos tracked");
                ui.colored_label(DIM_TEXT, "Use 'git-graph repo add'");
                ui.add_space(4.0);
            }

            for (_idx, repo_path) in repos.iter().enumerate() {
                let repo_name = repo_path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| repo_path.to_string_lossy().to_string());

                let is_selected = state.selected_repo.as_ref() == Some(repo_path);

                let badge = if state.tracker.cached_graphs.contains_key(repo_path) {
                    ("OK", GREEN)
                } else {
                    ("...", BLUE)
                };

                let label = format!("{}  {}", repo_name, badge.0);
                ui.selectable_label(is_selected, &label);

                if ui.button("Refresh").clicked() {
                    let _ = state.tracker.refresh_repo(repo_path);
                }
            }

            ui.add_space(8.0);
            ui.checkbox(&mut state.auto_refresh, "Auto-refresh");
        });
    });
}