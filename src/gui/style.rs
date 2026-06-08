use egui::Color32;

pub const BG_COLOR: Color32 = Color32::from_rgb(0x1e, 0x1e, 0x2e);
pub const PANEL_BG: Color32 = Color32::from_rgb(0x28, 0x28, 0x3a);
pub const TEXT_COLOR: Color32 = Color32::from_rgb(0xcd, 0xd6, 0xf4);
pub const DIM_TEXT: Color32 = Color32::from_rgb(0x70, 0x70, 0x90);
pub const ACCENT: Color32 = Color32::from_rgb(0x4e, 0xc9, 0xb0);
pub const HEAD_COLOR: Color32 = Color32::from_rgb(0xff, 0xd7, 0x00);

pub fn setup_custom_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.dark_mode = true;
    style.visuals.panel_fill = PANEL_BG;
    style.visuals.widgets.noninteractive.bg_fill = PANEL_BG;
    style.visuals.window_fill = BG_COLOR;
    style.visuals.faint_bg_color = PANEL_BG;
    style.visuals.selection.bg_fill = Color32::from_rgb(0x40, 0x40, 0x60);
    ctx.set_style(style);
}