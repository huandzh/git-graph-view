use eframe::egui;

use crate::gui::GraphApp;
use crate::gui::{style, repo_panel, graph_widget, detail_panel};

impl eframe::App for GraphApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        style::setup_custom_style(ctx);

        // Top toolbar
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Git Graph View");

                if let Some(repo) = &self.selected_repo {
                    let name = repo.file_name()
                        .map(|n| n.to_string_lossy())
                        .unwrap_or_default();
                    ui.label(format!(" \u{2014} {name}"));
                }
            });
        });

        // Left sidebar
        egui::SidePanel::left("repos")
            .resizable(true)
            .default_width(220.0)
            .show(ctx, |ui| {
                repo_panel::draw(ui, self);
            });

        // Bottom detail panel
        egui::TopBottomPanel::bottom("details")
            .resizable(true)
            .default_height(130.0)
            .min_height(60.0)
            .show(ctx, |ui| {
                detail_panel::draw(ui, self);
            });

        // Center graph
        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(repo) = &self.selected_repo.clone() {
                match self.tracker.get_graph(repo) {
                    Ok(graph) => {
                        graph_widget::draw(
                            ui,
                            graph,
                            &mut self.selected_commit,
                            &mut self.pan_offset,
                            &mut self.scale,
                        );
                    }
                    Err(e) => {
                        ui.colored_label(
                            egui::Color32::from_rgb(0xef, 0x44, 0x44),
                            format!("Error: {e}"),
                        );
                    }
                }
            } else {
                ui.centered_and_justified(|ui| {
                    ui.heading("No repository selected");
                    ui.label("Add a repo with 'git-graph repo add <path>'");
                });
            }
        });

        // Auto-refresh AUTO repos on interval
        let now = std::time::Instant::now();
        for repo in self.tracker.tracked_repos().to_vec() {
            if self.tracking_modes.get(&repo).map(|s| s.as_str()) == Some("auto") {
                if self.last_refresh_time.elapsed().as_secs() >= self.refresh_interval_secs {
                    let _ = self.tracker.refresh_repo(&repo);
                }
            }
        }
        self.last_refresh_time = now;

        // Hook signal polling (always active)
        let signals = self.tracker.check_hook_signals();
        for path in signals {
            let _ = self.tracker.refresh_repo(&path);
        }

        ctx.request_repaint_after(std::time::Duration::from_millis(250));
    }
}

pub fn run_gui(config: crate::config::Config) -> Result<(), Box<dyn std::error::Error>> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("Git Graph View"),
        ..Default::default()
    };

    let app = GraphApp::new(&config);
    eframe::run_native(
        "Git Graph View",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )?;
    Ok(())
}