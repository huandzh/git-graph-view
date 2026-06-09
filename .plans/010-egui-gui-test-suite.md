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

## 6. Implementation Phases

### Phase GT1: State Transition Tests (Priority: P0, Effort: ~2h)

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

## 7. Success Criteria

```
cargo test --lib gui::mod::tests   → 12+ state transition tests (green)
cargo test --test gui_widget_test  → 10+ widget rendering tests (green)
cargo test --test gui_e2e_test     → 5+ headless E2E tests (green) (Phase GT4)
```

Total GUI test count target: **27+** (matching the current non-GUI test count).

---

## 8. Test File Map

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
```

---

## 9. Risk Assessment

| Risk | Likelihood | Impact | Mitigation |
|------|-----------|--------|------------|
| `egui::Context::default()` + manual frame loop API differs in 0.31 | Medium | High | Prototype harness in 1h; fall back to Tier 1 only |
| Shape output format changes in egui patches | Low | Medium | Only test abstract properties (text content, count) not pixel positions |
| Click simulation requires accesskit in 0.31 | Medium | Medium | Tier 2 tests only assert on shape output, not interaction. Interaction tests deferred to Tier 3 |
| egui 0.31→0.33 upgrade breaks widgets | Low | High | Pin egui upgrade as separate PR, test unaffected modules first |

---

## 10. References

- [egui GUI testing report](../refs/09-egui-gui-testing-report.md) — strategy analysis
- [Development methodology report](../refs/05-dev-methodology-report.md) — ATDD + TDD fusion
- [Test framework report](../refs/06-test-framework-report.md) — rstest + #[test] recommendation
- [egui 0.31 changelog](https://github.com/emilk/egui/blob/master/CHANGELOG.md) — API reference
- [egui_kittest docs](https://docs.rs/egui_kittest/) — official testing harness (for Phase GT4)
