# UI Design Standards — git-graph-view

**Date:** 2026-06-08 | **Status:** Active

---

## Design References

| Reference | Why |
|-----------|-----|
| **VS Code Dark+** (`#1e1e1e` bg, `#d4d4d4` text) | Industry standard for developer tools — proven readability |
| **GitHub Dark** (`#0d1117` bg, `#e6edf3` text) | Familiar to git users, high contrast |
| **egui Visuals::dark()** | Default egui dark theme as baseline |
| **egui custom_style example** | Official egui theming API reference |

## Color System

### Background Hierarchy (3 levels)

| Level | Usage | Color | Contrast Ratio |
|-------|-------|-------|----------------|
| Window (deepest) | `#0d111a` | Outer window background | — |
| Panel | `#151b28` | Sidebar, bottom panel, toolbar | — |
| Surface | `#1e2536` | Buttons, inputs, widget surfaces | — |

### Text Hierarchy

| Level | Usage | Color | Ratio on Panel |
|-------|-------|-------|----------------|
| Primary | `#e1e8f0` | Headings, labels, commit messages | **13.4:1** (AAA) |
| Secondary | `#8b94a6` | Hints, metadata, non-essential info | **5.8:1** (AA) |
| Weak | `#545d6e` | Placeholder, disabled (intentionally low) | 2.5:1 |

### Interaction States

| State | Background | Border | Text |
|-------|-----------|--------|------|
| Normal (inactive) | `#1e2536` | `#2a334a` | `#e1e8f0` |
| Hover | `#2a334a` | `#58a6ff` | `#e1e8f0` |
| Active (clicked) | `#35405a` | `#58a6ff` | `#ffffff` |
| Selected | `#1d3a5c` | `#58a6ff` | `#e1e8f0` |
| Disabled | alpha 0.6 | alpha 0.6 | alpha 0.6 |

### Accent Colors

| Color | Hex | Usage |
|-------|-----|-------|
| Blue | `#58a6ff` | Primary actions, links, selection border |
| Green | `#3fb950` | Success, merged branch |
| Red | `#ef4444` | Error, unmerged branch |
| Orange | `#d29922` | Warning, ahead/behind indicator |
| Gold | `#ffd700` | HEAD indicator in graph |

## WCAG Compliance

- **Primary text**: 13.4:1 (AAA) — exceeds 7:1 AAA requirement
- **Secondary text**: 5.8:1 (AA) — exceeds 4.5:1 AA requirement
- **Interactive elements**: Hover/active states have visible border changes
- **Selection**: `#1d3a5c` on `#151b28` = visible blue tint with accent border

## Typography

- **Default**: egui proportional font (system default)
- **Monospace**: egui monospace font for SHAs, git refs
- **Sizes**: Heading 18px, Body 14px, Mono 12px

## Spacing

- **Item spacing**: 10px horizontal, 8px vertical
- **Button padding**: 14px horizontal, 8px vertical
- **Panel corner radius**: 6px
- **Button corner radius**: 6px

## Graph Canvas

- **Background**: `#0d111a` (same as window)
- **Grid lines**: `#1c2333` (subtle, non-distracting)
- **Edge lines**: `#4a556e` (default), `#d29922` (merge)
- **Node radius**: 6px
- **Column gap**: 60px
- **Row gap**: 40px
- **Branch colors**: 12-color perceptually distinct palette

## Key Rules

1. **All buttons must have visible text** — use explicit `RichText::new().color(TEXT_COLOR)` for button labels
2. **Selected items must have distinct background** — `SELECTION_BG` (#1d3a5c) with accent border
3. **Disabled state reduces alpha to 0.6** — text must still be readable
4. **Hover state must be visually distinct** — lighter background + accent border
5. **Error text uses `#ef4444`** — never use default text color for errors
6. **Window stroke is `#2a334a`** — provides subtle window boundary

## Implementation

All colors and style values are defined in `src/gui/style.rs`. The `setup_custom_style()` function applies them to egui's global style. Individual widgets use explicit `Button::new(RichText::new(...).color(TEXT_COLOR)).fill(SURFACE)` for consistent rendering.

```rust
// Pattern for all buttons:
let btn = egui::Button::new(
    egui::RichText::new("Label").color(TEXT_COLOR)
).fill(SURFACE);
if ui.add(btn).clicked() { ... }
```
