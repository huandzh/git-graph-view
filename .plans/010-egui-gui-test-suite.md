# Plan: egui GUI Test Suite

**Status:** Proposed | **Date:** 2026-06-09 | **Requires:** Phases 1–7 implemented

---

## 1. Overview

Add automated tests for the egui GUI layer (`src/gui/`). Currently the GUI has **zero tests** — only the CLI and graph engine are covered (27 tests). This plan covers three tiers of GUI testing, chosen to maximize ROI given the constraints of testing an immediate-mode GUI.

### Current State

| Module | Lines | Tests | Coverage gap |
|--------|-------|-------|--------------|
| `gui/app.rs` | 117 | 0 | No eframe::App update() testing |
| `gui/graph_widget.rs` | 161 | 0 | No shape output verification |
| `gui/repo_panel.rs` | 117 | 0 | No interaction testing |
| `gui/detail_panel.rs` | 49 | 0 | No state-boundary testing |
| `gui/mod.rs` (GraphApp) | 74 | 0 | No state transition testing |
| `gui/style.rs` | 93 | 0 | (styling — low priority) |

### Constraint

The project uses **egui 0.31**. The official `egui_kittest` harness is only available for egui 0.33+. Therefore the plan uses:

- **Tier 1** (immediate, zero deps): State transition tests on `GraphApp` struct — no egui rendering needed
- **Tier 2** (custom harness): Manual `egui::Context::default()` + `begin_frame()`/`end_frame()` to drive widget rendering in a headless context
- **Tier 3** (future): After egui upgrade → `egui_kittest` for full headless interaction testing

---

## 2. Test Tiers

```
Tier  ┌─────────────────────────────────────────────────────┐
ROI   │  Tier 1: State Transitions (no deps)                │
      │  ~80% of GUI bugs live in state, not rendering      │
      ├─────────────────────────────────────────────────────┤
      │  Tier 2: Widget Rendering (custom harness)          │
      │  ~15%: shape output, click targets, layout          │
      ├─────────────────────────────────────────────────────┤
      │  Tier 3: Full Headless E2E (egui_kittest)           │
      │  ~5%: multi-panel interaction, scroll, zoom         │
      └─────────────────────────────────────────────────────┘
```

---

## 3. Tier 1: State Transition Tests

**File:** `src/gui/mod.rs` — add `#[cfg(test)] mod tests` at end of file.

**Dependencies:** None (plain `#[test]` + std).

**Test class pattern:**
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn empty_config() -> Config {
        Config::default()
    }

    fn app_without_repos() -> GraphApp {
        GraphApp::new(&empty_config())
    }
}
```

### G1.1 — Construction

| Test | What it verifies |
|------|-----------------|
| `test_new_empty_config` | `GraphApp::new(&Config::default())` creates app with `selected_repo: None`, `selected_commit: None`, `pan_offset: Vec2::ZERO`, `scale: 1.0`, `auto_refresh: true` |
| `test_new_with_repos` | Config with 3 repos → `tracker.tracked_repos()` has 3 entries |
| `test_default_refresh_interval` | `refresh_interval_secs` matches config value (or default 30) |

### G1.2 — Repo Selection

| Test | What it verifies |
|------|-----------------|
| `test_select_repo_clears_commit` | Selecting a new repo sets `selected_commit` to `None` |
| `test_select_repo_updates_selected` | `selected_repo` matches the chosen repo path |
| `test_select_repo_twice_noop` | Selecting already-selected repo is idempotent |

### G1.3 — Pan & Zoom State

| Test | What it verifies |
|------|-----------------|
| `test_pan_offset_mutates` | Setting `pan_offset = (100, 50)` is reflected in struct |
| `test_scale_clamps` | Scale can be set to various values (0.5, 1.0, 3.0) — no panics |
| `test_pan_zoom_independent` | Changing pan_offset doesn't affect scale and vice versa |

### G1.4 — Auto-refresh Timer

| Test | What it verifies |
|------|-----------------|
| `test_auto_refresh_toggle` | `auto_refresh = false` → no refresh happens even after interval |
| `test_auto_refresh_default_on` | `auto_refresh` starts as `true` |
| `test_last_refresh_time_init` | `last_refresh_time` is set at construction (is recent) |

### G1.5 — Edge Cases

| Test | What it verifies |
|------|-----------------|
| `test_commit_selection_out_of_bounds` | Setting `selected_commit` to an index beyond available commits doesn't panic |

---

## 4. Tier 2: Widget Rendering Tests (Custom Harness)

**File:** `tests/gui_widget_test.rs` (integration test — external binary).

**Approach:** Create a helper that builds an `egui::Context::default()`, runs widget code inside a manual frame loop, and allows asserting on output shapes.

**Helper design:**
```rust
// tests/gui_widget_test.rs
use egui::Context;
use git_graph::graph::{GraphData, CommitNode, Ref, RefKind, Edge, EdgeStyle};

/// A minimal test harness that lets us render egui widgets headlessly.
struct UiHarness {
    ctx: egui::Context,
    shapes: Vec<egui::epaint::ClippedShape>,
}

impl UiHarness {
    fn new() -> Self { ... }

    /// Run a closure inside a CentralPanel, capturing the painted shapes.
    fn draw<F>(&mut self, add_contents: F)
    where F: FnOnce(&egui::Ui) { ... }

    /// Get all text from painted shapes (for text-content assertions).
    fn captured_text(&self) -> Vec<String> { ... }

    /// Get all circle positions (for node-position assertions).
    fn captured_circles(&self) -> Vec<egui::Pos2> { ... }
}
```

### G2.1 — Graph Widget Rendering

| Test | What it verifies |
|------|-----------------|
| `test_graph_widget_empty` | Empty `GraphData` → canvas shows "No commits found" text |
| `test_graph_widget_single_node` | One commit node → canvas contains a circle at expected position, plus the commit message text |
| `test_graph_widget_two_nodes_edge` | Two commits with an edge → canvas contains 2 circles + 1 line segment |
| `test_graph_widget_ref_labels` | Commit with branch ref → canvas renders branch name text |
| `test_graph_widget_head_indicator` | Commit with HEAD ref → gold ring stroke appears |
| `test_graph_widget_click_selects` | Clicking at node position → `selected_commit` is set to correct index |

### G2.2 — Repo Panel Rendering

| Test | What it verifies |
|------|-----------------|
| `test_repo_panel_empty` | No tracked repos → shows "No repos tracked yet" |
| `test_repo_panel_lists_repos` | 3 tracked repos → panel shows all 3 names |
| `test_repo_panel_select_click` | Clicking second repo → `selected_repo` switches to that path |

### G2.3 — Detail Panel Rendering

| Test | What it verifies |
|------|-----------------|
| `test_detail_panel_no_selection` | No repo selected → shows "Select a repo to begin" |
| `test_detail_panel_no_commit` | Repo selected but no commit → shows "Click a commit to see details" |
| `test_detail_panel_shows_commit` | Commit selected → shows SHA (7 chars), author, date, message |
| `test_detail_panel_shows_refs` | Commit has branches/tags → refs listed in panel |

### G2.4 — App Layout (Full Frame)

| Test | What it verifies |
|------|-----------------|
| `test_app_toolbar_title` | Toolbar shows "Git Graph View" heading |
| `test_app_toolbar_repo_name` | With repo selected → toolbar shows repo name |
| `test_app_no_repo_center` | No repo selected → center panel shows "No repository selected" |

---

## 5. Tier 3: Full Headless E2E (After egui Upgrade)

**Requires:** egui 0.33+ → `egui_kittest` in `[dev-dependencies]`.

**Dev-deps addition:**
```toml
egui-kittest = { version = "0.33", features = ["eframe"] }
```

With `egui_kittest`, we can:
- Run the full `GraphApp` as an `eframe::App` headlessly
- Simulate multi-step user flows: click repo → click commit → verify detail panel
- Assert on AccessKit tree (widget IDs, labels, roles)
- Capture and snapshot rendered shapes

### G3.1 — Full App Flows

| Test | What it verifies |
|------|-----------------|
| `test_e2e_select_repo_then_commit` | Click repo → click commit node → detail panel shows commit info |
| `test_e2e_pan_graph` | Drag on canvas → pan_offset changes |
| `test_e2e_zoom_graph` | Scroll on canvas → scale changes |
| `test_e2e_refresh_button` | Click "Refresh" → tracker.refresh_repo called for selected repo |

### G3.2 — Snapshot Testing

| Test | What it verifies |
|------|-----------------|
| `test_snapshot_graph_complex` | Renders a 3-branch 10-commit graph → compare against stored snapshot |
| `test_snapshot_repo_panel_full` | 4 repos with mixed states → snapshot for visual regression |

---

## 6. Design-Implementation Derivation Detection

This is a **separate dimension** from Tiers 1–3. Those test "does the code run correctly?" — this tests **"does the code match the design?"** It answers: if a developer changes something in `style.rs` or `graph_widget.rs`, does the GUI still conform to the wireframes and design standards?

### 6.1 The Problem

A systematic audit of the current codebase against the design docs revealed **28 derivations** (see appendix below). These include:

| Category | Count | Examples |
|----------|-------|----------|
| Bugs | 6 | Edge colors wrong, mermaid missing `merge`, hook signal path mismatch, dimming semantics inverted |
| Missing features | 10 | No config button, no status bar, no ERR badge, no AUTO tracking, no Windows hook |
| Acceptable simplications | 8 | Straight lines instead of bezier, no label background rect |
| Visual / Minor | 4 | Graph bg level wrong, repaint always runs |

The core gap: **design intent is documented in prose, but never translated into executable assertions.** There is no mechanism to detect when a code change silently deviates from the design.

### 6.2 Proposed Solution: Design Manifest + Compliance Report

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

### 6.3 The Design Manifest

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
    pub accent_red: (u8, u8, u8) = (0xef, 0x44, 0x44);     // designed but currently commented out
    pub accent_orange: (u8, u8, u8) = (0xd2, 0x99, 0x22);

    /// Graph-specific
    pub head_color: (u8, u8, u8) = (0xff, 0xd7, 0x00);
    pub grid_line: (u8, u8, u8) = (0x1c, 0x23, 0x33);
    pub edge_direct: (u8, u8, u8) = (0x4a, 0x55, 0x6e);     // DESIGN says #4a556e
    pub edge_merge: (u8, u8, u8) = (0xd2, 0x99, 0x22);       // DESIGN says #d29922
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
    pub edge_style: "straight" | "bezier" = "straight";  // bezier is ideal, straight is acceptable
    pub label_background: bool = true;                     // rounded rect behind branch/tag labels
    pub head_indicator: "gold_ring" = "gold_ring";
}

pub struct BehaviorManifest {
    pub dimming: DimmingSpec {
        scope: "merged_branches_only",   // not "all_non_head"
        factor: 0.7,
    };
    pub mermaid_merge_statements: bool = true;
    pub hook_signal_path: PathSpec = "~/.git-graph/refresh.queue";
    pub auto_refresh_default: bool = true;
    pub auto_refresh_min_interval: u64 = 30;
}
```

### 6.4 Compliance Tests

Tests that compare the implementation against the Design Manifest. Each test either **passes** (matches), **fails** (canonical assertion), or **reports** (non-blocking observation).

```rust
// tests/gui_compliance_test.rs

use git_graph::gui::style::*;
use git_graph::gui::{NODE_RADIUS, COLUMN_GAP, ROW_GAP, branch_color};
use egui::Color32;

mod manifest;
use manifest::DESIGN;  // singleton DesignManifest loaded at compile time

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
fn test_panel_bg_complies() {
    assert_eq!(
        (PANEL_BG.r(), PANEL_BG.g(), PANEL_BG.b()),
        DESIGN.colors.panel_bg
    );
}

#[test]
fn test_node_radius_complies() {
    assert_eq!(NODE_RADIUS, DESIGN.graph.node_radius);
}

#[test]
fn test_column_gap_complies() {
    assert_eq!(COLUMN_GAP, DESIGN.graph.column_gap);
}

// ── Feature Compliance Tests (reporting, not hard fail) ──

#[test]
fn test_toolbar_config_button() {
    let has_config_btn = check_toolbar_has_button("⚙ Config");
    // Report as warning, not test failure — allows planned gaps
    if !has_config_btn {
        eprintln!("[COMPLIANCE] Missing: Config button in toolbar (design requires it)");
    }
    // In strict mode, uncomment:
    // assert!(has_config_btn, "Config button should exist in toolbar");
}

#[test]
fn test_status_bar_exists() {
    let has_status_bar = check_panel_exists("status_bar");
    if !has_status_bar {
        eprintln!("[COMPLIANCE] Missing: Status bar (design requires it)");
    }
}

#[test]
fn test_mermaid_merge_statements() {
    // Generate mermaid for a known test graph, check for "merge" keyword
    let mermaid = graph_to_mermaid(&known_merge_graph(), false);
    assert!(
        mermaid.contains("merge"),
        "Mermaid output should contain merge statements: {}",
        mermaid
    );
}

// ── Bug Regression Tests (existing deviations, should flag if re-introduced) ──

#[test]
fn test_edge_colors_match_design() {
    // DEV-8 regression: code uses wrong edge colors
    let (edge_r, edge_g, edge_b) = (0x80, 0x80, 0xa0); // current code value
    let (design_r, design_g, design_b) = DESIGN.colors.edge_direct;
    if (edge_r, edge_g, edge_b) != (design_r, design_g, design_b) {
        eprintln!(
            "[COMPLIANCE] Color deviation: Edge::Direct = #{:02x}{:02x}{:02x}, design says #{:02x}{:02x}{:02x}",
            edge_r, edge_g, edge_b, design_r, design_g, design_b
        );
    }
}
```

### 6.5 Compliance Report Format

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
  ✅ SURFACE         #1e2536 matches design
  ✅ TEXT_COLOR      #e1e8f0 matches design
  ✅ DIM_TEXT        #8b94a6 matches design
  ⚠️  EDGE_DIRECT    #8080a0 ≠ design #4a556e  (DEV-8)
  ⚠️  EDGE_MERGE     #c08040 ≠ design #d29922  (DEV-8)
  ❌ ACCENT_RED      commented out, design requires #ef4444

LAYOUT ───────────────────────────────────────────────────────
  ✅ NODE_RADIUS     6.0 matches design
  ✅ COLUMN_GAP      60.0 matches design
  ✅ ROW_GAP         40.0 matches design
  ❌ Status bar      Not implemented (design requires it)
  ❌ Config button   Not in toolbar (design shows [⚙ Config])

BEHAVIOR ─────────────────────────────────────────────────────
  ⚠️  Dimming scope  Dims all non-HEAD, design says merged-only (DEV-9)
  ❌ Mermaid merge   No merge statements in output (DEV-17)
  ❌ Hook signal     Hook writes ~/.git-graph/, tracker reads .../config/git-graph/ (DEV-26)

SUMMARY ──────────────────────────────────────────────────────
  Colors:   6/8 pass, 1 warn, 1 fail
  Layout:   3/5 pass, 0 warn, 2 fail
  Behavior: 0/3 pass, 1 warn, 2 fail
  ─────────────────────────────────
  Total:    9/16 pass (56%), 2 warn, 5 fail
```

### 6.6 Phases

#### Phase D1: Design Manifest (Priority: P1, Effort: ~3h)

- [ ] Create `tests/design_manifest.rs` with the full manifest struct
- [ ] Populate from design standards (ref 08) + wireframes (plan §6) + comments
- [ ] Ensure manifest is the single source of design truth — update design docs to reference it
- [ ] No test assertions yet — just the data structure

#### Phase D2: Constant Compliance Tests (Priority: P1, Effort: ~2h)

- [ ] Create `tests/gui_compliance_test.rs`
- [ ] Add hard-assertion tests for all color constants in `style.rs`
- [ ] Add hard-assertion tests for graph layout constants (`NODE_RADIUS`, `COLUMN_GAP`, `ROW_GAP`)
- [ ] Run → discover exactly which constants deviate from design
- [ ] **Do not fix the deviations yet** — only detect and report them

#### Phase D3: Behavioral Compliance Tests (Priority: P2, Effort: ~4h)

- [ ] Add render-based compliance tests using the Tier 2 harness:
  - Test: graph background fill level
  - Test: mermaid merge statements exist
  - Test: branch labels have rect backgrounds
  - Test: node dimming only applies to merged branches
- [ ] These use `#[ignore]` for known deviations — enable one by one as bugs are fixed

#### Phase D4: Compliance Report Generator (Priority: P2, Effort: ~3h)

- [ ] Build a test that collects all compliance results into a structured report
- [ ] Output to stdout in the report format shown above
- [ ] Save baseline report to `.compliance/` directory
- [ ] Future runs diff against baseline → only NEW deviations cause failure
- [ ] Integrate as a `cargo test --test gui_compliance_report` target

### 6.7 How This Works Within ATDD + TDD

```
Design Change  ──►  Update Design Manifest
                        │
                        ▼
                Compliance Test Fails (RED)
                        │
                        ▼
                Developer fixes implementation
                        │
                        ▼
                Compliance Test Passes (GREEN)
                        │
                        ▼
                Commit: design manifest + fix
```

This inverts the typical flow: when the design changes, you update the manifest first (RED), then fix the implementation (GREEN). It's ATDD applied to design conformance.

### 6.8 Appendix: Current Derivation Audit

A manual audit of the current codebase against design docs revealed these 28 derivations. They are documented here as the **baseline** — after Phase D4, they will be tracked in `.compliance/baseline.json` instead.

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

## 7. Implementation Phases

### Phase GT1: State Transition Tests (Priority: P0, Effort: ~2h)

> **Note:** Phases GT1–GT5 focus on functional correctness. Phases D1–D4 above focus on design conformance. Both tracks can run in parallel.

- [ ] Add `#[cfg(test)] mod tests` block to `src/gui/mod.rs`
- [ ] Implement all 12 Tier 1 tests (G1.1–G1.5)
- [ ] Verify: `cargo test --lib gui::tests` shows all passing
- [ ] No new dependencies required

### Phase GT2: Widget Rendering Harness (Priority: P1, Effort: ~4h)

- [ ] Create `tests/gui_helper.rs` with `UiHarness` struct
  - Construct an `egui::Context` via `Context::default()`
  - Implement frame loop: `ctx.begin_frame()` / widget code / `ctx.end_frame()`
  - Expose methods to query shapes, text, circle positions from `ctx.tessellate()`
- [ ] Create `tests/gui_widget_test.rs` with G2.1 tests
- [ ] Verify: `cargo test --test gui_widget_test` passes
- [ ] Only uses existing egui dep (no new crate)

### Phase GT3: Full Panel Tests (Priority: P1, Effort: ~4h)

- [ ] Extend harness to mock `GraphApp` state
  - Build a `GraphApp` with populated `cached_graphs`
  - Run `repo_panel::draw()` and `detail_panel::draw()` inside the harness
- [ ] Implement G2.2 (repo panel) and G2.3 (detail panel) tests
- [ ] Implement G2.4 (full app layout) tests
- [ ] Verify: all widget tests pass

### Phase GT4: egui Upgrade + kittest (Priority: P2, Effort: ~6h)

- [ ] Upgrade egui from 0.31 → 0.33+
  - Check for API changes in `egui::Style`, `Color32`, panel APIs
  - Check for API changes in `eframe` / `egui-wgpu`
  - Ensure `cargo build` succeeds
- [ ] Add `egui-kittest = { version = "0.33", features = ["eframe"] }` to `[dev-dependencies]`
- [ ] Create `tests/gui_e2e_test.rs` using `Harness::new(app)`
- [ ] Implement Tier 3 tests (G3.1)
- [ ] If snapshot feature needed: add `egui-kittest/features = ["snapshot"]`

### Phase GT5: CI Integration (Priority: P2, Effort: ~1h)

- [ ] Verify all GUI tests run in existing `cargo test` workflow
- [ ] Add `cargo test --test gui_widget_test --test gui_e2e_test` if needed
- [ ] Ensure `cargo test` still runs within reasonable time (~30s)

---

## 8. Success Criteria

```
cargo test --lib gui::mod::tests          → 12+ state transition tests (green)
cargo test --test gui_widget_test         → 10+ widget rendering tests (green)
cargo test --test gui_e2e_test            → 5+ headless E2E tests (green) (Phase GT4)
cargo test --test gui_compliance_test     → 30+ compliance assertions (generates report)
cargo test --test gui_compliance_report   → structured diff: 0 NEW deviations from baseline
```

Total GUI test count target: **50+** (matching state + widget + compliance).

---

## 9. Test File Map

```
src/gui/mod.rs
  └── #[cfg(test)] mod tests
       ├── test_new_empty_config
       ├── test_new_with_repos
       ├── test_default_refresh_interval
       ├── test_select_repo_clears_commit
       ├── test_select_repo_updates_selected
       ├── test_select_repo_twice_noop
       ├── test_pan_offset_mutates
       ├── test_scale_clamps
       ├── test_pan_zoom_independent
       ├── test_auto_refresh_toggle
       ├── test_auto_refresh_default_on
       ├── test_last_refresh_time_init
       └── test_commit_selection_out_of_bounds

tests/gui_widget_test.rs
  ├── test_graph_widget_empty
  ├── test_graph_widget_single_node
  ├── test_graph_widget_two_nodes_edge
  ├── test_graph_widget_ref_labels
  ├── test_graph_widget_head_indicator
  ├── test_graph_widget_click_selects
  ├── test_repo_panel_empty
  ├── test_repo_panel_lists_repos
  ├── test_repo_panel_select_click
  ├── test_detail_panel_no_selection
  ├── test_detail_panel_no_commit
  ├── test_detail_panel_shows_commit
  ├── test_detail_panel_shows_refs
  ├── test_app_toolbar_title
  ├── test_app_toolbar_repo_name
  └── test_app_no_repo_center

tests/gui_e2e_test.rs            (Phase GT4)
  ├── test_e2e_select_repo_then_commit
  ├── test_e2e_pan_graph
  ├── test_e2e_zoom_graph
  ├── test_e2e_refresh_button
  └── test_snapshot_graph_complex

tests/design_manifest.rs         (Phase D1, shared)
  └── DesignManifest struct + singleton

tests/gui_compliance_test.rs     (Phases D2-D3)
  ├── test_bg_color_complies
  ├── test_panel_bg_complies
  ├── test_surface_complies
  ├── test_text_color_complies
  ├── test_dim_text_complies
  ├── test_accent_colors_comply
  ├── test_edge_colors_comply
  ├── test_head_color_complies
  ├── test_node_radius_complies
  ├── test_column_gap_complies
  ├── test_row_gap_complies
  ├── test_branch_color_count
  ├── test_toolbar_config_button    (reporting)
  ├── test_status_bar_exists         (reporting)
  ├── test_mermaid_merge_statements
  ├── test_graph_bg_level
  ├── test_dimming_scope
  ├── test_hook_signal_path
  └── test_label_rect_background
```

---

## 10. Risk Assessment

| Risk | Likelihood | Impact | Mitigation |
|------|-----------|--------|------------|
| `egui::Context::default()` + manual frame loop API differs in 0.31 | Medium | High | Prototype harness in 1h; fall back to Tier 1 only |
| Shape output format changes in egui patches | Low | Medium | Only test abstract properties (text content, count) not pixel positions |
| Click simulation requires accesskit in 0.31 | Medium | Medium | Tier 2 tests only assert on shape output, not interaction. Interaction tests deferred to Tier 3 |
| egui 0.31→0.33 upgrade breaks widgets | Low | High | Pin egui upgrade as separate PR, test unaffected modules first |
| Design manifest drifts from actual design docs | Medium | Medium | Manifest === design spec; update both together. CI should fail if manifest is out of sync with design standards file |
| Compliance report noise (too many known deviations) | High | Medium | Baseline system: only *new* deviations fail. Known deviations generate warnings only |
| Developers ignore compliance warnings | Medium | High | Make compliance report visible in CI artifacts; gate merges on "no new deviations" |

---

## 11. References

- [egui GUI testing report](../refs/09-egui-gui-testing-report.md) — strategy analysis
- [Development methodology report](../refs/05-dev-methodology-report.md) — ATDD + TDD fusion
- [Test framework report](../refs/06-test-framework-report.md) — rstest + #[test] recommendation
- [egui 0.31 changelog](https://github.com/emilk/egui/blob/master/CHANGELOG.md) — API reference
- [egui_kittest docs](https://docs.rs/egui_kittest/) — official testing harness (for Phase GT4)
- [Design standards](../refs/08-design-standards.md) — color system, spacing, typography, graph canvas params
- [Wireframe design](../refs/../001-rust-git-graph-app.md#6-gui-wireframes-text) — ASCII mockup with panel layout
- [CLAUDE.md](../../CLAUDE.md) — project conventions for dead_code, cargo check
- [Design-implementation deviation audit](../../.plans/010-egui-gui-test-suite.md#68-appendix-current-derivation-audit) — 28 known derivations as baseline
