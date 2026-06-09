// Design Manifest — single source of design truth for GUI compliance testing.
// When the design changes, update this file first. Then fix the implementation.

use egui::Color32;

#[allow(dead_code)]
pub(crate) struct DesignManifest {
    pub colors: ColorSpec,
    pub layout: LayoutSpec,
    pub graph: GraphSpec,
}

pub(crate) struct ColorSpec {
    pub bg_color: (u8, u8, u8),
    pub panel_bg: (u8, u8, u8),
    pub surface: (u8, u8, u8),
    pub hover_bg: (u8, u8, u8),
    pub active_bg: (u8, u8, u8),
    pub text_color: (u8, u8, u8),
    pub dim_text: (u8, u8, u8),
    pub accent: (u8, u8, u8),
    pub accent_green: (u8, u8, u8),
    pub accent_red: Option<(u8, u8, u8)>,
    pub accent_orange: (u8, u8, u8),
    pub head_color: (u8, u8, u8),
    pub grid_line: (u8, u8, u8),
    pub edge_direct: (u8, u8, u8),
    pub edge_merge: (u8, u8, u8),
    pub selection_bg: (u8, u8, u8),
    pub selection_stroke: (u8, u8, u8),
}

#[allow(dead_code)]
pub(crate) struct LayoutSpec {
    pub window_width: f32,
    pub window_height: f32,
    pub sidebar_default_width: f32,
    pub detail_default_height: f32,
    pub corner_radius: u8,
    pub window_corner_radius: u8,
    pub item_spacing: (f32, f32),
    pub button_padding: (f32, f32),
}

pub(crate) struct GraphSpec {
    pub node_radius: f32,
    pub column_gap: f32,
    pub row_gap: f32,
    pub branch_color_count: usize,
}

pub(crate) const DESIGN: DesignManifest = DesignManifest {
    colors: ColorSpec {
        // Background hierarchy (design-standards.md §Background Hierarchy)
        bg_color: (0x0d, 0x11, 0x1a),
        panel_bg: (0x15, 0x1b, 0x28),
        surface: (0x1e, 0x25, 0x36),
        hover_bg: (0x2a, 0x33, 0x4a),
        active_bg: (0x35, 0x40, 0x5a),

        // Text hierarchy (design-standards.md §Text Hierarchy)
        text_color: (0xe1, 0xe8, 0xf0),
        dim_text: (0x8b, 0x94, 0xa6),

        // Accent colors (design-standards.md §Accent Colors)
        accent: (0x58, 0xa6, 0xff),
        accent_green: (0x3f, 0xb9, 0x50),
        accent_red: Some((0xef, 0x44, 0x44)),
        accent_orange: (0xd2, 0x99, 0x22),

        // Graph-specific (design-standards.md §Graph Canvas)
        head_color: (0xff, 0xd7, 0x00),
        grid_line: (0x1c, 0x23, 0x33),
        edge_direct: (0x4a, 0x55, 0x6e),
        edge_merge: (0xd2, 0x99, 0x22),

        // Selection (design-standards.md §Interaction States)
        selection_bg: (0x1d, 0x3a, 0x5c),
        selection_stroke: (0x58, 0xa6, 0xff),
    },
    layout: LayoutSpec {
        window_width: 1200.0,
        window_height: 800.0,
        sidebar_default_width: 220.0,
        detail_default_height: 130.0,
        corner_radius: 6,
        window_corner_radius: 8,
        item_spacing: (10.0, 8.0),
        button_padding: (14.0, 8.0),
    },
    graph: GraphSpec {
        node_radius: 6.0,
        column_gap: 60.0,
        row_gap: 40.0,
        branch_color_count: 12,
    },
};

fn to_rgb(c: (u8, u8, u8)) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

// Current implementation values for things not exported as constants.
// These document what the code currently does vs what the design says.
mod impl_values {
    pub(super) const EDGE_DIRECT_IMPL: (u8, u8, u8) = (0x80, 0x80, 0xa0);
    pub(super) const EDGE_MERGE_IMPL: (u8, u8, u8) = (0xc0, 0x80, 0x40);
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::gui::style::*;
    use crate::gui::{NODE_RADIUS, COLUMN_GAP, ROW_GAP, BRANCH_COLORS};

    #[allow(dead_code)]
    fn check(actual: Color32, expected: (u8, u8, u8), name: &str) -> Result<(), String> {
        let e = to_rgb(expected);
        if actual == e {
            Ok(())
        } else {
            Err(format!(
                "[COMPLIANCE] {} = #{:02x}{:02x}{:02x}, design says #{:02x}{:02x}{:02x}",
                name, actual.r(), actual.g(), actual.b(), expected.0, expected.1, expected.2
            ))
        }
    }

    #[test]
    fn test_bg_color_complies() {
        assert_eq!((BG_COLOR.r(), BG_COLOR.g(), BG_COLOR.b()), DESIGN.colors.bg_color);
    }

    #[test]
    fn test_panel_bg_complies() {
        assert_eq!((PANEL_BG.r(), PANEL_BG.g(), PANEL_BG.b()), DESIGN.colors.panel_bg);
    }

    #[test]
    fn test_surface_complies() {
        assert_eq!((SURFACE.r(), SURFACE.g(), SURFACE.b()), DESIGN.colors.surface);
    }

    #[test]
    fn test_hover_bg_complies() {
        assert_eq!((HOVER_BG.r(), HOVER_BG.g(), HOVER_BG.b()), DESIGN.colors.hover_bg);
    }

    #[test]
    fn test_active_bg_complies() {
        assert_eq!((ACTIVE_BG.r(), ACTIVE_BG.g(), ACTIVE_BG.b()), DESIGN.colors.active_bg);
    }

    #[test]
    fn test_text_color_complies() {
        assert_eq!((TEXT_COLOR.r(), TEXT_COLOR.g(), TEXT_COLOR.b()), DESIGN.colors.text_color);
    }

    #[test]
    fn test_dim_text_complies() {
        assert_eq!((DIM_TEXT.r(), DIM_TEXT.g(), DIM_TEXT.b()), DESIGN.colors.dim_text);
    }

    #[test]
    fn test_accent_complies() {
        assert_eq!((ACCENT.r(), ACCENT.g(), ACCENT.b()), DESIGN.colors.accent);
    }

    #[test]
    fn test_accent_green_complies() {
        assert_eq!((ACCENT_GREEN.r(), ACCENT_GREEN.g(), ACCENT_GREEN.b()), DESIGN.colors.accent_green);
    }

    #[test]
    fn test_accent_orange_complies() {
        assert_eq!((ACCENT_ORANGE.r(), ACCENT_ORANGE.g(), ACCENT_ORANGE.b()), DESIGN.colors.accent_orange);
    }

    #[test]
    fn test_head_color_complies() {
        assert_eq!((HEAD_COLOR.r(), HEAD_COLOR.g(), HEAD_COLOR.b()), DESIGN.colors.head_color);
    }

    #[test]
    fn test_grid_line_complies() {
        assert_eq!((GRID_LINE.r(), GRID_LINE.g(), GRID_LINE.b()), DESIGN.colors.grid_line);
    }

    #[test]
    fn test_selection_bg_complies() {
        assert_eq!((SELECTION_BG.r(), SELECTION_BG.g(), SELECTION_BG.b()), DESIGN.colors.selection_bg);
    }

    #[test]
    fn test_selection_stroke_complies() {
        assert_eq!((SELECTION_STROKE.r(), SELECTION_STROKE.g(), SELECTION_STROKE.b()), DESIGN.colors.selection_stroke);
    }

    #[test]
    fn test_node_radius_complies() {
        assert_eq!(NODE_RADIUS, DESIGN.graph.node_radius);
    }

    #[test]
    fn test_column_gap_complies() {
        assert_eq!(COLUMN_GAP, DESIGN.graph.column_gap);
    }

    #[test]
    fn test_row_gap_complies() {
        assert_eq!(ROW_GAP, DESIGN.graph.row_gap);
    }

    #[test]
    fn test_branch_color_count_complies() {
        assert_eq!(BRANCH_COLORS.len(), DESIGN.graph.branch_color_count);
    }

    // ── Compliance report: known deviations logged as warnings ──

    #[test]
    fn test_edge_direct_report() {
        let impl_c = to_rgb(impl_values::EDGE_DIRECT_IMPL);
        let design_c = to_rgb(DESIGN.colors.edge_direct);
        if impl_c != design_c {
            eprintln!(
                "[COMPLIANCE] DEV-8: Edge::Direct (graph_widget) = #{:02x}{:02x}{:02x}, design says #{:02x}{:02x}{:02x}",
                impl_c.r(), impl_c.g(), impl_c.b(),
                DESIGN.colors.edge_direct.0, DESIGN.colors.edge_direct.1, DESIGN.colors.edge_direct.2
            );
        }
    }

    #[test]
    fn test_edge_merge_report() {
        let impl_c = to_rgb(impl_values::EDGE_MERGE_IMPL);
        let design_c = to_rgb(DESIGN.colors.edge_merge);
        if impl_c != design_c {
            eprintln!(
                "[COMPLIANCE] DEV-8: Edge::Merge (graph_widget) = #{:02x}{:02x}{:02x}, design says #{:02x}{:02x}{:02x}",
                impl_c.r(), impl_c.g(), impl_c.b(),
                DESIGN.colors.edge_merge.0, DESIGN.colors.edge_merge.1, DESIGN.colors.edge_merge.2
            );
        }
    }

    #[test]
    fn test_accent_red_report() {
        if let Some(expected) = DESIGN.colors.accent_red {
            eprintln!(
                "[COMPLIANCE] DEV-23: ACCENT_RED = commented out, design requires #{:02x}{:02x}{:02x}",
                expected.0, expected.1, expected.2
            );
        }
    }
}
