# egui GUI Testing Strategies

**Date:** 2026-06-09 | **For:** git-graph-view plan §12

---

## 1. The Challenge

egui is an **immediate-mode GUI** framework — there is no retained widget tree, no DOM, no HTML. Every frame re-runs all drawing code. This makes traditional web E2E testing (Playwright, Selenium, Cypress) completely inapplicable. There is no CSS selector to query, no URL to navigate, no browser runtime.

Instead, testing an egui application requires strategies appropriate for immediate-mode native GUIs.

---

## 2. Testing Strategies (by layer)

### 2.1 State Transition Testing (highest ROI)

The `GraphApp` struct (`src/gui/mod.rs:13`) is a plain Rust struct — no egui dependency required to construct or mutate it.

```rust
#[test]
fn test_graph_app_select_repo() {
    let config = Config::default();
    let mut app = GraphApp::new(&config);
    assert!(app.selected_repo.is_none());

    app.selected_repo = Some(PathBuf::from("/test/repo"));
    assert_eq!(app.selected_repo.unwrap(), PathBuf::from("/test/repo"));
}

#[test]
fn test_graph_app_pan_zoom_state() {
    let mut app = GraphApp::new(&Config::default());
    assert_eq!(app.pan_offset, Vec2::ZERO);
    assert_eq!(app.scale, 1.0);

    app.pan_offset = Vec2::new(100.0, 50.0);
    app.scale = 2.0;
    assert_eq!(app.pan_offset.x, 100.0);
    assert_eq!(app.scale, 2.0);
}
```

**This covers >80% of GUI logic** (selection, pan, zoom, repo switching, auto-refresh timers) without ever rendering a frame. No egui dependency needed in the test file.

### 2.2 egui_kittest (Headless Widget Testing)

[`egui_kittest`](https://crates.io/crates/egui_kittest) is the official egui testing harness. It renders an egui app headlessly (no window, no GPU) and allows:

- Simulating clicks, drags, scrolls
- Querying widget IDs by label
- Asserting on UI state after interactions
- Capturing `egui::Shape` output for snapshot testing

```rust
use egui_kittest::{Harness, builder::HarnessBuilder};

#[test]
fn test_graph_widget_click_selects_commit() {
    let app = GraphApp::new(&test_config());
    let mut harness = HarnessBuilder::new()
        .with_size([1200.0, 800.0])
        .build(app);

    // Click on the first commit node in the graph
    harness.click_at(egui::pos2(100.0, 100.0));
    harness.run();

    // Assert selection changed
    let app = harness.app();
    assert!(app.selected_commit.is_some());
}
```

**Limitations:**
- Cannot test GPU-accelerated rendering (WGPU pipeline)
- Shape output is abstract (positions, colors, text) — not pixel-perfect
- `egui_kittest` is relatively new; API may shift

### 2.3 Snapshot Testing (insta + egui shapes)

Combine `insta` (snapshot testing) with raw `egui::Shape` output captured from the painter:

```rust
#[test]
fn test_graph_widget_snapshot() {
    let graph = test_graph_data();  // A known GraphData
    let mut ui = egui::Ui::new(...);
    let mut selected = None;
    let mut pan = Vec2::ZERO;
    let mut scale = 1.0;

    graph_widget::draw(&mut ui, &graph, &mut selected, &mut pan, &mut scale);

    let shapes = ui.ctx().memory(|m| m.shapes.clone());
    insta::assert_debug_snapshot!("graph_widget_basic", &shapes);
}
```

**Pros:** Catches visual regressions in the abstract shape graph.
**Cons:** Fragile — any spacing/color change invalidates snapshots.

### 2.4 Headless Rendering with `egui::Context`

egui can render to an offscreen buffer without a native window:

```rust
let ctx = egui::Context::default();
ctx.run(egui::RawInput::default(), |ctx| {
    egui::CentralPanel::default().show(ctx, |ui| {
        graph_widget::draw(ui, &graph, ...);
    });
});
// Assert on ctx memory, output commands, etc.
```

This is what `egui_kittest` wraps internally. Using it directly gives more control.

### 2.5 Integration Testing via CLI (Already Done)

The existing ATDD tests (`tests/cli_acceptance.rs`) test the **full binary** end-to-end via `cargo test`. They create real git repos, run CLI commands, and verify stdout/exit codes. This covers:

- `report graph --format ascii` — is the ASCII output correct?
- `report graph --format mermaid` — is the mermaid output valid?
- `branch status` — does the CLI report correct branch health?

These are the closest analogue to "E2E tests" in this project, and they already exist (20 ATDD tests).

### 2.6 Manual / Visual Testing

For pixel-level visual verification (colors, spacing, layout), there is currently no automated solution. The recommended approach is:

1. Run the app against a known test repo
2. Visually inspect the graph rendering
3. Capture screenshots as reference (not automated)

This is the current gap that snapshot testing could partially fill.

---

## 3. Comparison: Web E2E vs egui Testing

| Aspect | Web E2E (Playwright) | egui Testing |
|--------|---------------------|--------------|
| Rendering engine | Browser (real pixels) | Headless shapes or GPU |
| Element query | CSS selectors, XPath | Widget IDs, label text (egui_kittest) |
| Interaction simulation | click, fill, navigate | click_at, drag_by (egui_kittest) |
| Assertions | DOM state, screenshot diff | Rust struct state, shape snapshots |
| Test speed | Slow (browser launch) | Fast (no GPU, no window) |
| CI setup | Requires browser binary | Pure Rust, `cargo test` only |
| Maturity | Very mature | Early (egui_kittest 0.1.x) |

---

## 4. Recommended Approach for This Project

| Layer | Strategy | Tool | Priority |
|-------|----------|------|----------|
| **GUI state logic** (~80%) | State transition tests on `GraphApp` | `#[test]` (std) | **High** — zero dependencies, highest ROI |
| **Widget rendering** (~15%) | Headless widget tests with shape assertions | `egui_kittest` | Medium — adds dependency, moderate ROI |
| **Visual regression** (~5%) | Snapshot tests on egui shapes | `insta` + `egui_kittest` | Low — fragile, early-stage tools |
| **E2E (binary level)** | CLI integration tests (existing) | `#[test]` + `tempfile` | **Already in place** — 20 ATDD tests |

### Implementation Plan

1. **Now**: Write state transition tests for `GraphApp` (no new dependencies)
2. **After**: Add `egui_kittest` to `[dev-dependencies]` and write widget-level tests
3. **Future**: Add `insta` for snapshot tests once rendering is stable

### Dev-Dependencies Impact

```toml
[dev-dependencies]
egui-kittest = "0.31"   # When ready for widget testing
insta = "1"             # When ready for snapshot testing
```

---

## 5. References

- [egui_kittest crate](https://crates.io/crates/egui_kittest) — official egui testing harness
- [egui unit test example](https://github.com/emilk/egui/blob/master/examples/hello_world/src/main.rs) — egui's own testing patterns
- [insta snapshot testing](https://crates.io/crates/insta) — Rust snapshot testing framework
- [Development methodology report](05-dev-methodology-report.md) — ATDD + TDD fusion approach
- [Test framework report](06-test-framework-report.md) — rstest + plain #[test] recommendation
