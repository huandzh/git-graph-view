# Tech Investigation: egui (Rust GUI Framework)

**Date:** 2026-06-08 | **For:** git-graph-view plan §2

---

## Overview

egui (pronounced "e-gooey") is an **immediate-mode GUI library** for Rust, created by Emil Ernerfeldt (emilk). Unlike retained-mode frameworks (Tauri, Slint, Iced), egui redraws every frame from scratch based on current application state. This makes state management trivially simple — no widget tree to diff, no message-passing ceremony.

---

## Evaluation Against Alternatives

| Criteria               | egui                         | Tauri (webview)              | Iced (Elm-arch)              | Slint (declarative)          |
| ---------------------- | ---------------------------- | ---------------------------- | ---------------------------- | ---------------------------- |
| **Compile time**        | Fast (seconds)               | Fast (Rust only)              | Moderate                     | Slow (DSL codegen)           |
| **Binary size**         | ~5 MB                        | ~10-30 MB (bundles webview)   | ~3-5 MB                      | ~5-10 MB                     |
| **Native look**         | Custom (themeable)            | System webview                | System-native via platform    | Custom (own widgets)          |
| **Custom canvas**       | ✅ Native `Shape` + `paint()` | ✅ Canvas via JS interop      | ✅ Custom widget paint        | ✅ Custom rendering           |
| **Hot reload**          | ✅ Built-in                   | ❌ Relies on bundler          | ❌                           | ❌                           |
| **WASM target**         | ✅ Same codebase              | ❌ (not primary)              | ✅                           | ✅                           |
| **GPU acceleration**    | ✅ egui_wgpu / egui_glow      | ✅ Via browser engine         | ✅ Via wgpu                   | ✅ Via femtovg/skia           |
| **Aesthetic quality**   | Functional by default         | Native OS chrome              | Native-ish                    | Polished (commercial)        |
| **Ecosystem maturity**  | Very mature (29k★, v0.31)    | Mature (100k★, v2)           | Growing                       | Growing (commercial backer)  |

---

## Aesthetic Assessment

**Default look:** egui's default style is functional — flat colors, minimal gradients, sharp corners. It looks like a developer tool, not a polished consumer app.

**Customization surface:**
- `egui::Style` — full control over `Visuals` (colors, rounding, shadows), `Spacing` (margins, padding), `Interaction` (hover/click behavior)
- `egui::Context::set_style()` — apply globally
- `egui_theme` crate — programmatic palette generation
- `egui_elegance` crate — polished design system (rounded buttons, pill badges, cards)
- Custom fonts (including icon fonts via `egui::FontDefinitions`)

**For this project:** Since the graph visualization is drawn entirely as custom `Shape` primitives (circles, lines, text) on a canvas, the framework's default widget aesthetics **don't constrain the graph appearance**. The graph's look depends on our layout and coloring logic, not on egui's button styling. We only need egui for: window chrome, toolbar buttons, list panels, and text display — all areas where egui's theming is more than adequate.

**Verdict:** ✅ Aesthetic capability is sufficient for a developer tool / graph visualization app. If a more polished look is desired later, `egui_elegance` or custom theming can be applied with minimal effort.

---

## Key Strengths for This Project

1. **Immediate mode** — No widget tree management → graph state is just `struct GraphData` passed to the paint function
2. **Custom `paint()` API** — `egui::Shape` primitives (circles, lines, polygons, text) map directly to graph rendering
3. **egui_wgpu** — Hardware-accelerated canvas via WGPU, handles 1000+ drawn primitives smoothly
4. **eframe** — Native windowing + WASM target in one framework, no webview dependency
5. **Fast compile times** — 10-15s incremental rebuilds vs 30-60s for Tauri/Slint
6. **Single binary** — No dynamic linking, no system dependencies

---

## Risks

- **Large graph rendering:** 10,000+ commits may cause frame drops → mitigate with viewport culling (only paint visible commits) and batching
- **Text rendering:** egui's font rasterizer is CPU-based; many labels could slow down → cache label positions, use shorter SHAs in graph
- **No built-in graph widget:** Entire graph widget is custom code → no dependency risk, but more initial work

---

## Conclusion

egui is **the right choice** for this project. The graph visualization is a custom canvas rendering, which egui handles well via its `Shape` API. The tradeoffs (functional default aesthetics, CPU text rendering) are acceptable and have clear mitigations. Immediate-mode simplifies the architecture significantly vs retained-mode alternatives.

**References:**
- egui repo: https://github.com/emilk/egui
- egui docs: https://docs.rs/egui
- egui web demo: https://www.egui.rs/
- egui_elegance crate: https://docs.rs/egui-elegance
- egui_thematic crate: https://docs.rs/egui-thematic
