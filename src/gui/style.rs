use egui::Color32;

// ─── Git Graph View Design Standards ───
// Reference: VS Code Dark+ theme, GitHub Dark, egui Visuals::dark()
// Contrast ratios follow WCAG AA guidelines (4.5:1 for text)

// ─── Background hierarchy ───
pub const BG_COLOR: Color32 = Color32::from_rgb(0x0d, 0x11, 0x1a);       // deepest bg (window)
pub const PANEL_BG: Color32 = Color32::from_rgb(0x15, 0x1b, 0x28);       // panel surface
pub const SURFACE: Color32 = Color32::from_rgb(0x1e, 0x25, 0x36);        // widget surface (buttons, inputs)
pub const HOVER_BG: Color32 = Color32::from_rgb(0x2a, 0x33, 0x4a);       // hover state
pub const ACTIVE_BG: Color32 = Color32::from_rgb(0x35, 0x40, 0x5a);      // active/pressed state

// ─── Text colors (WCAG AA: 4.5:1 minimum) ───
pub const TEXT_COLOR: Color32 = Color32::from_rgb(0xe1, 0xe8, 0xf0);     // primary text (#e1e8f0 on #151b28 = 13.4:1)
pub const DIM_TEXT: Color32 = Color32::from_rgb(0x8b, 0x94, 0xa6);       // secondary text (#8b94a6 on #151b28 = 5.8:1)
// pub const WEAK_TEXT: Color32 = Color32::from_rgb(0x54, 0x5d, 0x6e);      // placeholder/disabled (#545d6e on #1e2536 = 2.5:1, intentional)

// ─── Accent colors ───
pub const ACCENT: Color32 = Color32::from_rgb(0x58, 0xa6, 0xff);         // blue (primary action)
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(0x3f, 0xb9, 0x50);   // green (success, merged)
#[allow(dead_code)]
pub const ACCENT_RED: Color32 = Color32::from_rgb(0xef, 0x44, 0x44);     // red (error, unmerged)
pub const ACCENT_ORANGE: Color32 = Color32::from_rgb(0xd2, 0x99, 0x22);  // orange (warning, ahead)

// ─── Graph-specific ───
pub const HEAD_COLOR: Color32 = Color32::from_rgb(0xff, 0xd7, 0x00);     // gold for HEAD
pub const GRID_LINE: Color32 = Color32::from_rgb(0x1c, 0x23, 0x33);      // subtle grid
pub const EDGE_COLOR: Color32 = Color32::from_rgb(0x4a, 0x55, 0x6e);     // default edge line
pub const MERGE_EDGE: Color32 = Color32::from_rgb(0xd2, 0x99, 0x22);     // merge edge line

// ─── Selection ───
pub const SELECTION_BG: Color32 = Color32::from_rgb(0x1d, 0x3a, 0x5c);   // selected item bg (#1d3a5c on #151b28 = visible)
pub const SELECTION_STROKE: Color32 = Color32::from_rgb(0x58, 0xa6, 0xff); // selected item border

pub fn setup_custom_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    style.visuals.dark_mode = true;
    style.visuals.panel_fill = PANEL_BG;
    style.visuals.window_fill = BG_COLOR;
    style.visuals.faint_bg_color = SURFACE;
    style.visuals.extreme_bg_color = SURFACE;
    style.visuals.code_bg_color = SURFACE;
    style.visuals.override_text_color = Some(TEXT_COLOR);
    style.visuals.hyperlink_color = ACCENT;
    style.visuals.selection.bg_fill = SELECTION_BG;
    style.visuals.selection.stroke = egui::Stroke::new(1.5, SELECTION_STROKE);

    // Window
    style.visuals.window_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x2a, 0x33, 0x4a));
    style.visuals.window_corner_radius = egui::CornerRadius::same(8);

    // Widgets - Non-interactive (labels, separators)
    style.visuals.widgets.noninteractive.bg_fill = SURFACE;
    style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT_COLOR);
    style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x2a, 0x33, 0x4a));

    // Widgets - Inactive (buttons, text edits in normal state)
    style.visuals.widgets.inactive.bg_fill = SURFACE;
    style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.5, TEXT_COLOR);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(0x2a, 0x33, 0x4a));
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);

    // Widgets - Hovered
    style.visuals.widgets.hovered.bg_fill = HOVER_BG;
    style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(2.0, TEXT_COLOR);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ACCENT);
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);

    // Widgets - Active (clicked, focused)
    style.visuals.widgets.active.bg_fill = ACTIVE_BG;
    style.visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0, Color32::WHITE);
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5, ACCENT);
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);

    // Open/closed (expandable widgets) — egui 0.31 only has `open`
    style.visuals.widgets.open.bg_fill = SURFACE;

    // Disabled alpha — egui 0.31 handles this internally via fade_out_to_color

    // Spacing
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.indent = 20.0;

    // Misc
    style.visuals.button_frame = true;
    style.visuals.collapsing_header_frame = true;
    style.visuals.striped = true;
    style.visuals.slider_trailing_fill = true;

    ctx.set_style(style);
}