use egui::{Ui, Pos2, Color32, Stroke, Vec2};
use crate::graph::{GraphData, EdgeStyle};
use crate::gui::{node_pos, branch_color, NODE_RADIUS, COLUMN_GAP, ROW_GAP, HEAD_COLOR, DIM_TEXT, GRID_LINE, ACCENT};

pub fn draw(ui: &mut Ui, graph: &GraphData, selected_idx: &mut Option<usize>, pan: &mut Vec2, scale: &mut f32) {
    let (response, painter) = ui.allocate_painter(
        egui::Vec2::new(ui.available_width(), ui.available_height()),
        egui::Sense::click_and_drag(),
    );

    let current_scale = *scale;
    let current_pan = *pan;

    let to_screen = |p: Pos2| -> Pos2 {
        egui::pos2(
            p.x * current_scale + response.rect.left() + current_pan.x,
            p.y * current_scale + response.rect.top() + current_pan.y,
        )
    };

    if response.dragged_by(egui::PointerButton::Primary) {
        *pan += response.drag_delta();
    }

    let scroll_delta = ui.input(|i| i.raw_scroll_delta);
    if scroll_delta.y != 0.0 {
        let factor: f32 = (1.0 + scroll_delta.y * 0.01).clamp(0.1, 5.0);
        *scale *= factor;
    }

    if graph.nodes.is_empty() {
        painter.text(
            response.rect.center(),
            egui::Align2::CENTER_CENTER,
            "No commits found",
            egui::FontId::proportional(18.0),
            DIM_TEXT,
        );
        return;
    }

    // Draw subtle grid
    for i in 0..graph.column_count() {
        let x = 50.0 + i as f32 * COLUMN_GAP;
        let p1 = to_screen(egui::pos2(x, 0.0));
        let p2 = to_screen(egui::pos2(x, graph.nodes.len() as f32 * ROW_GAP));
        painter.line_segment([p1, p2], Stroke::new(1.0, GRID_LINE));
    }

    // Draw edges
    for edge in &graph.edges {
        if edge.from >= graph.nodes.len() || edge.to >= graph.nodes.len() {
            continue;
        }
        let from_pos = node_pos(&graph.nodes[edge.from], edge.from);
        let to_pos = node_pos(&graph.nodes[edge.to], edge.to);

        let p1 = to_screen(from_pos);
        let p2 = to_screen(to_pos);

        let color = match edge.style {
            EdgeStyle::Direct => Color32::from_rgb(0x80, 0x80, 0xa0),
            EdgeStyle::Merge => Color32::from_rgb(0xc0, 0x80, 0x40),
            EdgeStyle::Branch => Color32::from_rgb(0x60, 0xa0, 0x60),
        };

        painter.line_segment([p1, p2], Stroke::new(2.0, color));
    }

    // Determine which branch each commit belongs to
    let mut commit_branch: Vec<Option<String>> = vec![None; graph.nodes.len()];
    let mut current_branch: Option<String> = None;
    for (idx, node) in graph.nodes.iter().enumerate() {
        // If this commit has a branch ref, update current branch
        if let Some(br) = node.refs.iter().find(|r| matches!(r.kind, crate::graph::RefKind::Branch)) {
            current_branch = Some(br.name.clone());
        }
        commit_branch[idx] = current_branch.clone();
    }

    for (idx, node) in graph.nodes.iter().enumerate() {
        let pos = node_pos(node, idx);
        let screen_pos = to_screen(pos);

        // Color by branch name, fallback to HEAD or default
        let node_color = if let Some(ref br) = commit_branch[idx] {
            if graph.head.as_ref().map_or(false, |h| h.name == *br) {
                HEAD_COLOR
            } else {
                branch_color(br)
            }
        } else if let Some(head) = &graph.head {
            if node.refs.iter().any(|r| r.name == head.name) {
                HEAD_COLOR
            } else {
                branch_color(&node.hash[..7.min(node.hash.len())])
            }
        } else {
            branch_color(&node.hash[..7.min(node.hash.len())])
        };

        // Dim merged branches
        let is_head_branch = graph.head.as_ref().map_or(false, |h| {
            commit_branch[idx].as_ref().map_or(false, |b| *b == h.name)
        });
        let final_color = if is_head_branch {
            node_color
        } else {
            // Slightly dim non-HEAD branch commits
            Color32::from_rgb(
                (node_color.r() as f32 * 0.7) as u8,
                (node_color.g() as f32 * 0.7) as u8,
                (node_color.b() as f32 * 0.7) as u8,
            )
        };

        let is_selected = selected_idx.as_ref() == Some(&idx);
        if is_selected {
            painter.circle_stroke(screen_pos, NODE_RADIUS + 4.0, Stroke::new(2.0, ACCENT));
        }

        painter.circle_filled(screen_pos, NODE_RADIUS, final_color);

        // Enhanced HEAD indicator: larger gold ring + label
        if graph.head.as_ref().map_or(false, |h| node.refs.iter().any(|r| r.name == h.name)) {
            painter.circle_stroke(screen_pos, NODE_RADIUS + 6.0, Stroke::new(2.0, HEAD_COLOR));
        }

        let mut label_y = screen_pos.y - NODE_RADIUS - 14.0;
        for r in &node.refs {
            let label = match r.kind {
                crate::graph::RefKind::Head => format!("HEAD \u{2192} {}", r.name),
                crate::graph::RefKind::Branch => r.name.clone(),
                crate::graph::RefKind::Tag => format!("\u{1F3F7} {}", r.name),
            };

            let label_color = match r.kind {
                crate::graph::RefKind::Head => HEAD_COLOR,
                crate::graph::RefKind::Branch => branch_color(&r.name),
                crate::graph::RefKind::Tag => Color32::from_rgb(0xa0, 0xa0, 0xc0),
            };

            let label_pos = egui::pos2(screen_pos.x, label_y);
            painter.text(
                label_pos,
                egui::Align2::CENTER_CENTER,
                &label,
                egui::FontId::monospace(10.0),
                label_color,
            );
            label_y -= 14.0;
        }

        let click_rect = egui::Rect::from_center_size(screen_pos, egui::vec2(20.0, 20.0));
        if let Some(mouse_pos) = response.interact_pointer_pos() {
            if response.clicked() && click_rect.contains(mouse_pos) {
                *selected_idx = Some(idx);
            }
        }
    }
}