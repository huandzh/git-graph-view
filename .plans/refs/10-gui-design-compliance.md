# GUI Design Compliance Framework

**Date:** 2026-06-09 | **Status:** Active | **Parent Plan:** [001-rust-git-graph-app.md](../001-rust-git-graph-app.md) §12 (Development Methodology)

---

This report defines a **Design Compliance Framework** — a systematic way to detect when GUI code silently deviates from design intent. It was extracted from the [egui GUI Test Suite](../iter/egui-gui-test-suite/plan.md) iteration plan, where the deviation audit originated.

---

## The Problem

A systematic audit of the current codebase against the design docs revealed **28 derivations** (see appendix below). These include:

| Category | Count | Examples |
|----------|-------|----------|
| Bugs | 6 | Edge colors wrong, mermaid missing `merge`, hook signal path mismatch, dimming semantics inverted |
| Missing features | 10 | No config button, no status bar, no ERR badge, no AUTO tracking, no Windows hook |
| Acceptable simplications | 8 | Straight lines instead of bezier, no label background rect |
| Visual / Minor | 4 | Graph bg level wrong, repaint always runs |

The core gap: **design intent is documented in prose, but never translated into executable assertions.** There is no mechanism to detect when a code change silently deviates from the design.

---

## Proposed Solution: Design Manifest + Compliance Report

The approach has three layers — **capture**, **assert**, **report**:

```
┌─────────────────────────────────────────────────────────────┐
│                     Design Manifest                          │
│  A structured Rust module encoding every design requirement  │
│  — colors, layout, panels, widget IDs, constants, behaviors  │
└─────────────────────┬───────────────────────────────────────┘
                      │ reads at compile time
┌─────────────────────▼───────────────────────────────────────┐
│                  Compliance Tests                             │
│  Assert that implementation constants, functions, and        │
│  runtime output match the design manifest                    │
│                                                              │
│  ┌──────────────────┐  ┌────────────────────────────────┐   │
│  │ Constant Checks  │  │  Behavioral Checks              │   │
│  │ BG_COLOR == spec │  │  Graph bg == window level       │   │
│  │ PANEL_BG == spec │  │  ScrollArea present in sidebar  │   │
│  │ NODE_RADIUS=6    │  │  Labels have rect background    │   │
│  │ COLUMN_GAP = 60  │  │  Mermaid outputs merge stmts    │   │
│  └──────────────────┘  └────────────────────────────────┘   │
└─────────────────────┬───────────────────────────────────────┘
                      │ outputs
┌─────────────────────▼───────────────────────────────────────┐
│                  Compliance Report                            │
│  A human-readable diff: what passes, what fails, what's      │
│  missing. Can be version-controlled as a baseline.           │
└─────────────────────────────────────────────────────────────┘
```

### The Design Manifest

A Rust module at `tests/design_manifest.rs` that formally encodes the design:

```rust
// tests/design_manifest.rs
// Single source of design truth — edit this when the design changes.

pub struct DesignManifest {
    pub colors: ColorManifest,
    pub layout: LayoutManifest,
    pub panels: PanelManifest,
    pub graph: GraphManifest,
    pub behavior: BehaviorManifest,
}

pub struct ColorManifest {
    /// Background hierarchy
    pub bg_color: (u8, u8, u8) = (0x0d, 0x11, 0x1a);
    pub panel_bg: (u8, u8, u8) = (0x15, 0x1b, 0x28);
    pub surface: (u8, u8, u8) = (0x1e, 0x25, 0x36);

    /// Text hierarchy
    pub text_color: (u8, u8, u8) = (0xe1, 0xe8, 0xf0);
    pub dim_text: (u8, u8, u8) = (0x8b, 0x94, 0xa6);

    /// Accent colors
    pub accent: (u8, u8, u8) = (0x58, 0xa6, 0xff);
    pub accent_green: (u8, u8, u8) = (0x3f, 0xb9, 0x50);
    pub accent_red: (u8, u8, u8) = (0xef, 0x44, 0x44);
    pub accent_orange: (u8, u8, u8) = (0xd2, 0x99, 0x22);

    /// Graph-specific
    pub head_color: (u8, u8, u8) = (0xff, 0xd7, 0x00);
    pub grid_line: (u8, u8, u8) = (0x1c, 0x23, 0x33);
    pub edge_direct: (u8, u8, u8) = (0x4a, 0x55, 0x6e);
    pub edge_merge: (u8, u8, u8) = (0xd2, 0x99, 0x22);
}

pub struct LayoutManifest {
    pub window_width: f32 = 1200.0;
    pub window_height: f32 = 800.0;
    pub sidebar_width: f32 = 220.0;
    pub detail_panel_height: f32 = 130.0;
    pub corner_radius: u8 = 6;
    pub item_spacing: (f32, f32) = (10.0, 8.0);
    pub button_padding: (f32, f32) = (14.0, 8.0);
}

pub struct PanelManifest {
    pub toolbar: PanelSpec { heading: "Git Graph View", has_config: true, has_refresh: true };
    pub sidebar: PanelSpec { heading: "Repositories", has_add_button: true, has_scroll: true };
    pub detail: PanelSpec { has_diff_button: true };
    pub status_bar: PanelSpec { exists: true, shows: ["last_refresh", "repo_count", "auto_toggle"] };
}

pub struct GraphManifest {
    pub node_radius: f32 = 6.0;
    pub column_gap: f32 = 60.0;
    pub row_gap: f32 = 40.0;
    pub branch_colors: [&str; 12] = [teal, red, yellow, ...];
    pub edge_style: "straight" | "bezier" = "straight";
    pub label_background: bool = true;
    pub head_indicator: "gold_ring" = "gold_ring";
}

pub struct BehaviorManifest {
    pub dimming: DimmingSpec {
        scope: "merged_branches_only",
        factor: 0.7,
    };
    pub mermaid_merge_statements: bool = true;
    pub hook_signal_path: PathSpec = "~/.git-graph/refresh.queue";
    pub auto_refresh_default: bool = true;
    pub auto_refresh_min_interval: u64 = 30;
}
```

### Compliance Tests

Tests that compare the implementation against the Design Manifest. Each test either **passes** (matches), **fails** (canonical assertion), or **reports** (non-blocking observation).

```rust
// tests/gui_compliance_test.rs

use git_graph::gui::style::*;
use git_graph::gui::{NODE_RADIUS, COLUMN_GAP, ROW_GAP, branch_color};
use egui::Color32;

mod manifest;
use manifest::DESIGN;

// ── Constant Compliance Tests (hard assertions) ──

#[test]
fn test_bg_color_complies() {
    assert_eq!(
        (BG_COLOR.r(), BG_COLOR.g(), BG_COLOR.b()),
        DESIGN.colors.bg_color,
        "BG_COLOR should match design spec"
    );
}

#[test]
fn test_label_background_complies() {
    let has_bg = check_label_rect_background();
    if !has_bg {
        eprintln!("[COMPLIANCE] Missing: Branch labels should have rounded-rect background");
    }
}
```

### Compliance Report Format

When compliance tests run, they produce a structured report:

```
╔══════════════════════════════════════════════════════════════╗
║         GUI DESIGN COMPLIANCE REPORT                        ║
║         git-graph-view v0.1.0                                ║
║         2026-06-09                                           ║
╚══════════════════════════════════════════════════════════════╝

COLORS ────────────────────────────────────────────────────────
  ✅ BG_COLOR        #0d111a matches design
  ✅ PANEL_BG        #151b28 matches design
  ❌ ACCENT_RED      commented out, design requires #ef4444

LAYOUT ───────────────────────────────────────────────────────
  ✅ NODE_RADIUS     6.0 matches design
  ❌ Status bar      Not implemented (design requires it)

SUMMARY ──────────────────────────────────────────────────────
  Colors:   6/8 pass, 1 fail
  Layout:   3/5 pass, 2 fail
  ─────────────────────────────────
  Total:    9/16 pass (56%), 5 fail
```

---

## How This Works Within ATDD + TDD

```
Design Change  ──►  Update Design Manifest
                        │
                        ▼
                Compliance Test Fails (RED)
                        │
                        ▼
                Fix implementation
                        │
                        ▼
                Compliance Test Passes (GREEN)
                        │
                        ▼
                Commit: design manifest + fix
```

This is ATDD applied to design conformance: the Design Manifest is the acceptance test for the design, written before the implementation is fixed.

---

## Appendix: Current Derivation Audit

A manual audit of the current codebase against design docs revealed these 28 derivations:

| ID | File(s) | Description | Severity |
|----|---------|-------------|----------|
| DEV-1 | `app.rs` | `[⚙ Config]` button missing from toolbar | Missing |
| DEV-2 | `app.rs` | `[Refresh ▼]` is plain button, no dropdown | Missing |
| DEV-3 | `app.rs` | No status bar (design shows last-refresh/repo-count/auto) | Missing |
| DEV-4 | `detail_panel.rs` | `[Show Diff ▶]` button not implemented (deferred Phase 8) | Planned |
| DEV-5 | `app.rs` | Window title hardcoded "Git Graph View", no repo name | Acceptable |
| DEV-6 | `graph_widget.rs` | Straight lines instead of bezier curves | Acceptable |
| DEV-7 | `graph_widget.rs` | Branch labels have no rounded-rect background | Missing |
| DEV-8 | `graph_widget.rs` | Edge colors: code `#8080a0`/`#c08040` ≠ design `#4a556e`/`#d29922` | **Bug** |
| DEV-9 | `graph_widget.rs` | Dims all non-HEAD branches (0.7x), not just merged ones | **Bug** |
| DEV-10 | `style.rs`/`app.rs` | Graph bg is `#151b28` (panel level), not `#0d111a` (window level) | Visual |
| DEV-11 | `gui/mod.rs` | No color→branch HashMap (hash-based is deterministic enough) | Acceptable |
| DEV-12 | `graph_widget.rs` | Branch labels 10px mono, design says 12px | Acceptable |
| DEV-13 | `repo_panel.rs` | Only `OK`/`...` badges; missing `AUTO`/`NEW`/`ERR` | Missing |
| DEV-14 | `repo_panel.rs` | No "NEW commits" detection | Missing |
| DEV-15 | `repo_panel.rs` | Repo errors don't set sidebar badge to `ERR` | Missing |
| DEV-16 | `repo_panel.rs` | Tracking mode always hardcoded `"MAN"`, no `AUTO` | Missing |
| DEV-17 | `graph/engine.rs` | Mermaid output has no `merge` statements | **Bug** |
| DEV-18 | `main.rs` | `--output <file>` parameter accepted but ignored | **Bug** |
| DEV-19 | `main.rs` | `report status --format json` dumps raw nodes, not status | **Bug** |
| DEV-20 | `main.rs` | `report status --format mermaid` same as `report graph` | Acceptable |
| DEV-21 | Directory | `src/app.rs` lives inside `gui/`, not at root | Acceptable |
| DEV-22 | Directory | `gui/diff_panel.rs` listed but doesn't exist | Acceptable |
| DEV-23 | `style.rs` | `ACCENT_RED` commented out despite design requiring it | Acceptable |
| DEV-24 | `style.rs` | `WEAK_TEXT` commented out | Acceptable |
| DEV-25 | `hooks.rs` | Only Unix hook script, no Windows PowerShell variant | Missing |
| DEV-26 | `hooks.rs`/`tracker.rs` | Hook writes `~/.git-graph/`, tracker reads `~/.config/git-graph/` | **Bug** |
| DEV-27 | `app.rs` | `request_repaint_after(250)` runs unconditionally even without auto-refresh | Minor |
| DEV-28 | `repo_panel.rs` | No explicit `ScrollArea` wrapper | Acceptable |

---
