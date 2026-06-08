use egui::Color32;

// ─── Modern dark theme with improved contrast ───

pub const BG_COLOR: Color32 = Color32::from_rgb(0x0f, 0x11, 0x17);       // deeper background
pub const PANEL_BG: Color32 = Color32::from_rgb(0x1a, 0x1d, 0x26);       // panel surface
pub const SURFACE: Color32 = Color32::from_rgb(0x25, 0x29, 0x33);        // widget surface
pub const TEXT_COLOR: Color32 = Color32::from_rgb(0xe2, 0xe8, 0xf0);     // high contrast text
pub const DIM_TEXT: Color32 = Color32::from_rgb(0x8b, 0x94, 0xa6);       // secondary text
pub const ACCENT: Color32 = Color32::from_rgb(0x58, 0xa6, 0xff);         // blue accent
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(0x3f, 0xb9, 0x50);   // green
pub const ACCENT_RED: Color32 = Color32::from_rgb(0xef, 0x44, 0x44);     // red
pub const HEAD_COLOR: Color32 = Color32::from_rgb(0xff, 0xd7, 0x00);     // gold for HEAD
pub const GRID_LINE: Color32 = Color32::from_rgb(0x2a, 0x2e, 0x3a);      // subtle grid

pub fn setup_custom_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.panel_fill = PANEL_BG;
    style.visuals.window_fill = BG_COLOR;
    style.visuals.faint_bg_color = SURFACE;
    style.visuals.extreme_bg_color = SURFACE;
    style.visuals.code_bg_color = SURFACE;
    style.visuals.window_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x33, 0x38, 0x45));
    style.visuals.widgets.noninteractive.bg_fill = SURFACE;
    style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT_COLOR);
    style.visuals.widgets.inactive.bg_fill = SURFACE;
    style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.5, TEXT_COLOR);
    style.visuals.widgets.active.bg_fill = ACCENT;
    style.visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0, Color32::WHITE);
    style.visuals.selection.bg_fill = Color32::from_rgb(0x26, 0x41, 0x6a);
    style.visuals.hyperlink_color = ACCENT;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    ctx.set_style(style);
}